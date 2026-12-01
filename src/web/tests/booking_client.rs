//! ilia fork: the guest's client (`crate::booking_client`,
//! `web::booking_client`): filled silently on the booking form, recorded
//! with the booking, shown to hosts only.

use super::*;
use crate::booking_client::geoip;
use crate::telegram::fake;

const BASE: &str = "https://book.example.test";
const HOST_CHAT: i64 = 555000222;
const CHROME_MAC: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";

fn body_for(csrf: &str, email: &str, time: &str, extra: &str) -> String {
    format!(
        "_csrf={csrf}&date={}&time={time}&name=Guest&email={}&tz=UTC{extra}",
        far_future_monday(),
        urlencoding::encode(email)
    )
}

/// The browser's fields as `assets/booking-client.js` fills them, the clock
/// three minutes slow.
fn client_fields() -> String {
    let now = chrono::Utc::now().timestamp_millis() - 180_000;
    format!(
        "&cl_langs=ru-RU%2Cen&cl_tz=Asia%2FDubai&cl_now={now}&cl_screen=1512x982%402\
         &cl_touch=0&cl_scheme=dark"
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

/// A guest in Dubai behind the trusted local proxy, on Chrome for macOS.
fn dubai_headers() -> Vec<(&'static str, &'static str)> {
    vec![
        ("x-forwarded-for", "94.200.1.2"),
        ("user-agent", CHROME_MAC),
        ("accept-language", "ru-RU,ru;q=0.9,en;q=0.8"),
    ]
}

type Row = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
);

async fn row_of(pool: &SqlitePool, email: &str) -> Option<Row> {
    sqlx::query_as(
        "SELECT c.ip, c.country_code, c.city, c.asn, c.user_agent, c.accept_language,
                c.languages, c.browser_timezone, c.clock_skew_s, c.screen
           FROM ilia_booking_clients c JOIN bookings b ON b.id = c.booking_id
          WHERE b.guest_email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
    .unwrap()
}

fn unescape(html: &str) -> String {
    html.replace("&#x2f;", "/")
        .replace("&#x27;", "'")
        .replace("&#x3d;", "=")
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

/// The booking form, plain and in the widget, carries the empty fields and
/// the same-origin script; the script reads nothing that prompts.
#[tokio::test]
async fn the_form_carries_the_fields_and_the_script() {
    let (app, _, _, _) = setup_test_app().await;
    for uri in [
        booking_form_uri(None),
        format!("{}&embed=1", booking_form_uri(None)),
    ] {
        let form = page(&app, get(&uri)).await;
        for name in [
            "cl_langs",
            "cl_tz",
            "cl_now",
            "cl_screen",
            "cl_touch",
            "cl_scheme",
        ] {
            assert!(
                form.contains(&format!(
                    "<input type=\"hidden\" name=\"{name}\" value=\"\">"
                )),
                "{name} in {uri}"
            );
        }
        assert!(form.contains("<script src=\"/static/booking-client.js\" defer></script>"));
    }
    let resp = app
        .clone()
        .oneshot(get("/static/booking-client.js"))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers().get("content-type").unwrap(),
        "application/javascript; charset=utf-8"
    );
    let js = body_string(resp).await;
    assert_eq!(js, include_str!("../../../assets/booking-client.js"));
    for needed in [
        "navigator.languages",
        "resolvedOptions().timeZone",
        "Date.now()",
        "devicePixelRatio",
        "maxTouchPoints",
        "prefers-color-scheme",
        "'formdata'",
    ] {
        assert!(js.contains(needed), "{needed}");
    }
    // Nothing that asks the guest or fingerprints: no prompt, no storage,
    // no request of its own.
    for never in [
        "geolocation",
        "getContext",
        "toDataURL",
        "AudioContext",
        "localStorage",
        "document.cookie",
        "fetch(",
        "XMLHttpRequest",
        "sendBeacon",
        "Notification",
    ] {
        assert!(!js.contains(never), "{never}");
    }
}

/// A booking from Dubai: the row holds the address, its place and network
/// from the GeoIP files, the headers and the browser's fields; the guest's
/// page shows none of it.
#[tokio::test]
async fn a_booking_records_the_client() {
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, _, _) = setup_test_app().await;
    let csrf = "cl-record";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book?embed=1",
            csrf,
            &body_for(csrf, "dubai@test.com", "10:00", &client_fields()),
            &dubai_headers(),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = body_string(resp).await;
    for hidden in ["94.200.1.2", "DB-IP", "Emirates", "Chrome 142", "1512"] {
        assert!(!body.contains(hidden), "{hidden} shown to the guest");
    }
    let (ip, cc, city, asn, ua, al, langs, tz, skew, screen) =
        row_of(&pool, "dubai@test.com").await.unwrap();
    assert_eq!(ip.as_deref(), Some("94.200.1.2"));
    assert_eq!(cc.as_deref(), Some("AE"));
    assert_eq!(city.as_deref(), Some("Dubai (Al Sufouh)"));
    assert_eq!(asn, Some(15802));
    assert_eq!(ua.as_deref(), Some(CHROME_MAC));
    assert_eq!(al.as_deref(), Some("ru-RU,ru;q=0.9,en;q=0.8"));
    assert_eq!(langs.as_deref(), Some("ru-RU,en"));
    assert_eq!(tz.as_deref(), Some("Asia/Dubai"));
    let skew = skew.unwrap();
    assert!((-185..=-175).contains(&skew), "{skew}");
    assert_eq!(screen.as_deref(), Some("1512x982@2"));
}

/// Garbage and oversized fields are dropped and the booking stands; with
/// no GeoIP files there is no location; a spoofed X-Forwarded-For from an
/// untrusted peer is not believed (the test router's peer is a trusted
/// local proxy, so the last hop it names counts).
#[tokio::test]
async fn garbage_is_dropped_and_the_booking_stands() {
    let (app, pool, _, _) = setup_test_app().await;
    let csrf = "cl-garbage";
    let long_ua = format!("Mozilla/5.0 {}", "x".repeat(3000));
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(
                csrf,
                "junk@test.com",
                "10:00",
                &format!(
                    "&cl_langs={}&cl_tz=Mars%2FOlympus&cl_now=-1&cl_screen=%3Cb%3E\
                     &cl_touch=2&cl_scheme=blue",
                    "en%2C".repeat(3000)
                ),
            ),
            &[
                ("x-forwarded-for", "94.200.1.2"),
                ("user-agent", &long_ua),
                ("accept-language", &"ru,".repeat(200)),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let (ip, cc, city, asn, ua, al, langs, tz, skew, screen) =
        row_of(&pool, "junk@test.com").await.unwrap();
    assert_eq!(ip.as_deref(), Some("94.200.1.2"));
    assert_eq!((cc, city, asn), (None, None, None), "no GeoIP files");
    let ua = ua.unwrap();
    assert_eq!(ua.len(), crate::booking_client::USER_AGENT_MAX);
    assert!(al.unwrap().len() <= crate::booking_client::ACCEPT_LANGUAGE_MAX);
    assert_eq!((langs, tz, skew, screen), (None, None, None, None));
    let (touch, scheme): (Option<i64>, Option<String>) =
        sqlx::query_as("SELECT touch, color_scheme FROM ilia_booking_clients")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((touch, scheme), (None, None));
}

/// The team and legacy URL shapes record it too, and a booking with no
/// JavaScript (empty fields) still records what the server saw.
#[tokio::test]
async fn every_url_shape_records_it() {
    let (app, pool, _, _) = setup_test_app().await;
    seed_team_event_type(&pool).await;
    let csrf = "cl-shapes";
    for (uri, email, time) in [
        (
            "/team/horizon-team/team-sync/book",
            "team@test.com",
            "10:00",
        ),
        ("/test-meeting/book", "legacy@test.com", "11:00"),
    ] {
        let resp = app
            .clone()
            .oneshot(post_book(
                uri,
                csrf,
                &body_for(
                    csrf,
                    email,
                    time,
                    "&cl_langs=&cl_tz=&cl_now=&cl_screen=&cl_touch=&cl_scheme=",
                ),
                &[
                    ("x-forwarded-for", "2a00:1450:4001::1"),
                    ("user-agent", "curl/8.7.1"),
                ],
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "{uri}");
        let (ip, .., ua, _, langs, _, _, _) = row_of(&pool, email).await.unwrap();
        assert_eq!(ip.as_deref(), Some("2a00:1450:4001::1"), "{uri}");
        assert_eq!(ua.as_deref(), Some("curl/8.7.1"));
        assert_eq!(langs, None);
    }
}

/// The dashboard: a second quiet line, escaped, the credit the only link;
/// a booking without a row has none.
#[tokio::test]
async fn the_dashboard_shows_the_line_to_the_host() {
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, session, et_id) = setup_test_app().await;
    let csrf = "cl-dash";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "dash@test.com", "10:00", &client_fields()),
            &dubai_headers(),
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
    let dash = page(&app, get_authed("/dashboard/bookings", &session)).await;
    assert!(
        dash.contains(
            "Client: Dubai, United Arab Emirates · Emirates Integrated Telecommunications Company PJSC (AS15802) · 94.200.1.2 · Chrome 142 · macOS · desktop · ru-RU, en · screen 1512×982@2 · device time zone Asia/Dubai · clock 3 min behind · <a class=\"booking-client-credit\" href=\"https://db-ip.com\""
        ),
        "{dash}"
    );
    assert_eq!(dash.matches("class=\"booking-client\"").count(), 1);
    // In Russian, the country and the words are Russian.
    sqlx::query("UPDATE users SET language = 'ru' WHERE username = 'testuser'")
        .execute(&pool)
        .await
        .unwrap();
    let dash = page(&app, get_authed("/dashboard/bookings", &session)).await;
    assert!(
        dash.contains("Клиент: Dubai, Объединенные Арабские Эмираты · "),
        "{dash}"
    );
    assert!(dash.contains("компьютер · ru-RU, en · экран 1512×982@2 · часовой пояс устройства Asia/Dubai · часы отстают на 3 мин"));
    assert!(dash.contains(">IP-геолокация: DB-IP</a>"));

    // Escaped: a hand-edited network name is text.
    sqlx::query("UPDATE ilia_booking_clients SET network = '<b>x</b>'")
        .execute(&pool)
        .await
        .unwrap();
    let dash = page(&app, get_authed("/dashboard/bookings", &session)).await;
    assert!(
        dash.contains("&lt;b&gt;x&lt;&#x2f;b&gt; (AS15802)")
            || dash.contains("&lt;b&gt;x&lt;/b&gt; (AS15802)"),
        "{dash}"
    );
    assert!(!dash.contains("<b>x</b>"));
}

/// The host's new-booking and approval-request emails carry the client
/// rows with the IP and DB-IP's credit; the guest's emails do not.
#[tokio::test]
async fn host_emails_show_it_and_guest_emails_do_not() {
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, _, et_id) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let csrf = "cl-mail";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "m1@test.com", "10:00", &client_fields()),
            &dubai_headers(),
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
            &body_for(csrf, "m2@test.com", "11:00", ""),
            &[
                ("x-forwarded-for", "77.88.8.8"),
                ("user-agent", "curl/8.7.1"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let host = settled_mails_to(&mails, "test@example.com").await;
    assert_eq!(host.len(), 2, "{host:#?}");
    let new = host.iter().find(|m| m.contains("m1@test.com")).unwrap();
    for line in [
        "IP address: 94.200.1.2",
        "Location by IP: Dubai (Al Sufouh), United Arab Emirates (AE) · IP geolocation by DB-IP",
        "Network: Emirates Integrated Telecommunications Company PJSC (AS15802)",
        "Device: Chrome 142 · macOS · desktop · screen 1512×982@2 · dark theme",
        "Languages: ru-RU, en",
        "Device time zone: Asia/Dubai",
        "Device clock: clock 3 min behind",
    ] {
        assert!(new.contains(line), "{line}\n{new}");
    }
    let request = host.iter().find(|m| m.contains("m2@test.com")).unwrap();
    assert!(request.contains("IP address: 77.88.8.8"), "{request}");
    assert!(
        request.contains("Network: YANDEX LLC (AS13238) · IP geolocation by DB-IP"),
        "{request}"
    );
    assert!(request.contains("Device: curl 8.7 · bot"), "{request}");
    for guest in ["m1@test.com", "m2@test.com"] {
        for mail in settled_mails_to(&mails, guest).await {
            for hidden in ["94.200.1.2", "77.88.8.8", "DB-IP", "IP address", "curl"] {
                assert!(!mail.contains(hidden), "{hidden} in {mail}");
            }
        }
    }
}

/// The host's Telegram message about a new booking carries the line,
/// defanged like the source line.
#[tokio::test]
async fn the_hosts_telegram_message_carries_it_defanged() {
    let tg = fake::install_fake("ilia_test_bot").await;
    let _lock = crate::test_support::ENV_LOCK.lock().await;
    let _env = base_url_set();
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, _, _) = setup_test_app().await;
    sqlx::query(
        "INSERT INTO telegram_user_chats (user_id, chat_id, telegram_username)
         SELECT id, ?, 'host_tg' FROM users WHERE email = 'test@example.com'",
    )
    .bind(HOST_CHAT)
    .execute(&pool)
    .await
    .unwrap();
    let csrf = "cl-tg";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "tg@test.com", "10:00", &client_fields()),
            &dubai_headers(),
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
        new.contains("\nClient: Dubai, United Arab Emirates · Emirates Integrated Telecommunications Company PJSC (AS15802) · 94[.]200[.]1[.]2 · Chrome 142 · macOS · desktop · ru-RU, en · screen 1512×982@2 · device time zone Asia/Dubai · clock 3 min behind · IP geolocation by DB-IP"),
        "{new}"
    );
    assert!(!new.contains("94.200.1.2"));
    drop(tg);
}

