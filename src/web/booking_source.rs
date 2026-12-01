//! ilia fork: where a booking came from, on the web side (CLAUDE.md "Booking
//! source (ilia fork)"; the pure part and the storage are
//! `crate::booking_source`).
//!
//! 1. **Capture** ([`middleware`], GET on a booking surface): the page the
//!    guest came from is the `src` parameter (the widget's host page, which
//!    `assets/embed.js` sends, or one carried from an earlier page of the
//!    flow), else the request's `Referer` when its origin is not this
//!    instance's own (`CALRS_BASE_URL`'s origin, or the `Host` the browser
//!    asked). `utm_source`, `utm_medium` and `utm_campaign` come from the
//!    query. Everything goes through the sanitizers of
//!    `crate::booking_source`; an unusable value is dropped silently.
//! 2. **Carry**: the result sits in a task-local while the page renders.
//!    `booking_source_qs()` gives `&src=…&utm_source=…` for the slot page's
//!    links (and its own URL, so a reload, the time zone change and the
//!    language switcher keep it) and the form's "back" link;
//!    `booking_source_fields()` gives the form's hidden fields.
//! 3. **Record** ([`posted`], the booking POST handlers): the hidden fields
//!    sanitized again, the channel (`widget` when the POST is embedded,
//!    `link` with a page, else `direct`; `debug` inside [`as_debug`]) and,
//!    for the widget, whether the page's origin is in `CALRS_EMBED_ORIGINS`.
//!    `crate::booking_source::save` writes it in the booking's transaction.

use std::collections::HashMap;

use axum::extract::Request;
use axum::http::{header, HeaderMap, Method};
use axum::middleware::Next;
use axum::response::Response;
use minijinja::Environment;
use sqlx::SqlitePool;

use crate::booking_source::{origin_of, page_url, utm, Channel, Source};

/// The parameters a booking page carries, in this order.
const PARAMS: [&str; 4] = ["src", "utm_source", "utm_medium", "utm_campaign"];

/// What a GET page passes on: the page and the UTM tags, sanitized.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Carry {
    pub(crate) page_url: Option<String>,
    pub(crate) utm: [Option<String>; 3],
}

impl Carry {
    /// `(name, value)` of every value present, in [`PARAMS`] order.
    fn pairs(&self) -> Vec<(&'static str, &str)> {
        let values = [
            self.page_url.as_deref(),
            self.utm[0].as_deref(),
            self.utm[1].as_deref(),
            self.utm[2].as_deref(),
        ];
        PARAMS
            .into_iter()
            .zip(values)
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect()
    }

    /// `&src=…&utm_source=…`, URL-encoded; empty when there is nothing.
    pub(crate) fn query(&self) -> String {
        self.pairs()
            .into_iter()
            .map(|(k, v)| format!("&{k}={}", urlencoding::encode(v)))
            .collect()
    }
}

tokio::task_local! {
    /// The source of the GET booking page being rendered.
    static CARRY: Option<Carry>;
    /// Set around the debug booking page's call into the booking handler.
    static DEBUG: ();
}

/// The first value of `key` in a raw query, `+` and percent-decoded.
fn param(query: Option<&str>, key: &str) -> Option<String> {
    query?.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        (k == key)
            .then(|| {
                urlencoding::decode(&v.replace('+', " "))
                    .ok()
                    .map(|v| v.into_owned())
            })
            .flatten()
    })
}

/// `scheme://host[:port]` of an absolute URL, lower-cased.
fn origin(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url.trim()).ok()?;
    let origin = parsed.origin();
    origin
        .is_tuple()
        .then(|| origin.ascii_serialization().to_ascii_lowercase())
}

