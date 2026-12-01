//! ilia fork: where a booking came from (`crate::booking_source`,
//! `web::booking_source`): captured on the booking pages, carried through
//! the form, recorded with the booking, shown to hosts only.

use super::*;
use crate::telegram::fake;

const BASE: &str = "https://book.example.test";
const HOST_CHAT: i64 = 555000111;
const PAGE: &str = "https%3A%2F%2Filia.ae%2Fcontacts%2F";

type Row = (
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The source row of the one booking of `email`.
async fn row_of(pool: &SqlitePool, email: &str) -> Option<Row> {
    sqlx::query_as(
        "SELECT s.channel, s.page_url, s.origin_listed, s.utm_source, s.utm_medium, s.utm_campaign
           FROM ilia_booking_sources s JOIN bookings b ON b.id = s.booking_id
          WHERE b.guest_email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
    .unwrap()
}

fn body_for(csrf: &str, email: &str, time: &str, extra: &str) -> String {
    format!(
        "_csrf={csrf}&date={}&time={time}&name=Guest&email={}&tz=UTC{extra}",
        far_future_monday(),
        urlencoding::encode(email)
    )
}

fn post_book(
    uri: &str,
    csrf: &str,
    body: &str,
    headers: &[(&str, &str)],
) -> axum::http::Request<Body> {
    let mut req = axum::http::Request::builder()
        .method("POST")
        .uri(uri)
        .header("cookie", format!("__Host-calrs_csrf={csrf}"))
        .header("content-type", "application/x-www-form-urlencoded");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    req.body(Body::from(body.to_string())).unwrap()
}

fn get_with(uri: &str, headers: &[(&str, &str)]) -> axum::http::Request<Body> {
    let mut req = axum::http::Request::builder().uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    req.body(Body::empty()).unwrap()
}

/// A page as the browser reads it: minijinja escapes `/` in text.
fn unescape(html: &str) -> String {
    html.replace("&#x2f;", "/").replace("&#x27;", "'")
}

async fn page(app: &Router, req: axum::http::Request<Body>) -> String {
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);
    unescape(&body_string(resp).await)
}

fn base_url_set() -> crate::test_support::EnvGuard {
    let env = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", BASE);
    env
}

/// `embed.js` sends the host page's origin and path and its UTM tags, and
/// `config.src: false` turns that off.
#[test]
fn embed_js_sends_the_host_page_and_its_utm_tags() {
    let js = include_str!("../../../assets/embed.js");
    assert!(js.contains("url += sourceParams(config, parsed);"));
    assert!(js.contains("if (config && config.src === false) return '';"));
    assert!(js.contains("'&src=' + encodeURIComponent(location.origin + location.pathname)"));
    assert!(js.contains("['utm_source', 'utm_medium', 'utm_campaign']"));
    // A tag the booking link sets itself is not sent twice.
    assert!(js.contains("!link.searchParams.has(k)"));
    // Never the whole address: no query, fragment or user info.
    assert!(!js.contains("encodeURIComponent(location.href)"));
    assert!(!js.contains("location.hash"));
}

/// The widget: the slot page carries the host page and the tags into its
/// links, the form into hidden fields, and the booking records `widget`.
#[tokio::test]
async fn the_widget_carries_the_host_page_and_records_it() {
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let (app, pool, _, _) = setup_test_app().await;
    let slots = page(
        &app,
        get("/u/testuser/test-meeting?embed=1&lang=ru&src=https%3A%2F%2Filia.ae%2Fcontacts%2F%3Fq%3D1%23f&utm_source=tg"),
    )
    .await;
    assert!(
        slots.contains(&format!("decHtml(\"&amp;src={PAGE}&amp;utm_source=tg\")")),
        "{slots}"
    );
    let form = page(
        &app,
        get(&format!(
            "{}&embed=1&src={PAGE}&utm_source=tg",
            booking_form_uri(None)
        )),
    )
    .await;
    assert!(
        form.contains("<input type=\"hidden\" name=\"src\" value=\"https://ilia.ae/contacts/\">")
    );
    assert!(form.contains("<input type=\"hidden\" name=\"utm_source\" value=\"tg\">"));
    // The way back to the times keeps it too.
    assert!(
        form.contains(&format!(
            "&amp;src={PAGE}&amp;utm_source=tg\" class=\"back-link\""
        )),
        "{form}"
    );

    let csrf = "src-widget";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1&lang=ru",
            csrf,
            &body_for(
                csrf,
                "w@test.com",
                "10:00",
                &format!("&src={PAGE}&utm_source=tg"),
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = body_string(resp).await;
    // Never shown to the guest.
    assert!(!body.contains("ilia.ae"), "{body}");
    assert_eq!(
        row_of(&pool, "w@test.com").await,
        Some((
            "widget".into(),
            Some("https://ilia.ae/contacts/".into()),
            None,
            Some("tg".into()),
            None,
            None
        ))
    );
}

/// A plain page reached from another site takes its `Referer`; our own
/// pages' referer is not a source.
#[tokio::test]
async fn a_link_from_another_site_is_the_referer() {
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let (app, pool, _, _) = setup_test_app().await;
    let slots = page(
        &app,
        get_with(
            "/u/testuser/test-meeting",
            &[("referer", "https://www.linkedin.com/feed/?trk=abc")],
        ),
    )
    .await;
    assert!(
        slots.contains("decHtml(\"&amp;src=https%3A%2F%2Fwww.linkedin.com%2Ffeed%2F\")"),
        "{slots}"
    );
    // Our own page as the referer (base URL, or the host asked): nothing.
    for (referer, host) in [
        (
            "https://book.example.test/u/testuser/test-meeting?tz=UTC",
            "book.example.test",
        ),
        (
            "http://abcdefghijklmnop.onion/u/testuser/test-meeting",
            "abcdefghijklmnop.onion",
        ),
    ] {
        let form = page(
            &app,
            get_with(
                &booking_form_uri(None),
                &[("referer", referer), ("host", host)],
            ),
        )
        .await;
        assert!(!form.contains("name=\"src\""), "{referer}");
    }
    let form = page(
        &app,
        get_with(&booking_form_uri(None), &[("referer", "https://t.me/")]),
    )
    .await;
    assert!(form.contains("name=\"src\" value=\"https://t.me/\""));

    let csrf = "src-link";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "l@test.com",
                "10:00",
                "&src=https%3A%2F%2Fwww.linkedin.com%2Ffeed%2F",
            ),
            &[(
                "referer",
                "https://book.example.test/u/testuser/test-meeting/book",
            )],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        row_of(&pool, "l@test.com").await,
        Some((
            "link".into(),
            Some("https://www.linkedin.com/feed/".into()),
            None,
            None,
            None,
            None
        ))
    );
}

