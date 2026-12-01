//! ilia fork: where a booking came from (owner's request 2026-12-01: "where
//! the request for a conversation came from").
//!
//! Each booking made through a booking form gets one row of
//! `ilia_booking_sources` (migration `ilia_018_booking_sources.sql`): the
//! channel (the embedded widget, a link from another site, a direct visit,
//! or the admin's debug booking page), the page it came from as
//! `scheme://host[:port]/path`, and up to three UTM tags. Everything here is
//! what the guest's browser said: informational, shown to hosts only (the
//! dashboard, host emails, host Telegram, the MCP agent under
//! `guest_supplied`), never to guests, never in an `.ics` or a calendar.
//!
//! This module holds the pure part (the sanitizers, the summary line) and the
//! storage; the web side (capture from the request, carrying it through the
//! booking flow) is `crate::web::booking_source`.

use std::collections::HashMap;

use sqlx::{SqliteConnection, SqlitePool};

/// The longest page URL kept, in bytes (ASCII after canonicalisation): a
/// longer one keeps only its origin.
pub(crate) const PAGE_URL_MAX: usize = 300;
/// The longest UTM value kept, in characters.
pub(crate) const UTM_MAX: usize = 100;
/// The longest raw value looked at; anything longer is dropped unread.
const RAW_MAX: usize = 2048;

/// How the guest reached the booking form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The embedded widget (`?embed=1`) on another site's page.
    Widget,
    /// A link on another site (the `Referer`, or a `src` on a plain link).
    Link,
    /// Nothing said where from: a typed or pasted link, a chat or mail app
    /// that sends no referrer.
    #[default]
    Direct,
    /// The admin's debug booking page (`web::debug_booking`).
    Debug,
}

impl Channel {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Channel::Widget => "widget",
            Channel::Link => "link",
            Channel::Direct => "direct",
            Channel::Debug => "debug",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "widget" => Channel::Widget,
            "link" => Channel::Link,
            "direct" => Channel::Direct,
            "debug" => Channel::Debug,
            _ => return None,
        })
    }

    /// The Fluent key of the channel's name.
    fn key(self) -> &'static str {
        match self {
            Channel::Widget => "booking-source-widget",
            Channel::Link => "booking-source-link",
            Channel::Direct => "booking-source-direct",
            Channel::Debug => "booking-source-debug",
        }
    }
}

/// One booking's source, every value already sanitized.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Source {
    pub(crate) channel: Channel,
    /// `scheme://host[:port]/path` ([`page_url`]).
    pub(crate) page_url: Option<String>,
    /// For the widget: whether the page's origin is one of
    /// `CALRS_EMBED_ORIGINS`; `None` when no list is configured (any site
    /// may frame the widget) or for another channel. The page is still what
    /// the browser said: a listed origin is a claim that matches the list,
    /// not a proof.
    pub(crate) origin_listed: Option<bool>,
    pub(crate) utm_source: Option<String>,
    pub(crate) utm_medium: Option<String>,
    pub(crate) utm_campaign: Option<String>,
}

impl Source {
    /// The page as a host reads it: host and path, percent-decoded when that
    /// gives printable text ("ilia.ae/contacts/").
    pub(crate) fn page_label(&self) -> Option<String> {
        self.page_url.as_deref().map(page_label)
    }

    /// The UTM tags present, as `utm_source=x, utm_campaign=y`.
    pub(crate) fn utm_label(&self) -> Option<String> {
        let parts: Vec<String> = [
            ("utm_source", &self.utm_source),
            ("utm_medium", &self.utm_medium),
            ("utm_campaign", &self.utm_campaign),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.as_ref().map(|v| format!("{k}={v}")))
        .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }

    /// The one line hosts read, in `lang`: "ilia.ae/contacts/ · widget",
    /// "t.me/ · link", "direct link · utm_source=telegram". A widget page
    /// whose origin is not in the configured list says so.
    pub(crate) fn summary(&self, lang: &str) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(page) = self.page_label() {
            parts.push(page);
        }
        parts.push(crate::i18n::translate(lang, self.channel.key(), None));
        if self.channel == Channel::Widget && self.origin_listed == Some(false) {
            parts.push(crate::i18n::translate(
                lang,
                "booking-source-unlisted",
                None,
            ));
        }
        if let Some(utm) = self.utm_label() {
            parts.push(utm);
        }
        parts.join(" · ")
    }
}

