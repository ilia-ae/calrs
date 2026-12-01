//! ilia fork (`crate::booking_client`): a small User-Agent reader, enough
//! for a host to read "Chrome 142 · macOS · desktop". The raw header is what
//! is stored; this runs when the line is shown, so a better reader later
//! applies to every booking already recorded. Hand-written on purpose (no
//! UA-parsing crate): the browsers guests use are few, their tokens stable,
//! and the header is attacker-controlled text that never leaves this module
//! as anything but a short, cleaned summary.

/// What kind of device sent the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Device {
    Desktop,
    Mobile,
    Tablet,
    /// A script, a crawler or a headless browser.
    Bot,
}

impl Device {
    /// The Fluent key of the device's name.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Device::Desktop => "booking-client-desktop",
            Device::Mobile => "booking-client-mobile",
            Device::Tablet => "booking-client-tablet",
            Device::Bot => "booking-client-bot",
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Device::Desktop => "desktop",
            Device::Mobile => "mobile",
            Device::Tablet => "tablet",
            Device::Bot => "bot",
        }
    }
}

/// A User-Agent read: browser (with its major version), system, device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ua {
    pub(crate) browser: Option<String>,
    pub(crate) os: Option<String>,
    pub(crate) device: Device,
}

/// The characters a version is made of.
fn version_at(rest: &str) -> &str {
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(rest.len());
    rest[..end].trim_end_matches(['.', '_'])
}

/// The version after `token` (`"Chrome/"`), when the token is there and a
/// digit follows.
fn after<'a>(ua: &'a str, token: &str) -> Option<&'a str> {
    let at = ua.find(token)? + token.len();
    let v = version_at(&ua[at..]);
    v.starts_with(|c: char| c.is_ascii_digit()).then_some(v)
}

/// The first `n` dot- or underscore-separated parts of a version.
fn parts(v: &str, n: usize) -> String {
    v.split(['.', '_'])
        .filter(|p| !p.is_empty())
        .take(n)
        .collect::<Vec<_>>()
        .join(".")
}

fn named(name: &str, v: &str) -> String {
    format!("{name} {}", parts(v, 1))
}

/// A script's own token (`curl/8.7.1`, `python-requests/2.32.3`): the
/// whole User-Agent does not start like a browser's.
fn tool(ua: &str) -> Option<String> {
    if ua.starts_with("Mozilla/") || ua.starts_with("Opera/") {
        return None;
    }
    let first = ua.split_whitespace().next()?;
    let (name, v) = first.split_once('/').unwrap_or((first, ""));
    let name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(40)
        .collect();
    if name.is_empty() {
        return None;
    }
    let v = parts(version_at(v), 2);
    Some(if v.is_empty() {
        name
    } else {
        format!("{name} {v}")
    })
}

/// A crawler that says it is one (`Googlebot/2.1`, `YandexBot/3.0`).
fn crawler(ua: &str) -> Option<String> {
    let lower = ua.to_ascii_lowercase();
    if !["bot", "spider", "crawl"].iter().any(|w| lower.contains(w)) {
        return None;
    }
    let token = ua
        .split([' ', ';', '(', ')', ','])
        .find(|t| {
            let name = t.split('/').next().unwrap_or("").to_ascii_lowercase();
            t.contains('/') && ["bot", "spider", "crawl"].iter().any(|w| name.contains(w))
        })
        .unwrap_or("bot");
    let (name, v) = token.split_once('/').unwrap_or((token, ""));
    let name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(40)
        .collect();
    let v = parts(version_at(v), 2);
    Some(if v.is_empty() {
        name
    } else {
        format!("{name} {v}")
    })
}

