use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use super::*;

fn dubai() -> Client {
    let mut names = BTreeMap::new();
    names.insert(
        "ru".to_string(),
        "Объединенные Арабские Эмираты".to_string(),
    );
    Client {
        ip: Some("94.200.1.2".into()),
        geo: Geo {
            country_code: Some("AE".into()),
            country: Some("United Arab Emirates".into()),
            country_names: names,
            region: Some("Dubai".into()),
            city: Some("Dubai (Al Sufouh)".into()),
            asn: Some(15802),
            network: Some("Emirates Integrated Telecommunications Company PJSC".into()),
        },
        user_agent: Some(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36".into(),
        ),
        accept_language: Some("ru-RU,ru;q=0.9,en;q=0.8".into()),
        languages: vec!["ru-RU".into(), "en".into()],
        browser_timezone: Some("Asia/Dubai".into()),
        clock_skew_s: Some(-185),
        screen: Some("1512x982@2".into()),
        touch: Some(false),
        color_scheme: Some("dark".into()),
        booked_timezone: Some("Asia/Dubai".into()),
        ..Client::default()
    }
}

#[test]
fn headers_are_cleaned_and_capped_at_a_char_boundary() {
    assert_eq!(
        user_agent(b"Mozilla/5.0\x07 (X11)\r\n evil").as_deref(),
        Some("Mozilla/5.0 (X11) evil")
    );
    assert_eq!(user_agent(b"  "), None);
    assert_eq!(
        user_agent("a\u{202E}b\u{200B}c".as_bytes()).as_deref(),
        Some("abc")
    );
    let long = "я".repeat(400); // 800 bytes
    let kept = user_agent(long.as_bytes()).unwrap();
    assert!(kept.len() <= USER_AGENT_MAX && kept.len() >= USER_AGENT_MAX - 1);
    assert!(kept.chars().all(|c| c == 'я'));
    // Invalid UTF-8 is replaced, not refused.
    assert_eq!(user_agent(b"ab\xffcd").as_deref(), Some("ab\u{FFFD}cd"));
    let al = accept_language("x".repeat(300).as_bytes()).unwrap();
    assert_eq!(al.len(), ACCEPT_LANGUAGE_MAX);
    // Far too long: only the first part is looked at.
    assert!(user_agent("a".repeat(100_000).as_bytes()).is_some());
}

#[test]
fn language_tags() {
    for ok in [
        "en",
        "ru-RU",
        "zh-Hant-TW",
        "sr-Latn-RS",
        "de-CH-1996",
        "abcdefgh",
    ] {
        assert!(is_language_tag(ok), "{ok}");
    }
    for bad in [
        "",
        "e",
        "abcdefghi",
        "en_US",
        "en-",
        "-en",
        "en--US",
        "en-US-x-a-b-c",
        "1en",
        "ru-RU<script>",
        "ру",
        "en-abcdefghi",
    ] {
        assert!(!is_language_tag(bad), "{bad}");
    }
    assert_eq!(
        languages(" ru-RU, en ,bad tag,EN,de"),
        vec!["ru-RU", "en", "de"]
    );
    let many: Vec<String> = (0..20)
        .map(|i| format!("l{}", (b'a' + i) as char))
        .collect();
    assert_eq!(languages(&many.join(",")).len(), LANGUAGES_MAX);
    assert!(languages(&"en,".repeat(1000)).is_empty());
    assert_eq!(
        accept_language_tags("ru-RU,ru;q=0.9, en;q=0.8,*;q=0.1"),
        vec!["ru-RU", "ru", "en"]
    );
}

