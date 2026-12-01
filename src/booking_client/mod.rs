//! ilia fork: technical data about the guest's client, for the host
//! (owner's request 2026-12-01: "raw data: languages, time, location
//! without an extra request, IP address and the rest, without bothering the
//! client"). Recorded silently with every booking made through a booking
//! form: no permission prompt, no banner, no fingerprint hash, no
//! `navigator.geolocation`.
//!
//! One row of `ilia_booking_clients` per booking (migration
//! `ilia_019_booking_clients.sql`), written in the booking's transaction
//! next to its source (`crate::booking_source`):
//!
//! - **seen by the server** on the request that posts the booking form: the
//!   client address (`web::client_address`, `X-Forwarded-For` believed only
//!   from a trusted proxy), its location and network from local GeoIP files
//!   ([`geoip`], looked up before the transaction), the raw `User-Agent`
//!   (read into "Chrome 142 · macOS · desktop" only when shown, [`ua`]) and
//!   `Accept-Language`;
//! - **reported by the browser** in hidden fields that
//!   `assets/booking-client.js` fills: `navigator.languages`, the device's
//!   time zone, its clock (stored as the difference from the server's),
//!   the screen, touch, the colour scheme. Each is validated and dropped
//!   when it does not fit; a booking is never refused for any of it.
//!
//! The raw IP is kept [`retention_days`] (`CALRS_CLIENT_IP_DAYS`, 90 by
//! default), then [`purge`] sets it to NULL; the location and network stay.
//! Everything here is attacker-controlled text, shown to hosts only (the
//! bookings dashboard, host emails, host Telegram, MCP `get_booking` under
//! `guest_supplied.client`), always as text, never as a link; never to
//! guests, never in an `.ics` or a calendar.

pub(crate) mod geoip;
pub(crate) mod ua;

use std::collections::{BTreeMap, HashMap};

use sqlx::{SqliteConnection, SqlitePool};

pub(crate) use geoip::Geo;

/// The longest `User-Agent` kept, in bytes.
pub(crate) const USER_AGENT_MAX: usize = 512;
/// The longest `Accept-Language` kept, in bytes.
pub(crate) const ACCEPT_LANGUAGE_MAX: usize = 200;
/// The most language tags kept from `navigator.languages`.
pub(crate) const LANGUAGES_MAX: usize = 10;
/// A clock further off than this (ten years, in seconds) is not a clock.
pub(crate) const SKEW_MAX: i64 = 315_576_000;
/// The clock difference worth showing, in seconds.
pub(crate) const SKEW_SHOWN: i64 = 120;
/// The longest raw form value looked at; anything longer is dropped unread.
const RAW_MAX: usize = 2048;
/// The credit DB-IP's licence (CC BY 4.0) asks for wherever a location from
/// its databases is shown.
pub(crate) const GEO_CREDIT_URL: &str = "https://db-ip.com";
/// The variable holding how long the raw IP is kept.
pub(crate) const IP_DAYS_ENV: &str = "CALRS_CLIENT_IP_DAYS";
/// The default of [`IP_DAYS_ENV`].
pub(crate) const IP_DAYS_DEFAULT: i64 = 90;

/// One booking's client, every value already sanitized.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Client {
    /// The client address as text (IPv4, or IPv6 in its canonical form);
    /// `None` once purged or when there was none.
    pub(crate) ip: Option<String>,
    /// When the IP was removed (`YYYY-MM-DD HH:MM:SS` UTC).
    pub(crate) ip_purged_at: Option<String>,
    pub(crate) geo: Geo,
    pub(crate) user_agent: Option<String>,
    pub(crate) accept_language: Option<String>,
    /// `navigator.languages`, valid tags only.
    pub(crate) languages: Vec<String>,
    /// The device's IANA time zone.
    pub(crate) browser_timezone: Option<String>,
    /// Client clock minus server clock, in seconds.
    pub(crate) clock_skew_s: Option<i64>,
    /// `WxH@dpr`.
    pub(crate) screen: Option<String>,
    pub(crate) touch: Option<bool>,
    /// `light` or `dark`.
    pub(crate) color_scheme: Option<String>,
    /// Not stored here: the time zone the guest picked on the booking page
    /// (`bookings.guest_timezone`), to say when the device's differs.
    pub(crate) booked_timezone: Option<String>,
}