fn browser(ua: &str) -> Option<String> {
    // Order matters: every Chromium browser also says "Chrome/", Chrome on
    // iOS and every iOS browser say "Safari/".
    const CHROMIUM_FORKS: [(&str, &str); 9] = [
        ("YaBrowser/", "Yandex Browser"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("OPR/", "Opera"),
        ("OPiOS/", "Opera"),
        ("OPT/", "Opera"),
        ("Edg/", "Edge"),
        ("EdgA/", "Edge"),
        ("EdgiOS/", "Edge"),
        ("Edge/", "Edge"),
    ];
    for (token, name) in CHROMIUM_FORKS {
        if let Some(v) = after(ua, token) {
            return Some(named(name, v));
        }
    }
    for (token, name) in [
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Chromium/", "Chromium"),
    ] {
        if let Some(v) = after(ua, token) {
            return Some(named(name, v));
        }
    }
    if ua.contains("Safari/") || ua.contains("AppleWebKit/") {
        if let Some(v) = after(ua, "Version/") {
            return Some(named("Safari", v));
        }
    }
    None
}

fn os(ua: &str) -> Option<String> {
    if let Some(v) = after(ua, "iPhone OS ") {
        return Some(format!("iOS {}", parts(v, 2)));
    }
    if ua.contains("iPad") {
        return Some(match after(ua, "CPU OS ") {
            Some(v) => format!("iPadOS {}", parts(v, 2)),
            None => "iPadOS".into(),
        });
    }
    if ua.contains("iPhone") || ua.contains("iPod") {
        return Some("iOS".into());
    }
    if let Some(v) = after(ua, "Android ") {
        return Some(format!("Android {}", parts(v, 1)));
    }
    if ua.contains("Android") {
        return Some("Android".into());
    }
    if let Some(v) = after(ua, "Windows NT ") {
        // 10.0 is Windows 10 and 11 alike: the User-Agent cannot tell.
        return Some(
            match v {
                "6.1" => "Windows 7",
                "6.2" => "Windows 8",
                "6.3" => "Windows 8.1",
                _ => "Windows",
            }
            .into(),
        );
    }
    if ua.contains("Windows") {
        return Some("Windows".into());
    }
    if ua.contains("CrOS") {
        return Some("ChromeOS".into());
    }
    // Every browser on a Mac says "Mac OS X 10_15_7" whatever the version.
    if ua.contains("Macintosh") || ua.contains("Mac OS X") {
        return Some("macOS".into());
    }
    if ua.contains("Linux") || ua.contains("X11") {
        return Some("Linux".into());
    }
    None
}

fn device(ua: &str) -> Device {
    if ua.contains("iPad") || ua.contains("Tablet") {
        return Device::Tablet;
    }
    if ua.contains("Mobi") || ua.contains("iPhone") || ua.contains("iPod") {
        return Device::Mobile;
    }
    // Android without "Mobile" is a tablet (Chrome's own rule).
    if ua.contains("Android") {
        return Device::Tablet;
    }
    Device::Desktop
}

/// Read a (cleaned) User-Agent; `None` for an empty one.
pub(crate) fn parse(ua: &str) -> Option<Ua> {
    let ua = ua.trim();
    if ua.is_empty() {
        return None;
    }
    if let Some(name) = tool(ua) {
        return Some(Ua {
            browser: Some(name),
            os: None,
            device: Device::Bot,
        });
    }
    if let Some(v) = after(ua, "HeadlessChrome/") {
        return Some(Ua {
            browser: Some(named("HeadlessChrome", v)),
            os: os(ua),
            device: Device::Bot,
        });
    }
    if let Some(name) = crawler(ua) {
        return Some(Ua {
            browser: Some(name),
            os: None,
            device: Device::Bot,
        });
    }
    Some(Ua {
        browser: browser(ua),
        os: os(ua),
        device: device(ua),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(ua: &str) -> (Option<String>, Option<String>, Device) {
        let u = parse(ua).unwrap();
        (u.browser, u.os, u.device)
    }

    fn check(ua: &str, browser: &str, os: Option<&str>, device: Device) {
        assert_eq!(
            read(ua),
            (Some(browser.to_string()), os.map(str::to_string), device),
            "{ua}"
        );
    }

    #[test]
    fn chrome_and_its_forks() {
        use Device::*;
        check(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
            "Chrome 142",
            Some("Windows"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
            "Chrome 142",
            Some("macOS"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
            "Chrome 142",
            Some("Linux"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
            "Chrome 142",
            Some("ChromeOS"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Mobile Safari/537.36",
            "Chrome 142",
            Some("Android 10"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Linux; Android 14; SM-X710) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
            "Chrome 142",
            Some("Android 14"),
            Tablet,
        );
        check(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/142.0.7444.77 Mobile/15E148 Safari/604.1",
            "Chrome 142",
            Some("iOS 18.6"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36 Edg/142.0.3595.53",
            "Edge 142",
            Some("Windows"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Mobile Safari/537.36 EdgA/142.0.0.0",
            "Edge 142",
            Some("Android 10"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 EdgiOS/142.3595.58 Mobile/15E148 Safari/605.1.15",
            "Edge 142",
            Some("iOS 18.6"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36 OPR/124.0.0.0",
            "Opera 124",
            Some("Windows"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Mobile Safari/537.36 OPR/91.0.0.0",
            "Opera 91",
            Some("Android 10"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 YaBrowser/25.10.0.0 Safari/537.36",
            "Yandex Browser 25",
            Some("macOS"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 YaBrowser/25.10.3.123.10 SA/3 Mobile/15E148 Safari/604.1",
            "Yandex Browser 25",
            Some("iOS 18.6"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Linux; Android 14; SAMSUNG SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/29.0 Chrome/136.0.0.0 Mobile Safari/537.36",
            "Samsung Internet 29",
            Some("Android 14"),
            Mobile,
        );
    }

    #[test]
    fn firefox_and_safari() {
        use Device::*;
        check(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:145.0) Gecko/20100101 Firefox/145.0",
            "Firefox 145",
            Some("Windows"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Windows NT 6.1; Win64; x64; rv:115.0) Gecko/20100101 Firefox/115.0",
            "Firefox 115",
            Some("Windows 7"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:145.0) Gecko/20100101 Firefox/145.0",
            "Firefox 145",
            Some("macOS"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:145.0) Gecko/20100101 Firefox/145.0",
            "Firefox 145",
            Some("Linux"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (Android 15; Mobile; rv:145.0) Gecko/145.0 Firefox/145.0",
            "Firefox 145",
            Some("Android 15"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) FxiOS/145.0 Mobile/15E148 Safari/605.1.15",
            "Firefox 145",
            Some("iOS 18.6"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Safari/605.1.15",
            "Safari 26",
            Some("macOS"),
            Desktop,
        );
        check(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Mobile/15E148 Safari/604.1",
            "Safari 26",
            Some("iOS 18.7"),
            Mobile,
        );
        check(
            "Mozilla/5.0 (iPad; CPU OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Mobile/15E148 Safari/604.1",
            "Safari 26",
            Some("iPadOS 18.6"),
            Tablet,
        );
    }

    #[test]
    fn scripts_and_crawlers_are_bots() {
        use Device::Bot;
        check("curl/8.7.1", "curl 8.7", None, Bot);
        check("python-requests/2.32.3", "python-requests 2.32", None, Bot);
        check("Wget/1.21.4", "Wget 1.21", None, Bot);
        check("Go-http-client/1.1", "Go-http-client 1.1", None, Bot);
        check(
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
            "Googlebot 2.1",
            None,
            Bot,
        );
        check(
            "Mozilla/5.0 (compatible; YandexBot/3.0; +http://yandex.com/bots)",
            "YandexBot 3.0",
            None,
            Bot,
        );
        check(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/142.0.0.0 Safari/537.36",
            "HeadlessChrome 142",
            Some("Linux"),
            Bot,
        );
    }

    #[test]
    fn odd_values() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("   "), None);
        // Something browser-shaped that names nothing known.
        assert_eq!(read("Mozilla/5.0 (Unknown)"), (None, None, Device::Desktop));
        // A token with no digits after it is not a version.
        assert_eq!(read("Mozilla/5.0 Chrome/x").0, None);
        // Markup in a script's name is dropped.
        assert_eq!(read("<b>evil</b>/1.0").0.as_deref(), Some("bevil"));
    }
}