#[test]
fn time_zone_clock_screen_and_flags() {
    assert_eq!(timezone("Asia/Dubai").as_deref(), Some("Asia/Dubai"));
    assert_eq!(
        timezone(" Europe/Moscow ").as_deref(),
        Some("Europe/Moscow")
    );
    assert_eq!(timezone("Mars/Olympus"), None);
    assert_eq!(timezone(""), None);
    assert_eq!(timezone(&"A".repeat(100)), None);

    let now = 1_796_000_000_000;
    assert_eq!(clock_skew(&(now - 185_400).to_string(), now), Some(-185));
    assert_eq!(clock_skew(&(now + 2_600).to_string(), now), Some(3));
    assert_eq!(clock_skew(&now.to_string(), now), Some(0));
    assert_eq!(clock_skew("0", now), None, "1970 is over ten years off");
    assert_eq!(clock_skew("-5", now), None);
    assert_eq!(clock_skew("12.5", now), None);
    assert_eq!(clock_skew("", now), None);
    assert_eq!(clock_skew("99999999999999999999", now), None);
    let ten_years_ms = SKEW_MAX * 1000;
    assert_eq!(
        clock_skew(&(now + ten_years_ms).to_string(), now),
        Some(SKEW_MAX)
    );
    assert_eq!(
        clock_skew(&(now + ten_years_ms + 1000).to_string(), now),
        None
    );

    assert_eq!(screen("1512x982@2").as_deref(), Some("1512x982@2"));
    assert_eq!(screen("390x844@3.00").as_deref(), Some("390x844@3"));
    assert_eq!(screen("1280x800@1.25").as_deref(), Some("1280x800@1.25"));
    assert_eq!(screen("1280x800@1.333").as_deref(), Some("1280x800@1.33"));
    for bad in [
        "",
        "1512x982",
        "0x982@2",
        "1512x982@0",
        "1512x982@17",
        "123456x1@1",
        "1512x982@-1",
        "1512x982@1e2",
        "1512x982@.5",
        "1512×982@2",
        "a x b@1",
        "1512x982@2@2",
    ] {
        assert_eq!(screen(bad), None, "{bad}");
    }
    assert_eq!(flag("1"), Some(true));
    assert_eq!(flag("0"), Some(false));
    assert_eq!(flag("yes"), None);
    assert_eq!(color_scheme("dark").as_deref(), Some("dark"));
    assert_eq!(color_scheme("blue"), None);
    assert_eq!(ip_text("::ffff:94.200.1.2").as_deref(), Some("94.200.1.2"));
    assert_eq!(
        ip_text("2A00:1450:4001:0::1").as_deref(),
        Some("2a00:1450:4001::1")
    );
    assert_eq!(ip_text("unknown"), None);
}

#[test]
fn the_dashboard_line() {
    let c = dubai();
    assert_eq!(
        c.summary("en").unwrap(),
        "Dubai, United Arab Emirates · Emirates Integrated Telecommunications Company PJSC (AS15802) · 94.200.1.2 · Chrome 142 · macOS · desktop · ru-RU, en · screen 1512×982@2 · clock 3 min behind"
    );
    let ru = c.summary("ru").unwrap();
    assert!(
        ru.starts_with("Dubai, Объединенные Арабские Эмираты · "),
        "{ru}"
    );
    assert!(ru.ends_with("часы отстают на 3 мин"), "{ru}");
    // The clock only from two minutes off; the device's zone only when it
    // is not the one booked in.
    let close = Client {
        clock_skew_s: Some(119),
        browser_timezone: Some("Europe/Moscow".into()),
        ..c.clone()
    };
    let line = close.summary("en").unwrap();
    assert!(!line.contains("clock"), "{line}");
    assert!(line.ends_with("device time zone Europe/Moscow"), "{line}");
    let ahead = Client {
        clock_skew_s: Some(600),
        ..c.clone()
    };
    assert!(ahead.summary("en").unwrap().ends_with("clock 10 min ahead"));
    // Without the browser's list, the header's tags.
    let header_only = Client {
        languages: vec![],
        ..c.clone()
    };
    assert!(header_only
        .summary("en")
        .unwrap()
        .contains(" · ru-RU, ru, en · "));
    // An iPad in desktop mode says Macintosh, but has a touch screen.
    let ipad = Client {
        touch: Some(true),
        user_agent: Some("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Safari/605.1.15".into()),
        ..c.clone()
    };
    assert!(ipad
        .summary("en")
        .unwrap()
        .contains("Safari 26 · iPadOS · tablet"));
    assert_eq!(Client::default().summary("en"), None);
    // A purged IP: the rest stays.
    let purged = Client {
        ip: None,
        ip_purged_at: Some("2027-03-01 00:00:00".into()),
        ..c
    };
    assert!(!purged.summary("en").unwrap().contains("94.200"));
}

