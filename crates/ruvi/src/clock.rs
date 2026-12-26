//! The time, which `std` can't tell in a browser.

#[cfg(not(target_family = "wasm"))]
pub(crate) use std::time::Instant;
#[cfg(target_family = "wasm")]
pub(crate) use web_time::Instant;

/// The days since 1970-01-01 and the seconds since midnight, on the clock of
/// the computer: for the kit's `<date>` and `<time>`.
pub fn now() -> (i32, u32) {
    use chrono::Timelike;
    let now = chrono::Local::now().naive_local();
    let days = now.date() - chrono::NaiveDate::default(); // 1970-01-01
    (days.num_days() as i32, now.num_seconds_from_midnight())
}