/// The `Referer` as a page URL, when it is another site's: not this
/// instance's base URL origin, and not the host the browser asked for
/// (a second name of this instance, an onion mirror).
fn external_referer(headers: &HeaderMap, authority: Option<&str>) -> Option<String> {
    let raw = headers.get(header::REFERER)?.to_str().ok()?;
    let page = page_url(raw)?;
    let from = origin_of(&page);
    if crate::settings::base_url()
        .and_then(|base| origin(&base))
        .is_some_and(|own| own == from)
    {
        return None;
    }
    let asked = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .or(authority)
        .map(|h| h.trim().to_ascii_lowercase());
    let host_port = from.split_once("://").map(|(_, h)| h).unwrap_or(from);
    if asked.is_some_and(|asked| asked == host_port) {
        return None;
    }
    Some(page)
}

/// What a GET booking page captures from its query and headers.
pub(crate) fn capture(query: Option<&str>, headers: &HeaderMap, authority: Option<&str>) -> Carry {
    let page_url = param(query, "src")
        .as_deref()
        .and_then(page_url)
        .or_else(|| external_referer(headers, authority));
    let tag = |key| param(query, key).as_deref().and_then(utm);
    Carry {
        page_url,
        utm: [tag("utm_source"), tag("utm_medium"), tag("utm_campaign")],
    }
}

/// Capture the source of a GET booking page for its render.
pub(super) async fn middleware(request: Request, next: Next) -> Response {
    let get = matches!(*request.method(), Method::GET | Method::HEAD);
    let carry = (get && super::is_embeddable_path(request.uri().path())).then(|| {
        capture(
            request.uri().query(),
            request.headers(),
            request.uri().authority().map(|a| a.as_str()),
        )
    });
    CARRY.scope(carry, next.run(request)).await
}

fn current() -> Option<Carry> {
    CARRY.try_with(|c| c.clone()).ok().flatten()
}

/// `booking_source_qs()`: `&src=…&utm_…=…` of the page being rendered.
fn booking_source_qs() -> String {
    current().map(|c| c.query()).unwrap_or_default()
}