#[test]
fn the_email_rows_credit_db_ip() {
    let rows = dubai().rows("en");
    let get = |k: &str| {
        rows.iter()
            .find(|(key, _)| *key == k)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(get("booking-client-ip").as_deref(), Some("94.200.1.2"));
    assert_eq!(
        get("booking-client-location").as_deref(),
        Some("Dubai (Al Sufouh), United Arab Emirates (AE) · IP geolocation by DB-IP")
    );
    assert_eq!(
        get("booking-client-network").as_deref(),
        Some("Emirates Integrated Telecommunications Company PJSC (AS15802)")
    );
    assert_eq!(
        get("booking-client-device").as_deref(),
        Some("Chrome 142 · macOS · desktop · screen 1512×982@2 · dark theme")
    );
    assert!(get("booking-client-user-agent")
        .unwrap()
        .starts_with("Mozilla/5.0"));
    assert_eq!(
        get("booking-client-languages").as_deref(),
        Some("ru-RU, en")
    );
    assert_eq!(
        get("booking-client-timezone").as_deref(),
        Some("Asia/Dubai")
    );
    assert_eq!(
        get("booking-client-clock").as_deref(),
        Some("clock 3 min behind")
    );
    // A network without a place still credits DB-IP.
    let net_only = Client {
        geo: Geo {
            asn: Some(13238),
            network: Some("YANDEX LLC".into()),
            ..Geo::default()
        },
        ..Client::default()
    };
    assert_eq!(
        net_only.rows("en"),
        vec![(
            "booking-client-network",
            "YANDEX LLC (AS13238) · IP geolocation by DB-IP".to_string()
        )]
    );
    assert!(Client::default().rows("en").is_empty());
}

#[test]
fn ip_days() {
    assert_eq!(parse_ip_days(None), Ok(90));
    assert_eq!(parse_ip_days(Some(" ")), Ok(90));
    assert_eq!(parse_ip_days(Some("1")), Ok(1));
    assert_eq!(parse_ip_days(Some("3650")), Ok(3650));
    for bad in ["0", "3651", "-1", "ninety", "9.5"] {
        assert!(parse_ip_days(Some(bad)).is_err(), "{bad}");
    }
}

async fn pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::from_str("sqlite::memory:")
                .unwrap()
                .foreign_keys(true),
        )
        .await
        .unwrap();
    crate::db::migrate(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO users (id, email, name) VALUES ('u', 'u@example.com', 'U');
         INSERT INTO accounts (id, name, email, timezone, user_id) VALUES ('a', 'U', 'u@example.com', 'UTC', 'u');
         INSERT INTO event_types (id, account_id, slug, title, duration_min) VALUES ('e', 'a', 'm', 'M', 30);",
    )
    .execute(&pool)
    .await
    .unwrap();
    pool
}