/// MCP `get_booking` gives it under `guest_supplied.client`; null without
/// one.
#[tokio::test]
async fn the_agent_reads_it_as_guest_supplied() {
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, _, et_id) = setup_test_app().await;
    let csrf = "cl-mcp";
    let resp = app
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "mcp@test.com", "10:00", &client_fields()),
            &dubai_headers(),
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
    let c = &v["guest_supplied"]["client"];
    assert_eq!(c["ip"], "94.200.1.2");
    assert_eq!(c["ip_removed"], false);
    assert_eq!(c["country_code"], "AE");
    assert_eq!(c["country"], "United Arab Emirates");
    assert_eq!(c["region"], "Dubai");
    assert_eq!(c["city"], "Dubai (Al Sufouh)");
    assert_eq!(c["asn"], 15802);
    assert_eq!(
        c["geolocation_credit"],
        "IP geolocation by DB-IP (https://db-ip.com)"
    );
    assert_eq!(c["user_agent"], CHROME_MAC);
    assert_eq!(c["browser"], "Chrome 142");
    assert_eq!(c["os"], "macOS");
    assert_eq!(c["device"], "desktop");
    assert_eq!(c["languages"], serde_json::json!(["ru-RU", "en"]));
    assert_eq!(c["browser_timezone"], "Asia/Dubai");
    assert_eq!(c["screen"], "1512x982@2");
    assert_eq!(c["touch"], false);
    assert_eq!(c["color_scheme"], "dark");
    assert!(v.get("client").is_none(), "only under guest_supplied");

    // Purged: the address goes, the rest stays.
    crate::booking_client::purge(&pool, 1, chrono::Utc::now() + chrono::Duration::days(2)).await;
    let detail = crate::web::agent::ops_bookings::get_booking(&pool, &me, &id)
        .await
        .unwrap();
    let v = serde_json::to_value(&detail).unwrap();
    assert_eq!(v["guest_supplied"]["client"]["ip"], serde_json::Value::Null);
    assert_eq!(v["guest_supplied"]["client"]["ip_removed"], true);
    assert_eq!(v["guest_supplied"]["client"]["country_code"], "AE");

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
    assert_eq!(v["guest_supplied"]["client"], serde_json::Value::Null);
}

