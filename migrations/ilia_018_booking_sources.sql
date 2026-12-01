-- ilia fork: where a booking came from (owner's request 2026-12-01: "where
-- the request for a conversation came from, when booking and scheduling
-- meetings"; CLAUDE.md "Booking source (ilia fork)", src/booking_source.rs,
-- src/web/booking_source.rs).
-- One row per booking made through a booking form, written in the booking's
-- own transaction. `channel`: `widget` (the embedded widget, `?embed=1`),
-- `link` (a link on another site: its `Referer`, or a `src` on a plain
-- link), `direct` (nothing said where from), `debug` (the admin's debug
-- booking page). `page_url` is `scheme://host[:port]/path`, never a query,
-- fragment or user info, at most 300 bytes. `origin_listed`: for the widget,
-- 1 when the page's origin is in CALRS_EMBED_ORIGINS, 0 when not, NULL when
-- no list is configured. Every value is what the guest's browser said:
-- informational, shown to hosts only. A reschedule keeps the row (the
-- booking keeps its id); it goes with the booking.
CREATE TABLE ilia_booking_sources (
    booking_id    TEXT PRIMARY KEY REFERENCES bookings(id) ON DELETE CASCADE,
    channel       TEXT NOT NULL CHECK (channel IN ('widget', 'link', 'direct', 'debug')),
    page_url      TEXT CHECK (page_url IS NULL OR length(page_url) <= 300),
    origin_listed INTEGER CHECK (origin_listed IS NULL OR origin_listed IN (0, 1)),
    utm_source    TEXT,
    utm_medium    TEXT,
    utm_campaign  TEXT,
    created_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
