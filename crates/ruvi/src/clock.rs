//! The time, which `std` can't tell in a browser.

#[cfg(not(target_family = "wasm"))]
pub(crate) use std::time::Instant;
#[cfg(target_family = "wasm")]
pub(crate) use web_time::Instant;

thread_local! {
    /// The time in a test, which only goes on when the test says so.
    static PRETEND: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// For what a store measures between two actions.
pub(crate) fn tick() -> Instant {
    PRETEND.get().unwrap_or_else(Instant::now)
}

pub(crate) fn pretend(now: Instant) {
    PRETEND.set(Some(now));
}

/// Milliseconds since 1970 began in UTC.
pub(crate) fn unix_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// How many seconds it is later here than in UTC, so many seconds after 1970
/// began there.
pub(crate) fn offset_at(utc: i64) -> i32 {
    use chrono::{Local, Offset, TimeZone};
    let at = chrono::DateTime::from_timestamp(utc, 0).map(|t| t.naive_utc());
    at.map_or(0, |t| {
        Local.offset_from_utc_datetime(&t).fix().local_minus_utc()
    })
}

/// The same, so many seconds after 1970 began here. Of a time that comes twice
/// it is the first; of one that is left out, what it was before.
pub(crate) fn offset_of(local: i64) -> i32 {
    // What it was, and what it will be, if it changes around then.
    let [before, after] = [-86_400, 86_400].map(|day| offset_at(local + day));
    let is = |offset: i32| offset_at(local - i64::from(offset)) == offset;
    if !is(before) && is(after) {
        after
    } else {
        before
    }
}

/// The days since 1970-01-01 and the seconds since midnight, on the clock of
/// the computer: for the kit's `<date>` and `<time>`.
pub fn now() -> (i32, u32) {
    use chrono::Timelike;
    let now = chrono::Local::now().naive_local();
    let days = now.date() - chrono::NaiveDate::default(); // 1970-01-01
    (days.num_days() as i32, now.num_seconds_from_midnight())
}