/// A guest's reschedule keeps the row; the guest's pages after the booking
/// (cancel, reschedule) never show it.
#[tokio::test]
async fn a_reschedule_keeps_it_and_guest_pages_never_show_it() {
    let _geo = geoip::test_paths(geoip::writer::fixture_paths());
    let (app, pool, _, _) = setup_test_app().await;
    let csrf = "cl-resched";
    let resp = app
        .clone()
        .oneshot(post_book(
            "/u/testuser/test-meeting/book",
            csrf,
            &body_for(csrf, "r@test.com", "10:00", &client_fields()),
            &dubai_headers(),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let before = row_of(&pool, "r@test.com").await;
    assert!(before.is_some());
    let (cancel, token): (String, String) = sqlx::query_as(
        "SELECT cancel_token, reschedule_token FROM bookings WHERE guest_email = 'r@test.com'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for uri in [
        format!("/booking/cancel/{cancel}"),
        format!("/booking/reschedule/{token}"),
    ] {
        let html = page(&app, get(&uri)).await;
        for hidden in ["94.200.1.2", "DB-IP", "Emirates", "Chrome 142"] {
            assert!(!html.contains(hidden), "{hidden} on {uri}");
        }
    }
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
    assert_eq!(row_of(&pool, "r@test.com").await, before);
}