/// Whether `value` holds a control, invisible or bidi character, or is not
/// already on one trimmed line (`telegram::text::clean` would change it).
fn unclean(value: &str) -> bool {
    crate::telegram::text::clean(value, RAW_MAX * 2) != value
}

/// A page URL as calrs keeps it, or `None` for anything unusable:
/// `https://`, or plain `http://` only for `.onion`, `localhost` and
/// `127.0.0.1` (as `CALRS_EMBED_ORIGINS`); a DNS name or an IPv4 address,
/// lower-cased (an IDN in its `xn--` form); no user info, query or fragment
/// (dropped); a control, invisible or whitespace character refuses the whole
/// value. Longer than [`PAGE_URL_MAX`] keeps the origin and `/`.
pub(crate) fn page_url(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > RAW_MAX || raw.contains(char::is_whitespace) || unclean(raw) {
        return None;
    }
    let url = reqwest::Url::parse(raw).ok()?;
    // A domain comes lower-cased (an IDN in its xn-- form), an IPv4 address
    // dotted; an IPv6 literal (`[::1]`) fails the host name check.
    let host = url.host_str()?.to_ascii_lowercase();
    if !is_host_name(&host) {
        return None;
    }
    let scheme = url.scheme();
    let plain_ok = host == "localhost" || host == "127.0.0.1" || host.ends_with(".onion");
    if !(scheme == "https" || (scheme == "http" && plain_ok)) {
        return None;
    }
    let mut out = format!("{scheme}://{host}");
    if let Some(port) = url.port() {
        out.push_str(&format!(":{port}"));
    }
    let origin_len = out.len();
    let path = url.path();
    out.push_str(if path.is_empty() { "/" } else { path });
    if out.len() > PAGE_URL_MAX || unclean(&out) {
        out.truncate(origin_len);
        out.push('/');
    }
    (out.len() <= PAGE_URL_MAX).then_some(out)
}

/// The origin of a [`page_url`] value (`scheme://host[:port]`).
pub(crate) fn origin_of(page_url: &str) -> &str {
    let after = page_url.find("://").map(|i| i + 3).unwrap_or(0);
    match page_url[after..].find('/') {
        Some(i) => &page_url[..after + i],
        None => page_url,
    }
}

