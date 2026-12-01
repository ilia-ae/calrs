-- ilia fork: technical data about the guest's client, for the host (owner's
-- request 2026-12-01: "raw data: languages, time, location without an extra
-- request, IP address and the rest, without bothering the client"; CLAUDE.md
-- "Booking client (ilia fork)", src/booking_client/, src/web/booking_client.rs).
-- One row per booking made through a booking form, written in the booking's
-- own transaction next to its source (ilia_018). Seen by the server on the
-- booking POST: `ip` (the client address, X-Forwarded-For believed only from
-- a trusted proxy; set to NULL with `ip_purged_at` after CALRS_CLIENT_IP_DAYS,
-- 90 by default), the GeoIP answer for it at booking time (`country_code`,
-- `country` in English, `country_names` a JSON object of the other shipped
-- languages, `region`, `city`, `asn`, `network`; they stay after the purge),
-- the raw `user_agent` (at most 512 bytes) and `accept_language` (200).
-- Reported by the browser (hidden fields, dropped when invalid):
-- `languages` (navigator.languages, comma-joined, at most 10 tags),
-- `browser_timezone` (IANA), `clock_skew_s` (client minus server, seconds),
-- `screen` (`WxH@dpr`), `touch`, `color_scheme`. Attacker-controlled
-- throughout: shown to hosts only, as text. A reschedule keeps the row (the
-- booking keeps its id); it goes with the booking.
CREATE TABLE ilia_booking_clients (
    booking_id       TEXT PRIMARY KEY REFERENCES bookings(id) ON DELETE CASCADE,
    ip               TEXT CHECK (ip IS NULL OR length(ip) BETWEEN 2 AND 45),
    ip_purged_at     TEXT,
    country_code     TEXT CHECK (country_code IS NULL OR (length(country_code) = 2 AND country_code = upper(country_code))),
    country          TEXT CHECK (country IS NULL OR length(country) <= 100),
    country_names    TEXT CHECK (country_names IS NULL OR (json_valid(country_names) AND length(country_names) <= 4000)),
    region           TEXT CHECK (region IS NULL OR length(region) <= 100),
    city             TEXT CHECK (city IS NULL OR length(city) <= 100),
    asn              INTEGER CHECK (asn IS NULL OR asn BETWEEN 1 AND 4294967295),
    network          TEXT CHECK (network IS NULL OR length(network) <= 100),
    user_agent       TEXT CHECK (user_agent IS NULL OR length(CAST(user_agent AS BLOB)) <= 512),
    accept_language  TEXT CHECK (accept_language IS NULL OR length(CAST(accept_language AS BLOB)) <= 200),
    languages        TEXT CHECK (languages IS NULL OR length(languages) <= 450),
    browser_timezone TEXT CHECK (browser_timezone IS NULL OR length(browser_timezone) <= 64),
    clock_skew_s     INTEGER CHECK (clock_skew_s IS NULL OR abs(clock_skew_s) <= 315576000),
    screen           TEXT CHECK (screen IS NULL OR length(screen) <= 24),
    touch            INTEGER CHECK (touch IS NULL OR touch IN (0, 1)),
    color_scheme     TEXT CHECK (color_scheme IS NULL OR color_scheme IN ('light', 'dark')),
    created_at       TEXT NOT NULL DEFAULT (datetime('now'))
);
-- The hourly purge reads the rows that still hold an address, oldest first.
CREATE INDEX idx_ilia_booking_clients_ip_created
    ON ilia_booking_clients (created_at) WHERE ip IS NOT NULL;