// --- sanitizers -------------------------------------------------------------

/// A header value cut to `max` bytes at a character boundary, on one line,
/// without control, bidi or invisible characters; `None` when empty.
fn header_text(raw: &[u8], max: usize) -> Option<String> {
    let raw = &raw[..raw.len().min(RAW_MAX)];
    let text = String::from_utf8_lossy(raw);
    let mut value = crate::telegram::text::clean(&text, RAW_MAX);
    if value.len() > max {
        let mut cut = max;
        while !value.is_char_boundary(cut) {
            cut -= 1;
        }
        value.truncate(cut);
        value = value.trim_end().to_string();
    }
    (!value.is_empty()).then_some(value)
}

/// The `User-Agent` as kept: at most [`USER_AGENT_MAX`] bytes.
pub(crate) fn user_agent(raw: &[u8]) -> Option<String> {
    header_text(raw, USER_AGENT_MAX)
}

/// The `Accept-Language` as kept: at most [`ACCEPT_LANGUAGE_MAX`] bytes.
pub(crate) fn accept_language(raw: &[u8]) -> Option<String> {
    header_text(raw, ACCEPT_LANGUAGE_MAX)
}

/// A BCP 47-ish language tag: `^[A-Za-z]{2,8}(-[A-Za-z0-9]{1,8}){0,4}$`.
pub(crate) fn is_language_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let first = parts.next().unwrap_or("");
    if !(2..=8).contains(&first.len()) || !first.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    let rest: Vec<&str> = parts.collect();
    rest.len() <= 4
        && rest
            .iter()
            .all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// `navigator.languages` as posted (comma-separated): the valid tags, in
/// order, each once, at most [`LANGUAGES_MAX`].
pub(crate) fn languages(raw: &str) -> Vec<String> {
    if raw.len() > RAW_MAX {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for tag in raw.split(',').map(str::trim) {
        if out.len() == LANGUAGES_MAX {
            break;
        }
        if is_language_tag(tag) && !out.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
            out.push(tag.to_string());
        }
    }
    out
}

/// The tags of an `Accept-Language` header, in order, without weights.
pub(crate) fn accept_language_tags(header: &str) -> Vec<String> {
    languages(
        &header
            .split(',')
            .map(|p| p.split(';').next().unwrap_or("").trim())
            .filter(|t| *t != "*")
            .collect::<Vec<_>>()
            .join(","),
    )
}

/// The device's time zone, when chrono-tz knows it, by its canonical name.
pub(crate) fn timezone(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 64 {
        return None;
    }
    raw.parse::<chrono_tz::Tz>()
        .ok()
        .map(|tz| tz.name().to_string())
}

/// The clock difference: the client's `Date.now()` (milliseconds) minus
/// the server's `now_ms`, in whole seconds; `None` past [`SKEW_MAX`].
pub(crate) fn clock_skew(raw: &str, now_ms: i64) -> Option<i64> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 20 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let client: i64 = raw.parse().ok()?;
    let skew = (client.checked_sub(now_ms)? as f64 / 1000.0).round() as i64;
    (skew.abs() <= SKEW_MAX).then_some(skew)
}

/// The screen as `WxH@dpr`: width and height 1 to 99999, the pixel ratio
/// above 0 and at most 16, with at most two decimals (`2`, `1.25`).
pub(crate) fn screen(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() > 24 {
        return None;
    }
    let (size, dpr) = raw.split_once('@')?;
    let (w, h) = size.split_once('x')?;
    let dim = |v: &str| -> Option<u32> {
        (!v.is_empty() && v.len() <= 5 && v.bytes().all(|b| b.is_ascii_digit()))
            .then(|| v.parse::<u32>().ok())
            .flatten()
            .filter(|n| *n > 0)
    };
    let (w, h) = (dim(w)?, dim(h)?);
    let ok = !dpr.is_empty()
        && dpr.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && dpr.bytes().filter(|b| *b == b'.').count() <= 1
        && !dpr.starts_with('.')
        && !dpr.ends_with('.');
    if !ok {
        return None;
    }
    let ratio: f64 = dpr.parse().ok()?;
    if !(ratio > 0.0 && ratio <= 16.0) {
        return None;
    }
    let ratio = format!("{:.2}", (ratio * 100.0).round() / 100.0);
    let ratio = ratio.trim_end_matches('0').trim_end_matches('.');
    (ratio != "0").then(|| format!("{w}x{h}@{ratio}"))
}