/// `booking_source_fields()`: `[name, value]` of the form's hidden fields.
fn booking_source_fields() -> Vec<Vec<String>> {
    current()
        .map(|c| {
            c.pairs()
                .into_iter()
                .map(|(k, v)| vec![k.to_string(), v.to_string()])
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn register(env: &mut Environment<'static>) {
    env.add_function("booking_source_qs", booking_source_qs);
    env.add_function("booking_source_fields", booking_source_fields);
}

/// Run a booking handler as the admin's debug booking page: what it books
/// is recorded with the `debug` channel. Nothing a guest posts can set it.
pub(crate) async fn as_debug<F: std::future::Future>(f: F) -> F::Output {
    DEBUG.scope((), f).await
}

/// The source a booking POST records: the form's hidden fields sanitized
/// again, the channel from the request (embedded or not), and for the
/// widget whether the page's origin is a configured embed origin.
pub(super) fn posted(
    embed_origins: &super::embed_origins::EmbedOrigins,
    embedded: bool,
    src: Option<&str>,
    tags: [Option<&str>; 3],
) -> Source {
    if DEBUG.try_with(|_| ()).is_ok() {
        return Source {
            channel: Channel::Debug,
            ..Source::default()
        };
    }
    let page = src.and_then(page_url);
    let channel = if embedded {
        Channel::Widget
    } else if page.is_some() {
        Channel::Link
    } else {
        Channel::Direct
    };
    let origin_listed = match (&page, channel) {
        (Some(p), Channel::Widget) => embed_origins.listed(origin_of(p)),
        _ => None,
    };
    let [us, um, uc] = tags.map(|t| t.and_then(utm));
    Source {
        channel,
        page_url: page,
        origin_listed,
        utm_source: us,
        utm_medium: um,
        utm_campaign: uc,
    }
}

/// The bookings dashboard's source lines, by booking id, in `lang`.
pub(super) async fn dashboard_labels(
    pool: &SqlitePool,
    ids: &[String],
    lang: &str,
) -> HashMap<String, String> {
    crate::booking_source::load_many(pool, ids)
        .await
        .into_iter()
        .map(|(id, source)| (id, source.summary(lang)))
        .collect()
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
    fn src_wins_over_the_referer_and_utm_is_read() {
        let c = capture(
            Some("embed=1&src=https%3A%2F%2Filia.ae%2Fcontacts%2F%3Fx%3D1&utm_source=tg&utm_campaign=dec+sale"),
            &headers(&[("referer", "https://ilia.ae/")]),
            None,
        );
        assert_eq!(c.page_url.as_deref(), Some("https://ilia.ae/contacts/"));
        assert_eq!(c.utm, [Some("tg".into()), None, Some("dec sale".into())]);
        assert_eq!(
            c.query(),
            "&src=https%3A%2F%2Filia.ae%2Fcontacts%2F&utm_source=tg&utm_campaign=dec%20sale"
        );
    }

    #[test]
    fn the_first_value_counts() {
        let c = capture(
            Some("src=https%3A%2F%2Fa.example%2F&src=https%3A%2F%2Fb.example%2F"),
            &HeaderMap::new(),
            None,
        );
        assert_eq!(c.page_url.as_deref(), Some("https://a.example/"));
    }

    #[test]
    fn an_external_referer_counts_and_our_own_does_not() {
        let c = capture(
            None,
            &headers(&[("referer", "https://www.linkedin.com/feed/?trk=x")]),
            None,
        );
        assert_eq!(
            c.page_url.as_deref(),
            Some("https://www.linkedin.com/feed/")
        );
        let own = capture(
            None,
            &headers(&[
                ("referer", "https://book.example.com/u/a/b?tz=UTC"),
                ("host", "book.example.com"),
            ]),
            None,
        );
        assert_eq!(own.page_url, None);
        let own_onion = capture(
            None,
            &headers(&[("referer", "http://abc.onion/u/a/b")]),
            Some("abc.onion"),
        );
        assert_eq!(own_onion.page_url, None);
    }

    #[test]
    fn an_invalid_src_falls_back_to_the_referer_or_nothing() {
        let c = capture(Some("src=javascript%3Aalert(1)"), &HeaderMap::new(), None);
        assert_eq!(c, Carry::default());
        assert_eq!(c.query(), "");
    }

    #[test]
    fn posted_channels() {
        use super::super::embed_origins::EmbedOrigins;
        let list = EmbedOrigins::Only(vec!["https://ilia.ae".into()]);
        let w = posted(&list, true, Some("https://ilia.ae/contacts/"), [None; 3]);
        assert_eq!(w.channel, Channel::Widget);
        assert_eq!(w.origin_listed, Some(true));
        let other = posted(&list, true, Some("https://evil.example/x"), [None; 3]);
        assert_eq!(other.origin_listed, Some(false));
        let any = posted(
            &EmbedOrigins::Any,
            true,
            Some("https://ilia.ae/"),
            [None; 3],
        );
        assert_eq!(any.origin_listed, None);
        let link = posted(
            &list,
            false,
            Some("https://t.me/"),
            [Some("tg"), None, None],
        );
        assert_eq!(link.channel, Channel::Link);
        assert_eq!(link.origin_listed, None);
        assert_eq!(link.utm_source.as_deref(), Some("tg"));
        let direct = posted(&list, false, Some("ftp://x/"), [None; 3]);
        assert_eq!(direct.channel, Channel::Direct);
        assert_eq!(direct.page_url, None);
    }

    #[tokio::test]
    async fn the_debug_page_records_its_own_channel() {
        use super::super::embed_origins::EmbedOrigins;
        let s = as_debug(async {
            posted(
                &EmbedOrigins::Any,
                true,
                Some("https://ilia.ae/"),
                [Some("x"), None, None],
            )
        })
        .await;
        assert_eq!(
            s,
            Source {
                channel: Channel::Debug,
                ..Source::default()
            }
        );
    }
}
