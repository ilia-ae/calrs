//! ilia fork: the booking source (`crate::booking_source`) of a TON-priced
//! booking and of the admin's debug booking page. A child of the TON tests,
//! for their chain and `Env`.

use super::*;

async fn source_of(e: &Env, bid: &str) -> Option<(String, Option<String>, Option<String>)> {
    sqlx::query_as(
        "SELECT channel, page_url, utm_source FROM ilia_booking_sources WHERE booking_id = ?",
    )
    .bind(bid)
    .fetch_optional(&e.pool)
    .await
    .unwrap()
}

/// Recorded in the booking's transaction, with the invoice; kept through
/// the payment; on the dashboard once paid.
#[tokio::test]
async fn a_priced_booking_keeps_its_source_through_the_payment() {
    let e = env().await;
    let body = format!(
        "_csrf={CSRF}&date={}&time=10:00&name=Guest+Name&email=p%40test.com&tz=UTC\
         &src=https%3A%2F%2Filia.ae%2Fcontacts%2F&utm_source=tg",
        far_future_monday()
    );
    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/u/testuser/test-meeting/book?embed=1")
        .header("cookie", format!("__Host-calrs_csrf={CSRF}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .header("x-forwarded-for", "198.51.100.7")
        .body(Body::from(body))
        .unwrap();
    let resp = e.app().oneshot(req).await.unwrap();
    // Inside the widget the payment page opens in the whole window: a page
    // with its link, not a redirect.
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let (bid, token): (String, String) =
        sqlx::query_as("SELECT booking_id, pay_token FROM ton_invoices")
            .fetch_one(&e.pool)
            .await
            .unwrap();
    let expected = Some((
        "widget".to_string(),
        Some("https://ilia.ae/contacts/".to_string()),
        Some("tg".to_string()),
    ));
    assert_eq!(source_of(&e, &bid).await, expected);
    // The client (`booking_client`) is recorded in the same transaction:
    // the address the trusted proxy named (a documentation address, so no
    // location is looked up).
    let ip: Option<String> =
        sqlx::query_scalar("SELECT ip FROM ilia_booking_clients WHERE booking_id = ?")
            .bind(&bid)
            .fetch_one(&e.pool)
            .await
            .unwrap();
    assert_eq!(ip.as_deref(), Some("198.51.100.7"));
    // The payment page never shows it.
    let (_, _, page) = e.get_page(&format!("/booking/pay/{token}")).await;
    assert!(!page.contains("ilia.ae/contacts"));

    let inv = e.inv(&bid).await;
    e.pay(AMOUNT, &code(&inv.reference));
    let r = e.step(e.now).await;
    assert_eq!(r.confirmed, 1);
    assert_eq!(source_of(&e, &bid).await, expected);
    let session = e.session().await;
    let resp = e
        .app()
        .oneshot(get_authed("/dashboard/bookings", &session))
        .await
        .unwrap();
    let dash = unescape(&body_string(resp).await);
    assert!(
        dash.contains("Source: ilia.ae/contacts/ · widget · utm_source=tg"),
        "{dash}"
    );
}

/// The debug booking page books through the public path; its booking is
/// recorded as `debug`, whatever the form carries.
#[tokio::test]
async fn the_debug_page_records_its_own_channel() {
    let e = env().await;
    sqlx::query(
        "INSERT INTO ton_settings (key, value, owner, updated_at) VALUES ('CALRS_DEBUG_BOOKING', '1', 'panel', '2026-11-12T00:00:00Z')",
    )
    .execute(&e.pool)
    .await
    .unwrap();
    let admin = e.session().await;
    let body = format!(
        "_csrf={CSRF}&et=test-meeting&slot={}&name=Test+User&email=test%40example.com&notes=debug\
         &cl_langs=ru-RU%2Cen&cl_tz=Asia%2FDubai&cl_screen=1512x982%402",
        urlencoding::encode(&format!("{}T10:00", far_future_monday()))
    );
    let resp = e
        .app()
        .oneshot(post_form(
            crate::web::debug_booking::PATH,
            &admin,
            CSRF,
            &body,
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::SEE_OTHER);
    let bid: String = sqlx::query_scalar("SELECT booking_id FROM debug_bookings")
        .fetch_one(&e.pool)
        .await
        .unwrap();
    assert_eq!(
        source_of(&e, &bid).await,
        Some(("debug".to_string(), None, None))
    );
    // The admin's own client fields reach the booking path as a guest's
    // would (`booking_client`).
    let client: (Option<String>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT languages, browser_timezone, screen FROM ilia_booking_clients WHERE booking_id = ?",
    )
    .bind(&bid)
    .fetch_one(&e.pool)
    .await
    .unwrap();
    assert_eq!(
        client,
        (
            Some("ru-RU,en".to_string()),
            Some("Asia/Dubai".to_string()),
            Some("1512x982@2".to_string())
        )
    );
}