/// `1` or `0`.
pub(crate) fn flag(raw: &str) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// `light` or `dark`.
pub(crate) fn color_scheme(raw: &str) -> Option<String> {
    matches!(raw.trim(), "light" | "dark").then(|| raw.trim().to_string())
}

/// The address as stored: a parsed IP in its canonical form (an
/// IPv4-mapped IPv6 address as IPv4).
pub(crate) fn ip_text(raw: &str) -> Option<String> {
    raw.trim()
        .parse::<std::net::IpAddr>()
        .ok()
        .map(|ip| ip.to_canonical().to_string())
}

// --- what hosts read ------------------------------------------------------

fn t(lang: &str, key: &str) -> String {
    crate::i18n::translate(lang, key, None)
}

fn ta(lang: &str, key: &str, args: &[(&str, String)]) -> String {
    let mut fa = fluent_bundle::FluentArgs::new();
    for (k, v) in args {
        fa.set(*k, v.clone());
    }
    crate::i18n::translate(lang, key, Some(&fa))
}

/// A city name without DB-IP's district in brackets ("Dubai (Al Sufouh)"
/// reads "Dubai").
fn short_city(city: &str) -> &str {
    match city.find(" (") {
        Some(i) if city.ends_with(')') && i > 0 => &city[..i],
        _ => city,
    }
}

impl Client {
    /// The location as a short line: city, region when it says more,
    /// country in `lang`. `full` keeps the city's district.
    pub(crate) fn place(&self, lang: &str, full: bool) -> Option<String> {
        let g = &self.geo;
        let mut parts: Vec<String> = Vec::new();
        let city = g
            .city
            .as_deref()
            .map(|c| if full { c } else { short_city(c) });
        if let Some(city) = city {
            parts.push(city.to_string());
        }
        if let Some(region) = &g.region {
            if city.is_none_or(|c| short_city(c) != region) {
                parts.push(region.clone());
            }
        }
        if let Some(country) = g.country_in(lang) {
            parts.push(country);
        }
        (!parts.is_empty()).then(|| parts.join(", "))
    }

    /// The network: "YANDEX LLC (AS13238)".
    pub(crate) fn network(&self) -> Option<String> {
        match (&self.geo.network, self.geo.asn) {
            (Some(org), Some(asn)) => Some(format!("{org} (AS{asn})")),
            (Some(org), None) => Some(org.clone()),
            (None, Some(asn)) => Some(format!("AS{asn}")),
            (None, None) => None,
        }
    }

    /// The User-Agent read, with an iPad in desktop mode (it says
    /// "Macintosh", but a Mac has no touch screen) as one.
    fn ua(&self) -> Option<ua::Ua> {
        let mut read = ua::parse(self.user_agent.as_deref()?)?;
        if read.os.as_deref() == Some("macOS") && self.touch == Some(true) {
            read.os = Some("iPadOS".into());
            read.device = ua::Device::Tablet;
        }
        Some(read)
    }

    /// "Chrome 142 · macOS · desktop".
    pub(crate) fn device(&self, lang: &str) -> Option<String> {
        let read = self.ua()?;
        let mut parts: Vec<String> = Vec::new();
        parts.extend(read.browser);
        parts.extend(read.os);
        parts.push(t(lang, read.device.key()));
        Some(parts.join(" · "))
    }

    /// The languages: what the browser listed, else the header's tags.
    pub(crate) fn language_list(&self) -> Vec<String> {
        if !self.languages.is_empty() {
            return self.languages.clone();
        }
        self.accept_language
            .as_deref()
            .map(accept_language_tags)
            .unwrap_or_default()
    }