/// A DNS name or dotted IPv4 address: labels of lower-case letters, digits
/// and inner hyphens, 1 to 63 bytes each, at most 253 bytes in all.
fn is_host_name(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

/// A UTM value as calrs keeps it: on one line, without control or invisible
/// characters, at most [`UTM_MAX`] characters (cut with `…`); `None` when
/// nothing is left.
pub(crate) fn utm(raw: &str) -> Option<String> {
    if raw.len() > RAW_MAX {
        return None;
    }
    let value = crate::telegram::text::clean(raw, UTM_MAX);
    (!value.is_empty()).then_some(value)
}

/// Host and path of a [`page_url`] value, percent-decoded when the decoded
/// text is printable on one line (a Cyrillic slug reads as Cyrillic),
/// otherwise as stored.
fn page_label(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    match urlencoding::decode(rest) {
        Ok(decoded) if !decoded.contains(char::is_whitespace) && !unclean(&decoded) => {
            decoded.into_owned()
        }
        _ => rest.to_string(),
    }
}

/// Store `source` for `booking_id`, in the booking's own transaction. A
/// failure is logged and leaves the booking as it is: the source is
/// informational and never refuses a booking.
pub(crate) async fn save(conn: &mut SqliteConnection, booking_id: &str, source: &Source) {
    let saved = sqlx::query(
        "INSERT OR REPLACE INTO ilia_booking_sources
             (booking_id, channel, page_url, origin_listed, utm_source, utm_medium, utm_campaign)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(booking_id)
    .bind(source.channel.as_str())
    .bind(&source.page_url)
    .bind(source.origin_listed.map(i64::from))
    .bind(&source.utm_source)
    .bind(&source.utm_medium)
    .bind(&source.utm_campaign)
    .execute(&mut *conn)
    .await;
    if let Err(e) = saved {
        tracing::warn!(error = %e, booking_id, "could not store the booking's source");
    }
}

type Row = (
    String,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<String>,
);

const COLUMNS: &str =
    "booking_id, channel, page_url, origin_listed, utm_source, utm_medium, utm_campaign";

/// A stored row, sanitized again on the way out (a hand edit of the table
/// gets no further than a guest's form would).
fn from_row(row: Row) -> (String, Source) {
    let (id, channel, page, listed, us, um, uc) = row;
    let channel = Channel::parse(&channel).unwrap_or_default();
    let source = Source {
        channel,
        page_url: page.as_deref().and_then(page_url),
        origin_listed: listed
            .filter(|_| channel == Channel::Widget)
            .map(|v| v != 0),
        utm_source: us.as_deref().and_then(utm),
        utm_medium: um.as_deref().and_then(utm),
        utm_campaign: uc.as_deref().and_then(utm),
    };
    (id, source)
}

/// The source of one booking; `None` for a booking made before it was
/// recorded, or by the CLI, or imported from a calendar.
pub(crate) async fn load(pool: &SqlitePool, booking_id: &str) -> Option<Source> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM ilia_booking_sources WHERE booking_id = ?"
    ))
    .bind(booking_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    row.map(|r| from_row(r).1)
}

