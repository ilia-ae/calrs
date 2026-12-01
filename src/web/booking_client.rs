//! ilia fork: the guest's client, on the web side (CLAUDE.md "Booking
//! client (ilia fork)"; the pure part, the GeoIP lookup and the storage are
//! `crate::booking_client`).
//!
//! 1. **Ask nothing**: the booking form (`book.html`, every URL shape, the
//!    widget included, and the admin's debug booking page) includes
//!    `partials/ilia_booking_client.html`: six empty hidden fields and
//!    `/static/booking-client.js` (same origin, so no CSP change), which
//!    fills them from what any page can read without a prompt
//!    (`navigator.languages`, `Intl` time zone, `Date.now()`, the screen,
//!    `maxTouchPoints`, `prefers-color-scheme`). Without JavaScript they
//!    post empty and are dropped.
//! 2. **Record** ([`posted`], the booking POST handlers, before the
//!    booking's transaction): the client address (`client_address`), its
//!    GeoIP answer (on the blocking pool), the `User-Agent` and
//!    `Accept-Language` headers, and the form's fields, each sanitized by
//!    `crate::booking_client`; `crate::booking_client::save` writes the row
//!    in the booking's transaction, next to the source.
//! 3. **Show** ([`dashboard_labels`]): the bookings dashboard's second quiet
//!    line under the source line.

use std::collections::HashMap;

use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::booking_client::{self as bc, Client};
use crate::trusted_proxies::ClientAddress;

/// The script's path.
pub(crate) const SCRIPT_PATH: &str = "/static/booking-client.js";

/// The booking form's hidden fields that `assets/booking-client.js` fills.
/// Guest input: every value is checked again and dropped when unusable.
#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct ClientForm {
    /// `navigator.languages`, comma-joined.
    #[serde(default)]
    pub(crate) cl_langs: Option<String>,
    /// `Intl.DateTimeFormat().resolvedOptions().timeZone`.
    #[serde(default)]
    pub(crate) cl_tz: Option<String>,
    /// `Date.now()` when the form was sent, in milliseconds.
    #[serde(default)]
    pub(crate) cl_now: Option<String>,
    /// `WxH@dpr`.
    #[serde(default)]
    pub(crate) cl_screen: Option<String>,
    /// `1` when `navigator.maxTouchPoints > 0`, else `0`.
    #[serde(default)]
    pub(crate) cl_touch: Option<String>,
    /// `light` or `dark` (`prefers-color-scheme`).
    #[serde(default)]
    pub(crate) cl_scheme: Option<String>,
}

impl ClientForm {
    /// The values for a form that posts them again (the TON "the price
    /// changed" page, the debug page's call). The clock is left out of a
    /// repost by `with_clock = false`: the guest sends it later than it
    /// was read.
    pub(crate) fn pairs(&self, with_clock: bool) -> Vec<(&'static str, String)> {
        [
            ("cl_langs", &self.cl_langs),
            ("cl_tz", &self.cl_tz),
            ("cl_now", if with_clock { &self.cl_now } else { &None }),
            ("cl_screen", &self.cl_screen),
            ("cl_touch", &self.cl_touch),
            ("cl_scheme", &self.cl_scheme),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.as_ref().map(|v| (k, v.clone())))
        .collect()
    }
}

/// The address a booking records: the client itself, or the one a trusted
/// proxy named; never a proxy's own address or a placeholder.
fn address(headers: &HeaderMap) -> Option<String> {
    match super::client_address(headers) {
        ClientAddress::Direct(ip) | ClientAddress::Forwarded(ip) => bc::ip_text(&ip),
        ClientAddress::Proxy(_) | ClientAddress::Unparseable | ClientAddress::Unknown => None,
    }
}

/// The client a booking POST records. Looks the address up in the GeoIP
/// files (on the blocking pool), so call it before the booking's
/// transaction starts. `booked_tz` is the zone the guest picked.
pub(crate) async fn posted(
    headers: &HeaderMap,
    form: &ClientForm,
    booked_tz: Option<&str>,
) -> Client {
    let now_ms = chrono::Utc::now().timestamp_millis();
    let ip = address(headers);
    let geo = bc::geoip::locate(ip.as_deref()).await;
    let header_bytes = |name: header::HeaderName| headers.get(name).map(|v| v.as_bytes());
    let field = |v: &Option<String>| v.as_deref().unwrap_or("").to_string();
    Client {
        ip,
        ip_purged_at: None,
        geo,
        user_agent: header_bytes(header::USER_AGENT).and_then(bc::user_agent),
        accept_language: header_bytes(header::ACCEPT_LANGUAGE).and_then(bc::accept_language),
        languages: bc::languages(&field(&form.cl_langs)),
        browser_timezone: bc::timezone(&field(&form.cl_tz)),
        clock_skew_s: bc::clock_skew(&field(&form.cl_now), now_ms),
        screen: bc::screen(&field(&form.cl_screen)),
        touch: bc::flag(&field(&form.cl_touch)),
        color_scheme: bc::color_scheme(&field(&form.cl_scheme)),
        booked_timezone: booked_tz.map(str::to_string),
    }
}

/// One bookings-dashboard line: the text, and whether it shows a location
/// from DB-IP (the template then adds the credit link).
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Label {
    pub(super) line: String,
    pub(super) credit: bool,
}