    /// "screen 1512×982@2".
    fn screen_label(&self, lang: &str) -> Option<String> {
        self.screen.as_ref().map(|s| {
            ta(
                lang,
                "booking-client-screen",
                &[("size", s.replacen('x', "×", 1))],
            )
        })
    }

    /// The device's time zone when it is not the one the guest booked in.
    fn other_timezone(&self) -> Option<&str> {
        let tz = self.browser_timezone.as_deref()?;
        let booked = self.booked_timezone.as_deref();
        let same = booked
            .is_some_and(|b| b == tz || b.parse::<chrono_tz::Tz>().is_ok_and(|b| b.name() == tz));
        (!same).then_some(tz)
    }

    /// "clock 3 min behind", when the clock is [`SKEW_SHOWN`] or more off.
    pub(crate) fn clock_label(&self, lang: &str) -> Option<String> {
        let skew = self.clock_skew_s.filter(|s| s.abs() >= SKEW_SHOWN)?;
        let minutes = ((skew.abs() as f64) / 60.0).round() as i64;
        let key = if skew > 0 {
            "booking-client-clock-ahead"
        } else {
            "booking-client-clock-behind"
        };
        Some(ta(lang, key, &[("minutes", minutes.to_string())]))
    }

    /// The one line hosts read on the dashboard and in Telegram, in
    /// `lang`: "Dubai, United Arab Emirates · du (AS15802) · 94.200.1.2 ·
    /// Chrome 142 · macOS · desktop · ru-RU, en · screen 1512×982@2". The
    /// device's time zone only when it differs from the booked one, the
    /// clock only when [`SKEW_SHOWN`] or more off. `None` when there is
    /// nothing to say.
    pub(crate) fn summary(&self, lang: &str) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        parts.extend(self.place(lang, false));
        parts.extend(self.network());
        parts.extend(self.ip.clone());
        parts.extend(self.device(lang));
        let langs = self.language_list();
        if !langs.is_empty() {
            parts.push(langs.join(", "));
        }
        parts.extend(self.screen_label(lang));
        if let Some(tz) = self.other_timezone() {
            parts.push(ta(lang, "booking-client-device-tz", &[("tz", tz.into())]));
        }
        parts.extend(self.clock_label(lang));
        (!parts.is_empty()).then(|| parts.join(" · "))
    }

    /// Whether a location from the GeoIP databases is shown (and DB-IP
    /// must be credited).
    pub(crate) fn located(&self) -> bool {
        self.geo.located() || self.geo.network.is_some() || self.geo.asn.is_some()
    }

    /// The rows of a host email, as `(Fluent key of the label, value)`:
    /// IP, location (with the DB-IP credit), network, device, the raw
    /// User-Agent, languages, the device's time zone and clock.
    pub(crate) fn rows(&self, lang: &str) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();
        if let Some(ip) = &self.ip {
            rows.push(("booking-client-ip", ip.clone()));
        }
        if let Some(place) = self.place(lang, true) {
            let code = self
                .geo
                .country_code
                .as_ref()
                .map(|c| format!(" ({c})"))
                .unwrap_or_default();
            rows.push((
                "booking-client-location",
                format!("{place}{code} · {}", t(lang, "booking-client-geo-credit")),
            ));
        }
        if let Some(network) = self.network() {
            let credit = if self.place(lang, true).is_none() {
                format!(" · {}", t(lang, "booking-client-geo-credit"))
            } else {
                String::new()
            };
            rows.push(("booking-client-network", format!("{network}{credit}")));
        }
        let mut device: Vec<String> = Vec::new();
        device.extend(self.device(lang));
        device.extend(self.screen_label(lang));
        if self.touch == Some(true) {
            device.push(t(lang, "booking-client-touch"));
        }
        if let Some(scheme) = &self.color_scheme {
            device.push(t(lang, &format!("booking-client-scheme-{scheme}")));
        }
        if !device.is_empty() {
            rows.push(("booking-client-device", device.join(" · ")));
        }
        if let Some(raw) = &self.user_agent {
            rows.push(("booking-client-user-agent", raw.clone()));
        }
        let langs = self.language_list();
        if !langs.is_empty() {
            rows.push(("booking-client-languages", langs.join(", ")));
        }
        if let Some(tz) = &self.browser_timezone {
            rows.push(("booking-client-timezone", tz.clone()));
        }
        if let Some(clock) = self.clock_label(lang) {
            rows.push(("booking-client-clock", clock));
        }
        rows
    }
}