/// The sources of `ids`, by booking id (those that have one).
pub(crate) async fn load_many(pool: &SqlitePool, ids: &[String]) -> HashMap<String, Source> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(500) {
        let marks = vec!["?"; chunk.len()].join(", ");
        let sql =
            format!("SELECT {COLUMNS} FROM ilia_booking_sources WHERE booking_id IN ({marks})");
        let mut query = sqlx::query_as::<_, Row>(&sql);
        for id in chunk {
            query = query.bind(id);
        }
        if let Ok(rows) = query.fetch_all(pool).await {
            out.extend(rows.into_iter().map(from_row));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_url_keeps_origin_and_path_only() {
        assert_eq!(
            page_url("https://ilia.ae/contacts/?utm_source=x&a=1#form").as_deref(),
            Some("https://ilia.ae/contacts/")
        );
        assert_eq!(
            page_url("https://user:pass@ILIA.ae/en/contacts").as_deref(),
            Some("https://ilia.ae/en/contacts")
        );
        assert_eq!(
            page_url("https://ilia.ae").as_deref(),
            Some("https://ilia.ae/")
        );
        assert_eq!(
            page_url("https://ilia.ae:8443/x").as_deref(),
            Some("https://ilia.ae:8443/x")
        );
        // The default port goes, as browsers send it.
        assert_eq!(
            page_url("https://ilia.ae:443/x").as_deref(),
            Some("https://ilia.ae/x")
        );
        // An IDN is kept in its xn-- form, so a lookalike shows as one.
        assert_eq!(
            page_url("https://пример.рф/").as_deref(),
            Some("https://xn--e1afmkfd.xn--p1ai/")
        );
    }

    #[test]
    fn page_url_refuses_other_schemes_and_plain_http() {
        for bad in [
            "javascript:alert(1)",
            "data:text/html,hi",
            "ftp://ilia.ae/",
            "file:///etc/passwd",
            "http://ilia.ae/contacts/",
            "//ilia.ae/",
            "ilia.ae/contacts/",
            "https://[::1]/",
            "https://exa_mple.com/",
            "",
            "null/contacts/",
        ] {
            assert_eq!(page_url(bad), None, "{bad}");
        }
        assert_eq!(
            page_url(
                "http://abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuv.onion/contacts/"
            )
            .as_deref(),
            Some("http://abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuv.onion/contacts/")
        );
        assert_eq!(
            page_url("http://localhost:8080/t").as_deref(),
            Some("http://localhost:8080/t")
        );
        assert_eq!(
            page_url("http://127.0.0.1/").as_deref(),
            Some("http://127.0.0.1/")
        );
    }

    #[test]
    fn page_url_refuses_control_bidi_and_invisible_characters() {
        for bad in [
            "https://ilia.ae/a\u{202E}b",
            "https://ilia.ae/a\u{200B}b",
            "https://ilia.ae/a\nb",
            "https://ilia.ae/a\u{7}b",
            "https://ilia.ae/a b",
            "https://ilia.ae/\u{E0041}",
        ] {
            assert_eq!(page_url(bad), None, "{bad:?}");
        }
        // Percent-encoded, they stay encoded and are shown encoded.
        let encoded = page_url("https://ilia.ae/a%E2%80%AEb").unwrap();
        assert_eq!(encoded, "https://ilia.ae/a%E2%80%AEb");
        let source = Source {
            page_url: Some(encoded),
            ..Source::default()
        };
        assert_eq!(source.page_label().as_deref(), Some("ilia.ae/a%E2%80%AEb"));
    }

    #[test]
    fn page_url_caps_the_length() {
        let long = format!("https://ilia.ae/{}", "a".repeat(400));
        assert_eq!(page_url(&long).as_deref(), Some("https://ilia.ae/"));
        let fits = format!("https://ilia.ae/{}", "a".repeat(PAGE_URL_MAX - 16));
        assert_eq!(page_url(&fits).as_deref(), Some(fits.as_str()));
        assert_eq!(
            page_url(&format!("https://ilia.ae/{}", "a".repeat(5000))),
            None
        );
    }

    #[test]
    fn a_cyrillic_slug_reads_as_cyrillic() {
        let url = page_url("https://ilia.ae/контакты/").unwrap();
        assert!(url.starts_with("https://ilia.ae/%D0%BA"), "{url}");
        let source = Source {
            page_url: Some(url),
            ..Source::default()
        };
        assert_eq!(source.page_label().as_deref(), Some("ilia.ae/контакты/"));
    }

    #[test]
    fn origin_of_a_page() {
        assert_eq!(origin_of("https://ilia.ae/contacts/"), "https://ilia.ae");
        assert_eq!(origin_of("http://x.onion:8080/"), "http://x.onion:8080");
    }

    #[test]
    fn utm_is_cleaned_and_capped() {
        assert_eq!(utm("telegram").as_deref(), Some("telegram"));
        assert_eq!(
            utm("  spring\u{202E} sale\n ").as_deref(),
            Some("spring sale")
        );
        assert_eq!(utm(" \u{200B} "), None);
        let long = utm(&"x".repeat(150)).unwrap();
        assert_eq!(long.chars().count(), UTM_MAX);
        assert!(long.ends_with('…'));
        assert_eq!(utm(&"x".repeat(5000)), None);
    }

    #[test]
    fn the_summary_line() {
        let widget = Source {
            channel: Channel::Widget,
            page_url: Some("https://ilia.ae/contacts/".into()),
            origin_listed: Some(true),
            ..Source::default()
        };
        assert_eq!(widget.summary("en"), "ilia.ae/contacts/ · widget");
        let unlisted = Source {
            origin_listed: Some(false),
            ..widget.clone()
        };
        assert_eq!(
            unlisted.summary("en"),
            "ilia.ae/contacts/ · widget · site not in the embed list"
        );
        let direct = Source {
            utm_source: Some("telegram".into()),
            utm_campaign: Some("dec".into()),
            ..Source::default()
        };
        assert_eq!(
            direct.summary("en"),
            "direct link · utm_source=telegram, utm_campaign=dec"
        );
        let link = Source {
            channel: Channel::Link,
            page_url: Some("https://www.linkedin.com/".into()),
            ..Source::default()
        };
        assert_eq!(link.summary("en"), "www.linkedin.com/ · link");
        assert!(link.summary("ru").contains("www.linkedin.com/"));
    }
}