/// Nothing said where from: `direct`, the UTM tags of the link kept; an
/// unusable page or tag is dropped and the booking stands.
#[tokio::test]
async fn direct_visits_and_unusable_values() {
    let (app, pool, _, _) = setup_test_app().await;
    let csrf = "src-direct";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "d@test.com",
                "10:00",
                "&utm_source=telegram&utm_campaign=dec",
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        row_of(&pool, "d@test.com").await,
        Some((
            "direct".into(),
            None,
            None,
            Some("telegram".into()),
            None,
            Some("dec".into())
        ))
    );

    let long = "x".repeat(150);
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "bad@test.com",
                "11:00",
                &format!("&src=javascript%3Aalert(1)&utm_source=%E2%80%AE%07&utm_medium={long}"),
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let (channel, page_url, _, us, um, _) = row_of(&pool, "bad@test.com").await.unwrap();
    assert_eq!((channel.as_str(), page_url, us), ("direct", None, None));
    let um = um.unwrap();
    assert_eq!(um.chars().count(), crate::booking_source::UTM_MAX);
    assert!(um.ends_with('…'));
    // A booking made another way has no source at all.
    let none: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bookings WHERE id NOT IN (SELECT booking_id FROM ilia_booking_sources)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(none, 0);
}

/// The host's new-booking and approval-request emails carry a "Source"
/// row; the guest's emails do not.
#[tokio::test]
async fn host_emails_show_it_and_guest_emails_do_not() {
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let (app, pool, _, et_id) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let csrf = "src-mail";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1",
            csrf,
            &body_for(csrf, "g1@test.com", "10:00", &format!("&src={PAGE}")),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    sqlx::query("UPDATE event_types SET requires_confirmation = 1 WHERE id = ?")
        .bind(&et_id)
        .execute(&pool)
        .await
        .unwrap();
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "g2@test.com",
                "11:00",
                "&src=https%3A%2F%2Ft.me%2F&utm_source=tg",
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let host = settled_mails_to(&mails, "test@example.com").await;
    assert_eq!(host.len(), 2, "{host:#?}");
    let new = host.iter().find(|m| m.contains("g1@test.com")).unwrap();
    assert!(new.contains("Source: ilia.ae/contacts/"), "{new}");
    assert!(new.contains("widget"));
    let request = host.iter().find(|m| m.contains("g2@test.com")).unwrap();
    assert!(request.contains("Source: t.me/"), "{request}");
    assert!(request.contains("utm_source=tg"));
    for guest in ["g1@test.com", "g2@test.com"] {
        for mail in settled_mails_to(&mails, guest).await {
            assert!(!mail.contains("ilia.ae/contacts"), "{mail}");
            assert!(!mail.contains("t.me/"), "{mail}");
            assert!(!mail.contains("utm_source"), "{mail}");
            assert!(!mail.contains("Source:"), "{mail}");
        }
    }
}