// --- storage --------------------------------------------------------------

/// Store `client` for `booking_id`, in the booking's own transaction. A
/// failure is logged and leaves the booking as it is.
pub(crate) async fn save(conn: &mut SqliteConnection, booking_id: &str, client: &Client) {
    let g = &client.geo;
    let names = (!g.country_names.is_empty())
        .then(|| serde_json::to_string(&g.country_names).ok())
        .flatten();
    let languages = (!client.languages.is_empty()).then(|| client.languages.join(","));
    let saved = sqlx::query(
        "INSERT OR REPLACE INTO ilia_booking_clients
             (booking_id, ip, country_code, country, country_names, region, city, asn, network,
              user_agent, accept_language, languages, browser_timezone, clock_skew_s, screen,
              touch, color_scheme)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(booking_id)
    .bind(&client.ip)
    .bind(&g.country_code)
    .bind(&g.country)
    .bind(names)
    .bind(&g.region)
    .bind(&g.city)
    .bind(g.asn.map(i64::from))
    .bind(&g.network)
    .bind(&client.user_agent)
    .bind(&client.accept_language)
    .bind(languages)
    .bind(&client.browser_timezone)
    .bind(client.clock_skew_s)
    .bind(&client.screen)
    .bind(client.touch.map(i64::from))
    .bind(&client.color_scheme)
    .execute(&mut *conn)
    .await;
    if let Err(e) = saved {
        tracing::warn!(error = %e, booking_id, "could not store the booking's client");
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    booking_id: String,
    ip: Option<String>,
    ip_purged_at: Option<String>,
    country_code: Option<String>,
    country: Option<String>,
    country_names: Option<String>,
    region: Option<String>,
    city: Option<String>,
    asn: Option<i64>,
    network: Option<String>,
    user_agent: Option<String>,
    accept_language: Option<String>,
    languages: Option<String>,
    browser_timezone: Option<String>,
    clock_skew_s: Option<i64>,
    screen: Option<String>,
    touch: Option<i64>,
    color_scheme: Option<String>,
    guest_timezone: Option<String>,
}

const SELECT: &str = "SELECT c.booking_id, c.ip, c.ip_purged_at, c.country_code, c.country,
        c.country_names, c.region, c.city, c.asn, c.network, c.user_agent,
        c.accept_language, c.languages, c.browser_timezone, c.clock_skew_s, c.screen,
        c.touch, c.color_scheme, b.guest_timezone
   FROM ilia_booking_clients c JOIN bookings b ON b.id = c.booking_id";

/// A database name sanitized again on the way out.
fn db_name(v: Option<String>) -> Option<String> {
    v.map(|v| crate::telegram::text::clean(&v, geoip::NAME_MAX))
        .filter(|v| !v.is_empty())
}

/// A stored row, sanitized again on the way out (a hand edit of the table
/// gets no further than a guest's form would).
fn from_row(row: Row) -> (String, Client) {
    let country_names: BTreeMap<String, String> = row
        .country_names
        .as_deref()
        .and_then(|j| serde_json::from_str::<BTreeMap<String, String>>(j).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|(k, _)| k.len() <= 5 && k.bytes().all(|b| b.is_ascii_lowercase()))
        .filter_map(|(k, v)| db_name(Some(v)).map(|v| (k, v)))
        .collect();
    let client = Client {
        ip: row.ip.as_deref().and_then(ip_text),
        ip_purged_at: row.ip_purged_at,
        geo: Geo {
            country_code: row
                .country_code
                .filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase())),
            country: db_name(row.country),
            country_names,
            region: db_name(row.region),
            city: db_name(row.city),
            asn: row
                .asn
                .and_then(|a| u32::try_from(a).ok())
                .filter(|a| *a > 0),
            network: db_name(row.network),
        },
        user_agent: row
            .user_agent
            .as_deref()
            .map(str::as_bytes)
            .and_then(user_agent),
        accept_language: row
            .accept_language
            .as_deref()
            .map(str::as_bytes)
            .and_then(accept_language),
        languages: row.languages.as_deref().map(languages).unwrap_or_default(),
        browser_timezone: row.browser_timezone.as_deref().and_then(timezone),
        clock_skew_s: row.clock_skew_s.filter(|s| s.abs() <= SKEW_MAX),
        screen: row.screen.as_deref().and_then(screen),
        touch: row.touch.map(|t| t != 0),
        color_scheme: row.color_scheme.as_deref().and_then(color_scheme),
        booked_timezone: row.guest_timezone,
    };
    (row.booking_id, client)
}