/// The bookings dashboard's client lines, by booking id, in `lang`.
pub(super) async fn dashboard_labels(
    pool: &SqlitePool,
    ids: &[String],
    lang: &str,
) -> HashMap<String, Label> {
    bc::load_many(pool, ids)
        .await
        .into_iter()
        .filter_map(|(id, client)| {
            let line = client.summary(lang)?;
            Some((
                id,
                Label {
                    line,
                    credit: client.located(),
                },
            ))
        })
        .collect()
}

/// `GET /static/booking-client.js`.
async fn script() -> Response {
    static SCRIPT: &str = include_str!("../../assets/booking-client.js");
    (
        StatusCode::OK,
        [
            ("Content-Type", "application/javascript; charset=utf-8"),
            ("Cache-Control", "public, max-age=3600"),
        ],
        SCRIPT,
    )
        .into_response()
}

pub(super) fn router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new().route(SCRIPT_PATH, get(script))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, HeaderValue::from_str(v).unwrap());
        }
        h
    }

    #[test]
    fn repost_pairs_leave_the_clock_out() {
        let form = ClientForm {
            cl_langs: Some("ru".into()),
            cl_now: Some("1".into()),
            ..ClientForm::default()
        };
        assert_eq!(form.pairs(false), vec![("cl_langs", "ru".to_string())]);
        assert_eq!(form.pairs(true).len(), 2);
    }

    #[tokio::test]
    async fn the_client_address_only_when_it_is_the_clients() {
        // A direct, untrusted peer is the client.
        let direct = headers(&[(super::super::PEER_ADDR_HEADER, "94.200.1.2")]);
        assert_eq!(address(&direct).as_deref(), Some("94.200.1.2"));
        // An untrusted peer's X-Forwarded-For is not believed.
        let spoof = headers(&[
            (super::super::PEER_ADDR_HEADER, "94.200.1.2"),
            ("x-forwarded-for", "8.8.8.8"),
        ]);
        assert_eq!(address(&spoof).as_deref(), Some("94.200.1.2"));
        // A trusted proxy names the client.
        let proxied = headers(&[
            (super::super::PEER_ADDR_HEADER, "127.0.0.1"),
            ("x-forwarded-for", "2a00:1450:4001::1"),
        ]);
        assert_eq!(address(&proxied).as_deref(), Some("2a00:1450:4001::1"));
        // The proxy itself, garbage, or no peer: nothing.
        let proxy_only = headers(&[(super::super::PEER_ADDR_HEADER, "127.0.0.1")]);
        assert_eq!(address(&proxy_only), None);
        let garbage = headers(&[
            (super::super::PEER_ADDR_HEADER, "127.0.0.1"),
            ("x-forwarded-for", "not-an-ip"),
        ]);
        assert_eq!(address(&garbage), None);
        assert_eq!(address(&HeaderMap::new()), None);
    }

    #[tokio::test]
    async fn posted_keeps_what_is_valid_and_drops_the_rest() {
        let _g = bc::geoip::test_paths(bc::geoip::writer::fixture_paths());
        let h = headers(&[
            (super::super::PEER_ADDR_HEADER, "127.0.0.1"),
            ("x-forwarded-for", "94.200.1.2"),
            ("user-agent", "curl/8.7.1"),
            ("accept-language", "ru-RU,ru;q=0.9"),
        ]);
        let now = chrono::Utc::now().timestamp_millis();
        let form = ClientForm {
            cl_langs: Some("ru-RU,en,<x>".into()),
            cl_tz: Some("Asia/Dubai".into()),
            cl_now: Some((now - 600_000).to_string()),
            cl_screen: Some("390x844@3".into()),
            cl_touch: Some("1".into()),
            cl_scheme: Some("light".into()),
        };
        let c = posted(&h, &form, Some("Europe/Moscow")).await;
        assert_eq!(c.ip.as_deref(), Some("94.200.1.2"));
        assert_eq!(c.geo.country_code.as_deref(), Some("AE"));
        assert_eq!(c.geo.asn, Some(15802));
        assert_eq!(c.user_agent.as_deref(), Some("curl/8.7.1"));
        assert_eq!(c.accept_language.as_deref(), Some("ru-RU,ru;q=0.9"));
        assert_eq!(c.languages, vec!["ru-RU", "en"]);
        assert_eq!(c.browser_timezone.as_deref(), Some("Asia/Dubai"));
        let skew = c.clock_skew_s.unwrap();
        assert!((-602..=-598).contains(&skew), "{skew}");
        assert_eq!(c.screen.as_deref(), Some("390x844@3"));
        assert_eq!(c.touch, Some(true));
        assert_eq!(c.color_scheme.as_deref(), Some("light"));
        assert_eq!(c.booked_timezone.as_deref(), Some("Europe/Moscow"));

        let junk = ClientForm {
            cl_langs: Some("x".repeat(5000)),
            cl_tz: Some("Nowhere".into()),
            cl_now: Some("yesterday".into()),
            cl_screen: Some("big".into()),
            cl_touch: Some("maybe".into()),
            cl_scheme: Some("<b>".into()),
        };
        let c = posted(&HeaderMap::new(), &junk, None).await;
        assert_eq!(
            c,
            Client::default(),
            "nothing usable, and no headers: an empty client"
        );
    }
}