/// The bookings dashboard: one quiet line, escaped, never a link; none for
/// a booking without a source.
#[tokio::test]
async fn the_dashboard_shows_it_escaped() {
    let (app, pool, session, et_id) = setup_test_app().await;
    let csrf = "src-dash";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1",
            csrf,
            &body_for(
                csrf,
                "dash@test.com",
                "10:00",
                &format!("&src={PAGE}&utm_campaign=%3Cb%3Ex%3C%2Fb%3E"),
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    insert_test_booking(
        &pool,
        &et_id,
        "2099-01-05T10:00:00",
        "2099-01-05T10:30:00",
        "confirmed",
    )
    .await;
    // A widget page on a site outside the embed list says so.
    sqlx::query("UPDATE ilia_booking_sources SET origin_listed = 0")
        .execute(&pool)
        .await
        .unwrap();
    let dash = page(&app, get_authed("/dashboard/bookings", &session)).await;
    assert!(
        dash.contains("Source: ilia.ae/contacts/ · widget · site not in the embed list · utm_campaign=&lt;b&gt;x&lt;/b&gt;"),
        "{dash}"
    );
    assert!(!dash.contains("<b>x</b>"));
    assert!(!dash.contains("href=\"https://ilia.ae"));
    assert_eq!(dash.matches("class=\"booking-source\"").count(), 1);
}

/// The host's Telegram message about a new booking names the source,
/// defanged: it is what the guest's browser said.
#[tokio::test]
async fn the_hosts_telegram_message_names_it_defanged() {
    let tg = fake::install_fake("ilia_test_bot").await;
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let (app, pool, _, _) = setup_test_app().await;
    sqlx::query(
        "INSERT INTO telegram_user_chats (user_id, chat_id, telegram_username)
         SELECT id, ?, 'host_tg' FROM users WHERE email = 'test@example.com'",
    )
    .bind(HOST_CHAT)
    .execute(&pool)
    .await
    .unwrap();
    let csrf = "src-tg";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1",
            csrf,
            &body_for(
                csrf,
                "tg@test.com",
                "10:00",
                "&src=https%3A%2F%2Fevil.example%2Fpay.now&utm_source=%40bot",
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    tg.flush(&pool).await;
    let texts: Vec<String> = tg
        .sent()
        .into_iter()
        .filter(|(c, _)| *c == HOST_CHAT)
        .map(|(_, m)| m.text)
        .collect();
    let new = texts
        .iter()
        .find(|t| t.starts_with("New booking: Test Meeting"))
        .unwrap_or_else(|| panic!("{texts:#?}"));
    assert!(
        new.contains("\nSource: evil[.]example/pay[.]now · widget · utm_source=[@]bot"),
        "{new}"
    );
    assert!(!new.contains("evil.example"));
    drop(tg);
}

/// MCP `get_booking` gives it under `guest_supplied`; null without one.
#[tokio::test]
async fn the_agent_reads_it_as_guest_supplied() {
    let (app, pool, _, et_id) = setup_test_app().await;
    let csrf = "src-mcp";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1",
            csrf,
            &body_for(
                csrf,
                "mcp@test.com",
                "10:00",
                &format!("&src={PAGE}&utm_medium=social"),
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let me = crate::auth::get_user_by_id(
        &pool,
        &sqlx::query_scalar::<_, String>("SELECT id FROM users WHERE username = 'testuser'")
            .fetch_one(&pool)
            .await
            .unwrap(),
    )
    .await
    .unwrap();
    let id: String =
        sqlx::query_scalar("SELECT id FROM bookings WHERE guest_email = 'mcp@test.com'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let detail = crate::web::agent::ops_bookings::get_booking(&pool, &me, &id)
        .await
        .unwrap();
    let v = serde_json::to_value(&detail).unwrap();
    assert_eq!(
        v["guest_supplied"]["source"],
        serde_json::json!({
            "channel": "widget",
            "page_url": "https://ilia.ae/contacts/",
            "embed_origin_listed": null,
            "utm_source": null,
            "utm_medium": "social",
            "utm_campaign": null,
        })
    );
    assert!(v.get("source").is_none(), "only under guest_supplied");
    let (other, _, _) = insert_test_booking(
        &pool,
        &et_id,
        "2099-01-05T10:00:00",
        "2099-01-05T10:30:00",
        "confirmed",
    )
    .await;
    let detail = crate::web::agent::ops_bookings::get_booking(&pool, &me, &other)
        .await
        .unwrap();
    let v = serde_json::to_value(&detail).unwrap();
    assert_eq!(v["guest_supplied"]["source"], serde_json::Value::Null);
}

/// A guest's reschedule keeps the source; deleting the booking removes it.
#[tokio::test]
async fn a_reschedule_keeps_it_and_a_delete_removes_it() {
    let (app, pool, _, _) = setup_test_app().await;
    let csrf = "src-resched";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "r@test.com", "10:00", "&src=https%3A%2F%2Ft.me%2F"),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let before = row_of(&pool, "r@test.com").await;
    assert!(before.is_some());
    let (id, token, start): (String, String, String) = sqlx::query_as(
        "SELECT id, reschedule_token, start_at FROM bookings WHERE guest_email = 'r@test.com'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let resp = app
        .oneshot(post_form_unauthed(
            &format!("/booking/reschedule/{token}"),
            csrf,
            &format!(
                "_csrf={csrf}&date={}&time=14%3A00&tz=UTC",
                far_future_monday()
            ),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let moved: String = sqlx::query_scalar("SELECT start_at FROM bookings WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(moved, start, "the booking moved");
    assert_eq!(row_of(&pool, "r@test.com").await, before);

    sqlx::query("DELETE FROM bookings WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ilia_booking_sources")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// The other booking URL shapes record it too: the team page and the
/// legacy `/{slug}` page.
#[tokio::test]
async fn team_and_legacy_bookings_record_it() {
    let (app, pool, _, _) = setup_test_app().await;
    seed_team_event_type(&pool).await;
    let (team_slug, et_slug) = ("horizon-team", "team-sync");
    let csrf = "src-shapes";
    let resp = app
        .clone()
        .oneshot(post_book(
            &format!("/team/{team_slug}/{et_slug}/book?embed=1"),
            csrf,
            &body_for(csrf, "team@test.com", "10:00", &format!("&src={PAGE}")),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let (channel, page_url, ..) = row_of(&pool, "team@test.com").await.unwrap();
    assert_eq!(
        (channel.as_str(), page_url.as_deref()),
        ("widget", Some("https://ilia.ae/contacts/"))
    );
    let resp = app
        .oneshot(post_book(
            "/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "legacy@test.com",
                "11:00",
                "&src=https%3A%2F%2Ft.me%2F",
            ),
            &[],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let (channel, page_url, ..) = row_of(&pool, "legacy@test.com").await.unwrap();
    assert_eq!(
        (channel.as_str(), page_url.as_deref()),
        ("link", Some("https://t.me/"))
    );
}