/// The client of one booking; `None` for a booking made before it was
/// recorded, or by the CLI, or imported from a calendar.
pub(crate) async fn load(pool: &SqlitePool, booking_id: &str) -> Option<Client> {
    let row: Option<Row> = sqlx::query_as(&format!("{SELECT} WHERE c.booking_id = ?"))
        .bind(booking_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    row.map(|r| from_row(r).1)
}

/// The clients of `ids`, by booking id (those that have one).
pub(crate) async fn load_many(pool: &SqlitePool, ids: &[String]) -> HashMap<String, Client> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(500) {
        let marks = vec!["?"; chunk.len()].join(", ");
        let sql = format!("{SELECT} WHERE c.booking_id IN ({marks})");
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

// --- IP retention ----------------------------------------------------------

/// `CALRS_CLIENT_IP_DAYS` as read: 1 to 3650, else the default with the
/// reason.
pub(crate) fn parse_ip_days(raw: Option<&str>) -> Result<i64, String> {
    match raw.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(IP_DAYS_DEFAULT),
        Some(v) => match v.parse::<i64>() {
            Ok(n) if (1..=3650).contains(&n) => Ok(n),
            _ => Err(format!(
                "{IP_DAYS_ENV} must be a whole number of days from 1 to 3650; using {IP_DAYS_DEFAULT}"
            )),
        },
    }
}

/// How many days the raw client IP is kept (read once).
pub(crate) fn retention_days() -> i64 {
    static DAYS: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *DAYS.get_or_init(
        || match parse_ip_days(std::env::var(IP_DAYS_ENV).ok().as_deref()) {
            Ok(n) => n,
            Err(why) => {
                tracing::warn!("{why}");
                IP_DAYS_DEFAULT
            }
        },
    )
}

/// Forget the IP of every row older than `days` at `now`: `ip` NULL,
/// `ip_purged_at` set. The location and network stay. Returns the count.
pub(crate) async fn purge(pool: &SqlitePool, days: i64, now: chrono::DateTime<chrono::Utc>) -> u64 {
    let cutoff = (now - chrono::Duration::days(days))
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();
    let stamp = now.format("%Y-%m-%d %H:%M:%S").to_string();
    match sqlx::query(
        "UPDATE ilia_booking_clients SET ip = NULL, ip_purged_at = ?
          WHERE ip IS NOT NULL AND created_at < ?",
    )
    .bind(&stamp)
    .bind(&cutoff)
    .execute(pool)
    .await
    {
        Ok(done) => {
            let n = done.rows_affected();
            if n > 0 {
                tracing::info!(
                    rows = n,
                    days,
                    "client IP addresses removed after retention"
                );
            }
            n
        }
        Err(e) => {
            tracing::warn!(error = %e, "could not remove old client IP addresses");
            0
        }
    }
}

/// The hourly IP purge, until the shutdown flag is set. Started by
/// `calrs serve`, whatever else is configured.
pub(crate) async fn purge_loop(pool: SqlitePool, mut stop: tokio::sync::watch::Receiver<bool>) {
    let days = retention_days();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        if *stop.borrow() {
            return;
        }
        tokio::select! {
            _ = tick.tick() => {
                purge(&pool, days, chrono::Utc::now()).await;
            }
            _ = stop.changed() => return,
        }
    }
}

#[cfg(test)]
mod tests;