async fn booking(pool: &SqlitePool, id: &str, tz: &str) {
    let day: i64 = sqlx::query_scalar("SELECT COUNT(*) + 1 FROM bookings")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO bookings (id, event_type_id, uid, guest_name, guest_email, guest_timezone, start_at, end_at, status, cancel_token, reschedule_token)
         VALUES (?, 'e', ?, 'G', 'g@example.com', ?,
                 ?, ?, 'confirmed', ?, ?)",
    )
    .bind(id)
    .bind(format!("uid-{id}"))
    .bind(tz)
    .bind(format!("2099-01-{day:02}T10:00:00"))
    .bind(format!("2099-01-{day:02}T10:30:00"))
    .bind(format!("c-{id}"))
    .bind(format!("r-{id}"))
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn saved_loaded_and_sanitized_again() {
    let pool = pool().await;
    booking(&pool, "b1", "Asia/Dubai").await;
    let mut conn = pool.acquire().await.unwrap();
    let mut c = dubai();
    c.booked_timezone = None;
    save(&mut conn, "b1", &c).await;
    drop(conn);
    let loaded = load(&pool, "b1").await.unwrap();
    assert_eq!(
        loaded,
        dubai(),
        "the booked time zone comes from the booking"
    );
    assert_eq!(load(&pool, "missing").await, None);
    let many = load_many(&pool, &["b1".into(), "missing".into()]).await;
    assert_eq!(many.len(), 1);

    // A hand edit gets no further than the form would.
    sqlx::query(
        "UPDATE ilia_booking_clients SET city = 'Evil' || char(8238) || 'City',
                languages = 'en,<b>,ru', screen = 'huge', browser_timezone = 'Nowhere/x',
                ip = 'not-an-ip'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let edited = load(&pool, "b1").await.unwrap();
    assert_eq!(edited.geo.city.as_deref(), Some("EvilCity"));
    assert_eq!(edited.languages, vec!["en", "ru"]);
    assert_eq!(edited.screen, None);
    assert_eq!(edited.browser_timezone, None);
    assert_eq!(edited.ip, None);

    // The CHECK constraints refuse what the sanitizers never write.
    for bad in [
        "UPDATE ilia_booking_clients SET touch = 2",
        "UPDATE ilia_booking_clients SET color_scheme = 'blue'",
        "UPDATE ilia_booking_clients SET clock_skew_s = 315576001",
        "UPDATE ilia_booking_clients SET user_agent = hex(randomblob(300))",
        "UPDATE ilia_booking_clients SET country_names = '{'",
        "UPDATE ilia_booking_clients SET asn = 0",
    ] {
        assert!(sqlx::query(bad).execute(&pool).await.is_err(), "{bad}");
    }

    // It goes with the booking.
    sqlx::query("DELETE FROM bookings WHERE id = 'b1'")
        .execute(&pool)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ilia_booking_clients")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn the_purge_forgets_old_ips_and_keeps_the_rest() {
    let pool = pool().await;
    booking(&pool, "old", "UTC").await;
    booking(&pool, "new", "UTC").await;
    let mut conn = pool.acquire().await.unwrap();
    save(&mut conn, "old", &dubai()).await;
    save(&mut conn, "new", &dubai()).await;
    drop(conn);
    let now = chrono::Utc::now();
    let stamp = |d: chrono::DateTime<chrono::Utc>| d.format("%Y-%m-%d %H:%M:%S").to_string();
    sqlx::query("UPDATE ilia_booking_clients SET created_at = ? WHERE booking_id = 'old'")
        .bind(stamp(now - chrono::Duration::days(91)))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE ilia_booking_clients SET created_at = ? WHERE booking_id = 'new'")
        .bind(stamp(now - chrono::Duration::days(89)))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(purge(&pool, 90, now).await, 1);
    let old = load(&pool, "old").await.unwrap();
    assert_eq!(old.ip, None);
    assert_eq!(old.ip_purged_at, Some(stamp(now)));
    assert_eq!(old.geo, dubai().geo, "the location and network stay");
    assert_eq!(old.user_agent, dubai().user_agent);
    assert_eq!(
        load(&pool, "new").await.unwrap().ip.as_deref(),
        Some("94.200.1.2")
    );
    // Nothing left to do: a second run changes nothing, the stamp stays.
    assert_eq!(purge(&pool, 90, now + chrono::Duration::hours(1)).await, 0);
    assert_eq!(
        load(&pool, "old").await.unwrap().ip_purged_at,
        Some(stamp(now))
    );
    // A shorter retention takes the newer one too.
    assert_eq!(purge(&pool, 30, now).await, 1);
}

#[tokio::test]
async fn the_purge_loop_runs_at_once_and_stops() {
    let pool = pool().await;
    booking(&pool, "old", "UTC").await;
    let mut conn = pool.acquire().await.unwrap();
    save(&mut conn, "old", &dubai()).await;
    drop(conn);
    sqlx::query("UPDATE ilia_booking_clients SET created_at = '2000-01-01 00:00:00'")
        .execute(&pool)
        .await
        .unwrap();
    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
    let task = tokio::spawn(purge_loop(pool.clone(), stop_rx));
    for _ in 0..200 {
        if load(&pool, "old").await.unwrap().ip.is_none() {
            break;
        }
        tokio::task::yield_now().await;
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    assert_eq!(load(&pool, "old").await.unwrap().ip, None);
    stop_tx.send(true).unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap();
}
