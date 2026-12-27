//! Days and times: showing them, reading them, and reckoning with them.
//!
//! ```
//! use ruvi::date::{Date, Unit};
//!
//! let due = Date::parse("2026-01-31").unwrap();
//! let next = due.add(1, Unit::Month);
//! assert_eq!(next.format("dddd, D MMMM YYYY"), "Saturday, 28 February 2026");
//! assert_eq!(next.diff(due, Unit::Day), 28);
//! assert!(due < next);
//! ```
//!
//! [`Date`] says what [`Date::format`] takes. A template shows the text that a
//! `<date>` holds, or any that [`Date::parse`] reads, with
//! `{{ format_date(page.due, 'D MMM YYYY') }}`.
//!
//! The names of months and days are the kit's words, so they are in
//! [the app's language](crate::words): `months`, `months_short`, `days`,
//! `days_short`, `weekdays`, `ordinals`, `am` and `pm`.

use crate::words::{part, word};
use std::fmt::{self, Display, Write};

/// A day and a time on it, as a calendar and a clock on the wall show them:
/// without a time zone, from year 1 to 9999. What would be outside of that is
/// the first or the last there is.
///
/// Dates compare, so `from <= day && day <= to` tells whether one is between
/// two others, and `min`, `max` and `clamp` work.
///
/// For [`Date::format`] and [`Date::parse_as`] a mask has these, and other
/// characters stay as they are. Words go in brackets: `D MMM [at] HH:mm`.
///
/// | | |
/// | --- | --- |
/// | `YYYY` `YY` | `2026`, `26` |
/// | `M` `MM` `Mo` `MMM` `MMMM` | `3`, `03`, `3rd`, `Mar`, `March` |
/// | `D` `DD` `Do` | `9`, `09`, `9th` |
/// | `d` `do` `E` | the day of the week: `1`, `1st` from Sunday, which is `0`; `1` from Monday to Sunday, `7` |
/// | `dd` `ddd` `dddd` | `Mo`, `Mon`, `Monday` |
/// | `H` `HH` `h` `hh` | `14`, `14`, `2`, `02` |
/// | `m` `mm` `s` `ss` | minutes and seconds |
/// | `S` `SS` `SSS` | parts of a second: `5`, `52`, `520` |
/// | `A` `a` `aa` | `PM`, `pm`, `p.m.` |
/// | `Q` `Qo` | the quarter: `1`, `1st` |
/// | `DDD` `DDDo` `DDDD` | the day of the year: `68`, `68th`, `068` |
/// | `w` `wo` `ww` `GG` `GGGG` | the ISO week, `11`, `11th`, `11`, and the year it counts for |
/// | `Z` `ZZ` | the time zone here at that time: `+01:00`, `+0100` |
/// | `X` `x` | seconds and milliseconds since 1970 in UTC |
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// Since 1970-01-01.
    days: i32,
    /// Milliseconds since midnight.
    ms: u32,
}

/// What a [`Date`] is moved and compared by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Year,
    Month,
    /// From Monday.
    Week,
    Day,
    Hour,
    Minute,
    Second,
}

const DAY: i64 = 86_400_000;
/// The first and the last day there is.
const FIRST: i32 = days_to(1, 1);
const LAST: i32 = days_to(10_000, 1) - 1;

impl Unit {
    /// In milliseconds, if all of them are as long.
    fn ms(self) -> Option<i64> {
        Some(match self {
            Unit::Year | Unit::Month => return None,
            Unit::Week => 7 * DAY,
            Unit::Day => DAY,
            Unit::Hour => 3_600_000,
            Unit::Minute => 60_000,
            Unit::Second => 1000,
        })
    }
}

impl Date {
    /// Midnight at the start of a day; `None` if there is no such day.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let days = day_number(year, i32::try_from(month).ok()?, i32::try_from(day).ok()?)?;
        Some(Self { days, ms: 0 })
    }

    /// Another time on the same day; `None` if there is no such time.
    pub fn at(self, hour: u32, minute: u32, second: u32) -> Option<Self> {
        let fits = hour < 24 && minute < 60 && second < 60;
        fits.then(|| Self {
            ms: ((hour * 60 + minute) * 60 + second) * 1000,
            ..self
        })
    }

    /// The day and the time now, where the computer is.
    pub fn now() -> Self {
        Self::from_unix_ms(crate::clock::unix_ms())
    }

    /// Today, at midnight.
    pub fn today() -> Self {
        Self::now().start_of(Unit::Day)
    }

    /// The time where the computer is, so many seconds after 1970 began in UTC.
    pub fn from_unix(seconds: i64) -> Self {
        Self::from_unix_ms(seconds.saturating_mul(1000))
    }

    /// [`Date::from_unix`] in milliseconds, as JavaScript counts.
    pub fn from_unix_ms(ms: i64) -> Self {
        // Years that have no time zone data stay the same with a few hours
        // more or less.
        let ms = ms.clamp(i64::from(FIRST) * DAY, i64::from(LAST) * DAY);
        Self::of(ms + i64::from(crate::clock::offset_at(ms.div_euclid(1000))) * 1000)
    }

    /// Seconds from 1970 in UTC to this time, where the computer is.
    ///
    /// When clocks are put back, an hour comes twice: this is the first one.
    /// When they are put forward one is left out, and a time in it counts as
    /// if they hadn't been yet: 2:30 is what is 3:30 then.
    pub fn unix(self) -> i64 {
        self.unix_ms().div_euclid(1000)
    }

    /// [`Date::unix`] in milliseconds.
    pub fn unix_ms(self) -> i64 {
        self.total() - i64::from(self.offset()) * 1000
    }

    /// The time zone here at that time, in seconds east of UTC.
    fn offset(self) -> i32 {
        crate::clock::offset_of(self.total().div_euclid(1000))
    }

    /// Milliseconds since 1970 began here.
    fn total(self) -> i64 {
        i64::from(self.days) * DAY + i64::from(self.ms)
    }

    fn of(total: i64) -> Self {
        let last = (i64::from(LAST) + 1) * DAY - 1;
        let total = total.clamp(i64::from(FIRST) * DAY, last);
        Self {
            // Both fit after that.
            days: total.div_euclid(DAY) as i32,
            ms: total.rem_euclid(DAY) as u32,
        }
    }

    pub fn year(self) -> i32 {
        date_of(self.days).0
    }

    /// From 1 to 12.
    pub fn month(self) -> u32 {
        date_of(self.days).1 as u32
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u32 {
        date_of(self.days).2 as u32
    }

    pub fn hour(self) -> u32 {
        self.ms / 3_600_000
    }

    pub fn minute(self) -> u32 {
        self.ms / 60_000 % 60
    }

    pub fn second(self) -> u32 {
        self.ms / 1000 % 60
    }

    pub fn millisecond(self) -> u32 {
        self.ms % 1000
    }

    /// The day of the week: 1 is Monday and 7 Sunday.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 was a Thursday.
        (self.days + 3).rem_euclid(7) as u32 + 1
    }

    /// From 1 to 366.
    pub fn day_of_year(self) -> u32 {
        (self.days - days_to(self.year(), 1)) as u32 + 1
    }

    /// From 1 to 4.
    pub fn quarter(self) -> u32 {
        self.month().div_ceil(3)
    }

    /// The week as ISO 8601 counts, and the year it counts for: a year's first
    /// week is the one with its first Thursday, so 2027-01-01 is in week 53 of
    /// 2026.
    pub fn iso_week(self) -> (i32, u32) {
        let thursday = self.days + 4 - self.weekday() as i32;
        let year = date_of(thursday).0;
        (year, (thursday - days_to(year, 1)) as u32 / 7 + 1)
    }

    /// How many days its month has.
    pub fn days_in_month(self) -> u32 {
        let (y, m, _) = date_of(self.days);
        month_length(y, m) as u32
    }

    /// Whether its year has a 29th of February.
    pub fn is_leap_year(self) -> bool {
        month_length(self.year(), 2) == 29
    }

    /// The time `n` units later, or earlier if `n` is negative. A month after
    /// the 31st is the 30th if that is the last one. A day later the clock on
    /// the wall shows the same, also when it is put forward or back in
    /// between: for time that passes, add to [`Date::unix`].
    #[must_use]
    pub fn add(self, n: i32, unit: Unit) -> Self {
        let n = i64::from(n);
        let months = match unit {
            Unit::Year => n * 12,
            Unit::Month => n,
            _ => return Self::of(self.total() + n * unit.ms().unwrap_or_default()),
        };
        let (y, m, d) = date_of(self.days);
        let to = i64::from(y) * 12 + i64::from(m) - 1 + months;
        // From year 1 to 9999.
        let to = to.clamp(12, 9999 * 12 + 11) as i32;
        let (y, m) = (to.div_euclid(12), to.rem_euclid(12) + 1);
        Self {
            days: days_to(y, m) + d.min(month_length(y, m)) - 1,
            ..self
        }
    }

    /// When its year, month, week, day or so began.
    #[must_use]
    pub fn start_of(self, unit: Unit) -> Self {
        let (y, m, _) = date_of(self.days);
        let day = |days| Self { days, ms: 0 };
        match unit {
            Unit::Year => day(days_to(y, 1)),
            Unit::Month => day(days_to(y, m)),
            Unit::Week => day((self.days + 1 - self.weekday() as i32).max(FIRST)),
            _ => {
                let unit = unit.ms().unwrap_or(DAY);
                Self::of(self.total().div_euclid(unit) * unit)
            }
        }
    }

    /// The last millisecond of its year, month, week, day or so.
    #[must_use]
    pub fn end_of(self, unit: Unit) -> Self {
        let start = self.start_of(unit);
        let next = start.add(1, unit);
        // After the last one there is there is no next.
        if next.start_of(unit) == start {
            return Self::of(i64::MAX);
        }
        Self::of(next.total() - 1)
    }

    /// Whether both are in the same year, month, week, day or so.
    pub fn same(self, other: Self, unit: Unit) -> bool {
        self.start_of(unit) == other.start_of(unit)
    }

    /// How many units the calendar or the clock went on since `from`: from
    /// 23:00 to 1:00 it is one day, and from December to January one year.
    /// Negative if `from` is later.
    pub fn diff(self, from: Self, unit: Unit) -> i64 {
        let months = |d: Self| i64::from(d.year()) * 12 + i64::from(d.month());
        match unit.ms() {
            Some(ms) => (self.start_of(unit).total() - from.start_of(unit).total()) / ms,
            None if unit == Unit::Year => i64::from(self.year() - from.year()),
            None => months(self) - months(from),
        }
    }

    /// How many whole units are over since `from`, as for an age: from 23:00
    /// to 1:00 it is no day yet. Negative if `from` is later.
    pub fn since(self, from: Self, unit: Unit) -> i64 {
        if let Some(ms) = unit.ms() {
            return (self.total() - from.total()) / ms;
        }
        if self < from {
            return -from.since(self, unit);
        }
        let n = self.diff(from, unit);
        // Fits, as there are fewer than 120,000 months.
        n - i64::from(from.add(n as i32, unit) > self)
    }

    /// As text: `format("D MMM YYYY, HH:mm")` is `9 Mar 2026, 14:30`.
    pub fn format(self, mask: &str) -> String {
        let mut out = String::with_capacity(mask.len() + 8);
        for t in Tokens(mask) {
            match t {
                Token::Text(text) => out.push_str(text),
                // A `String` takes anything.
                Token::Part(p) => self.write(&mut out, p).unwrap_or_default(),
            }
        }
        out
    }

    fn write(self, out: &mut String, token: &str) -> fmt::Result {
        let (y, m, d) = date_of(self.days);
        let (hour, week) = (self.hour(), self.iso_week());
        let twelve = (hour + 11) % 12 + 1;
        let half = || word(if hour < 12 { "am" } else { "pm" });
        let weekday = self.weekday();
        match token {
            "YYYY" => write!(out, "{y:04}"),
            "YY" => write!(out, "{:02}", y % 100),
            "M" => write!(out, "{m}"),
            "MM" => write!(out, "{m:02}"),
            "Mo" => out.write_str(&ordinal(m as u32)),
            "MMM" => out.write_str(&part("months_short", m as usize - 1)),
            "MMMM" => out.write_str(&part("months", m as usize - 1)),
            "D" => write!(out, "{d}"),
            "DD" => write!(out, "{d:02}"),
            "Do" => out.write_str(&ordinal(d as u32)),
            "DDD" => write!(out, "{}", self.day_of_year()),
            "DDDD" => write!(out, "{:03}", self.day_of_year()),
            "DDDo" => out.write_str(&ordinal(self.day_of_year())),
            "d" => write!(out, "{}", weekday % 7),
            "do" => out.write_str(&ordinal(weekday % 7)),
            "E" => write!(out, "{weekday}"),
            "dd" => out.write_str(&part("weekdays", weekday as usize - 1)),
            "ddd" => out.write_str(&part("days_short", weekday as usize - 1)),
            "dddd" => out.write_str(&part("days", weekday as usize - 1)),
            "Q" => write!(out, "{}", self.quarter()),
            "Qo" => out.write_str(&ordinal(self.quarter())),
            "w" => write!(out, "{}", week.1),
            "wo" => out.write_str(&ordinal(week.1)),
            "ww" => write!(out, "{:02}", week.1),
            "GG" => write!(out, "{:02}", week.0 % 100),
            "GGGG" => write!(out, "{:04}", week.0),
            "H" => write!(out, "{hour}"),
            "HH" => write!(out, "{hour:02}"),
            "h" => write!(out, "{twelve}"),
            "hh" => write!(out, "{twelve:02}"),
            "m" => write!(out, "{}", self.minute()),
            "mm" => write!(out, "{:02}", self.minute()),
            "s" => write!(out, "{}", self.second()),
            "ss" => write!(out, "{:02}", self.second()),
            "S" => write!(out, "{}", self.millisecond() / 100),
            "SS" => write!(out, "{:02}", self.millisecond() / 10),
            "SSS" => write!(out, "{:03}", self.millisecond()),
            "A" => out.write_str(&half()),
            "a" => out.write_str(&half().to_lowercase()),
            "aa" => out.write_str(&dotted(&half())),
            "X" => write!(out, "{}", self.unix()),
            "x" => write!(out, "{}", self.unix_ms()),
            _ => {
                let minutes = self.offset() / 60;
                let sign = if minutes < 0 { '-' } else { '+' };
                let (h, m) = (minutes.abs() / 60, minutes.abs() % 60);
                let colon = if token == "Z" { ":" } else { "" };
                write!(out, "{sign}{h:02}{colon}{m:02}")
            }
        }
    }

    /// Reads what a `<date>` holds, `2026-03-09`, also with a time,
    /// `2026-03-09 14:30`, and what other programs write, with parts of
    /// seconds and a time zone: `2026-03-09T14:30:05.120Z`. That one becomes
    /// the time here.
    pub fn parse(text: &str) -> Option<Self> {
        let mut r = Reader(text.trim());
        let (y, _) = r.digits(4, 4)?;
        r.text("-")?;
        let (m, _) = r.digits(2, 2)?;
        r.text("-")?;
        let (d, _) = r.digits(2, 2)?;
        let day = Self::new(y as i32, m, d)?;
        if r.0.is_empty() {
            return Some(day);
        }
        r.text("T")
            .or_else(|| r.text("t"))
            .or_else(|| r.text(" "))?;
        let (hour, _) = r.digits(2, 2)?;
        r.text(":")?;
        let (minute, _) = r.digits(2, 2)?;
        let second = match r.text(":") {
            Some(()) => r.digits(2, 2)?.0,
            None => 0,
        };
        let mut at = day.at(hour, minute, second)?;
        if r.text(".").is_some() {
            let len = r.0.bytes().take_while(u8::is_ascii_digit).count();
            let (parts, rest) = r.0.split_at(len);
            // Only thousandths are kept.
            at.ms += format!("{parts:0<3}").get(..3)?.parse::<u32>().ok()?;
            r.0 = rest;
            if len == 0 {
                return None;
            }
        }
        if !r.0.is_empty() {
            at = at.in_zone(r.zone()?);
        }
        r.0.is_empty().then_some(at)
    }

    /// The time here when it is this time so many seconds east of UTC.
    fn in_zone(self, offset: i32) -> Self {
        Self::from_unix_ms(self.total() - i64::from(offset) * 1000)
    }

    /// Reads text written with `mask`, one like [`Date::format`] takes:
    /// `parse_as("9.3.2026", "D.M.YYYY")`. `None` if it isn't written like
    /// that, or there is no such day.
    ///
    /// Of the parts that the mask doesn't have, the larger ones are today's and
    /// the smaller ones the first: `14:30` is today, and `March 2026` the 1st.
    /// Names are read in any case, `YY` is a year from 1969 to 2068, and the
    /// day of the week and the quarter only have to be there. `DDD`, `w`, `GG`
    /// and the like can't be read.
    pub fn parse_as(text: &str, mask: &str) -> Option<Self> {
        let mut r = Reader(text.trim());
        // Year, month, day, hour, minute, second.
        let mut found: [Option<u32>; 6] = [None; 6];
        let (mut ms, mut zone, mut exact) = (0, None, None);
        let (mut twelve, mut late) = (false, None);
        for t in Tokens(mask.trim()) {
            let p = match t {
                Token::Text(text) => {
                    r.text(text)?;
                    continue;
                }
                Token::Part(p) => p,
            };
            match p {
                "YYYY" => found[0] = Some(r.digits(1, 4)?.0),
                "YY" => {
                    let (n, _) = r.digits(2, 2)?;
                    found[0] = Some(if n < 69 { 2000 + n } else { 1900 + n });
                }
                "M" => found[1] = Some(r.digits(1, 2)?.0),
                "MM" => found[1] = Some(r.digits(2, 2)?.0),
                "Mo" => found[1] = Some(r.ordinal()?),
                "MMM" => found[1] = Some(r.name("months_short")? + 1),
                "MMMM" => found[1] = Some(r.name("months")? + 1),
                "D" => found[2] = Some(r.digits(1, 2)?.0),
                "DD" => found[2] = Some(r.digits(2, 2)?.0),
                "Do" => found[2] = Some(r.ordinal()?),
                "H" => found[3] = Some(r.digits(1, 2)?.0),
                "HH" => found[3] = Some(r.digits(2, 2)?.0),
                "h" | "hh" => {
                    let (n, _) = r.digits(p.len(), 2)?;
                    found[3] = Some(n);
                    twelve = true;
                    if !(1..=12).contains(&n) {
                        return None;
                    }
                }
                "m" => found[4] = Some(r.digits(1, 2)?.0),
                "mm" => found[4] = Some(r.digits(2, 2)?.0),
                "s" => found[5] = Some(r.digits(1, 2)?.0),
                "ss" => found[5] = Some(r.digits(2, 2)?.0),
                "S" => ms = r.digits(1, 1)?.0 * 100,
                "SS" => ms = r.digits(2, 2)?.0 * 10,
                "SSS" => ms = r.digits(3, 3)?.0,
                "A" | "a" | "aa" => {
                    let of = |w| match p {
                        "aa" => dotted(&word(w)),
                        _ => word(w).into_owned(),
                    };
                    late = Some(match r.any_case(&of("pm")) {
                        true => true,
                        false if r.any_case(&of("am")) => false,
                        false => return None,
                    });
                }
                "dd" => drop(r.name("weekdays")?),
                "ddd" => drop(r.name("days_short")?),
                "dddd" => drop(r.name("days")?),
                "d" | "E" | "Q" => drop(r.digits(1, 1)?),
                "do" | "Qo" => drop(r.ordinal()?),
                "Z" | "ZZ" => zone = Some(r.zone()?),
                "X" => exact = Some(r.whole()?.checked_mul(1000)?),
                "x" => exact = Some(r.whole()?),
                _ => return None,
            }
        }
        if !r.0.is_empty() {
            return None;
        }
        if let Some(ms) = exact {
            return Some(Self::from_unix_ms(ms));
        }
        if twelve || late.is_some() {
            let hour = found[3].filter(|h| twelve || *h < 24)?;
            found[3] = Some(match late {
                Some(late) if twelve => hour % 12 + if late { 12 } else { 0 },
                _ => hour,
            });
        }
        let today = date_of(Self::now().days);
        let today = [today.0 as u32, today.1 as u32, today.2 as u32, 0, 0, 0];
        let largest = found.iter().position(Option::is_some)?;
        let first = [1, 1, 1, 0, 0, 0];
        let part = |i: usize| {
            let other = if i < largest { today[i] } else { first[i] };
            found[i].unwrap_or(other)
        };
        let day = Self::new(part(0) as i32, part(1), part(2))?;
        let mut at = day.at(part(3), part(4), part(5))?;
        at.ms += ms;
        Some(zone.map_or(at, |z| at.in_zone(z)))
    }
}

/// `2026-03-09 14:30:05`, with thousandths if there are any.
impl Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format("YYYY-MM-DD HH:mm:ss"))?;
        match self.millisecond() {
            0 => Ok(()),
            ms => write!(f, ".{ms:03}"),
        }
    }
}

impl crate::saved::Save for Date {
    fn save(&self) -> crate::dev::Value {
        self.to_string().into()
    }
}

impl crate::saved::Load for Date {
    fn load(v: &crate::dev::Value) -> Option<Self> {
        Date::parse(v.as_str()?)
    }
}

/// The date in `text`, written with `mask`: `format_date(page.due, 'D MMM')`
/// in a template. What [`Date::parse`] can't read stays as it is.
pub fn format(text: &str, mask: &str) -> String {
    match Date::parse(text) {
        Some(d) => d.format(mask),
        None => text.to_string(),
    }
}

/// `p.m.`
fn dotted(half: &str) -> String {
    let lower = half.to_lowercase();
    lower.chars().flat_map(|c| [c, '.']).collect()
}

/// `3rd`, by the four endings of the word `ordinals`.
fn ordinal(n: u32) -> String {
    let which = match (n % 100, n % 10) {
        (11..=13, _) => 3,
        (_, last @ 1..=3) => last as usize - 1,
        _ => 3,
    };
    format!("{n}{}", part("ordinals", which))
}

enum Token<'m> {
    Text(&'m str),
    Part(&'m str),
}

/// A mask, piece by piece.
struct Tokens<'m>(&'m str);

/// The longer ones first.
const TOKENS: [&str; 44] = [
    "YYYY", "MMMM", "DDDD", "DDDo", "dddd", "GGGG", "MMM", "DDD", "ddd", "SSS", "YY", "MM", "Mo",
    "DD", "Do", "dd", "do", "GG", "Qo", "ww", "wo", "HH", "hh", "mm", "ss", "SS", "aa", "ZZ", "M",
    "D", "d", "E", "Q", "w", "H", "h", "m", "s", "S", "A", "a", "Z", "X", "x",
];

impl<'m> Iterator for Tokens<'m> {
    type Item = Token<'m>;

    fn next(&mut self) -> Option<Token<'m>> {
        let rest = self.0;
        if let Some((text, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            self.0 = after;
            return Some(Token::Text(text));
        }
        if let Some(t) = TOKENS.iter().find(|t| rest.starts_with(**t)) {
            let (part, after) = rest.split_at(t.len());
            self.0 = after;
            return Some(Token::Part(part));
        }
        let len = rest.chars().next()?.len_utf8();
        let (one, after) = rest.split_at(len);
        self.0 = after;
        Some(Token::Text(one))
    }
}

/// The text that is still to be read.
struct Reader<'t>(&'t str);

impl Reader<'_> {
    fn text(&mut self, text: &str) -> Option<()> {
        self.0 = self.0.strip_prefix(text)?;
        Some(())
    }

    /// A number with so many digits, and how many it had.
    fn digits(&mut self, least: usize, most: usize) -> Option<(u32, usize)> {
        let all = self.0.bytes().take(most).take_while(u8::is_ascii_digit);
        let len = all.count();
        let (n, rest) = self.0.split_at(len);
        let n = n.parse().ok().filter(|_| len >= least)?;
        self.0 = rest;
        Some((n, len))
    }

    fn ordinal(&mut self) -> Option<u32> {
        let (n, len) = self.digits(1, 3)?;
        let end = ordinal(n);
        // Without the number, which may be written `03`.
        let end = &end[n.to_string().len()..];
        self.any_case(end).then_some(n).filter(|_| len > 0)
    }

    /// Goes past `text`, in capital or small letters. False if it isn't next.
    fn any_case(&mut self, text: &str) -> bool {
        let count = text.chars().count();
        let end = self
            .0
            .char_indices()
            .nth(count)
            .map_or(self.0.len(), |c| c.0);
        let (have, rest) = self.0.split_at(end);
        let same = have.to_lowercase() == text.to_lowercase();
        if same {
            self.0 = rest;
        }
        same
    }

    /// Which part of the word `list` is next; the longest, if more than one is.
    fn name(&mut self, list: &'static str) -> Option<u32> {
        let all = word(list);
        let mut all: Vec<_> = all.split('|').enumerate().collect();
        all.sort_by_key(|n| std::cmp::Reverse(n.1.len()));
        let mut all = all.into_iter().filter(|n| !n.1.is_empty());
        all.find(|n| self.any_case(n.1)).map(|n| n.0 as u32)
    }

    /// `Z`, `+01:00`, `+0100` or `+01`, in seconds east of UTC.
    fn zone(&mut self) -> Option<i32> {
        if self.any_case("z") {
            return Some(0);
        }
        let sign = match self.text("+") {
            Some(()) => 1,
            None => self.text("-").map(|()| -1)?,
        };
        let (hours, _) = self.digits(2, 2)?;
        let colon = self.text(":").is_some();
        let minutes = self.digits(2, 2).map(|m| m.0);
        let fits = hours < 24 && minutes.unwrap_or(0) < 60 && (minutes.is_some() || !colon);
        let seconds = (hours * 60 + minutes.unwrap_or(0)) as i32 * 60;
        fits.then_some(sign * seconds)
    }

    /// A whole number, also a negative one.
    fn whole(&mut self) -> Option<i64> {
        let sign = usize::from(self.0.starts_with('-'));
        let digits = self.0[sign..].bytes().take_while(u8::is_ascii_digit);
        let (n, rest) = self.0.split_at(sign + digits.count());
        self.0 = rest;
        n.parse().ok()
    }
}

// The calendar itself, which the kit's `<date>` reckons with too.

/// The day of `2026-03-09`, counted from 1970-01-01, if there is one.
#[doc(hidden)]
pub fn day_of(text: &str) -> Option<i32> {
    let mut parts = text.split('-').map(|p| p.trim().parse::<i32>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    day_number(y, m, d).filter(|_| parts.next().is_none())
}

pub(crate) fn day_number(year: i32, month: i32, day: i32) -> Option<i32> {
    let fits = (1..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=month_length(year, month)).contains(&day);
    fits.then(|| days_to(year, month) + day - 1)
}

fn month_length(year: i32, month: i32) -> i32 {
    days_to(year + month / 12, month % 12 + 1) - days_to(year, month)
}

#[doc(hidden)]
pub fn text_of(day: i32) -> String {
    let (y, m, d) = date_of(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days from 1970-01-01 to the first of a month. Years count from March, so
/// a leap day is a year's last.
#[doc(hidden)]
pub const fn days_to(year: i32, month: i32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let from_march = (month + 9) % 12;
    let (era, of_era) = (y.div_euclid(400), y.rem_euclid(400));
    let of_year = (153 * from_march + 2) / 5;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// The year, month and day that is `days` after 1970-01-01.
#[doc(hidden)]
pub fn date_of(days: i32) -> (i32, i32, i32) {
    let z = days + 719_468;
    let (era, of_era) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let y = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * y + y / 4 - y / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = (from_march + 2) % 12 + 1;
    (y + era * 400 + i32::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Date {
        Date::parse(text).unwrap_or_else(|| panic!("{text} is no date"))
    }

    #[test]
    fn every_day_is_the_one_after_the_last() {
        let mut want = (1, 1, 1);
        for day in FIRST..=LAST {
            assert_eq!(date_of(day), want);
            assert_eq!(day_number(want.0, want.1, want.2), Some(day));
            let (y, m, d) = want;
            let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            let length = [
                31,
                28 + i32::from(leap),
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ];
            want = match (d == length[m as usize - 1], m) {
                (false, _) => (y, m, d + 1),
                (true, 12) => (y + 1, 1, 1),
                (true, _) => (y, m + 1, 1),
            };
        }
        assert_eq!(want, (10_000, 1, 1));
    }

    #[test]
    fn it_is_written_as_the_mask_says() {
        let t = d("2026-03-09T04:05:06.078");
        for (mask, want) in [
            ("YYYY-MM-DD HH:mm:ss.SSS", "2026-03-09 04:05:06.078"),
            ("YY M D H m s S SS", "26 3 9 4 5 6 0 07"),
            ("dddd, D MMMM", "Monday, 9 March"),
            ("dd ddd MMM", "Mo Mon Mar"),
            ("Mo Do DDDo Qo wo do", "3rd 9th 68th 1st 11th 1st"),
            ("DDD DDDD Q d E w ww GG GGGG", "68 068 1 1 1 11 11 26 2026"),
            ("h:mm A, hh a, aa", "4:05 AM, 04 am, a.m."),
            ("[D] [at] D [", "D at 9 ["),
            ("é日D", "é日9"),
            ("", ""),
        ] {
            assert_eq!(t.format(mask), want, "{mask}");
        }
        for (time, want) in [("00:00", "12 AM"), ("12:00", "12 PM"), ("23:59", "11 PM")] {
            assert_eq!(d(&format!("2026-01-01 {time}")).format("h A"), want);
        }
        let ends: Vec<_> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 101, 111]
            .map(ordinal)
            .into();
        assert_eq!(
            ends.join(" "),
            "1st 2nd 3rd 4th 11th 12th 13th 21st 22nd 101st 111th"
        );
        assert_eq!(d("0001-01-01").format("YYYY"), "0001");
        assert_eq!(d("2026-03-08").format("d E"), "0 7", "a Sunday");
    }

    #[test]
    fn names_are_in_the_language_of_the_app() {
        crate::words::set([
            ("months", "Januar|Februar|März"),
            ("days", "Montag|Dienstag"),
            ("ordinals", ".|.|.|."),
        ])
        .unwrap();
        let t = d("2026-03-09");
        assert_eq!(t.format("dddd, Do MMMM"), "Montag, 9. März");
        assert_eq!(Date::parse_as("9. märz 2026", "Do MMMM YYYY"), Some(t));
        crate::words::reset();
    }

    #[test]
    fn it_reads_what_others_write() {
        assert_eq!(d("2026-03-09"), Date::new(2026, 3, 9).unwrap());
        assert_eq!(d(" 2026-03-09 14:30 ").to_string(), "2026-03-09 14:30:00");
        assert_eq!(
            d("2026-03-09T14:30:05.5").to_string(),
            "2026-03-09 14:30:05.500"
        );
        assert_eq!(d("2026-03-09T14:30:05.123456").millisecond(), 123);
        assert_eq!(d("1970-01-02T00:00:00Z").unix(), 86_400);
        assert_eq!(d("1970-01-01T00:00:00.250-01:30").unix_ms(), 5_400_250);
        assert_eq!(d("1970-01-01T05:45+0545").unix(), 0);
        for bad in [
            "",
            "2026",
            "2026-3-9",
            "2026-02-29",
            "2026-13-01",
            "2026-00-10",
            "0000-01-01",
            "2026-03-09T",
            "2026-03-09 24:00",
            "2026-03-09 14",
            "2026-03-09 14:60",
            "2026-03-09 14:30:05.",
            "2026-03-09 14:30 x",
            "2026-03-09Z",
            "2026-03-09 14:30+1",
            "2026-03-09 14:30+01:",
            "2026-03-0９",
            "+026-03-09",
        ] {
            assert_eq!(Date::parse(bad), None, "{bad:?}");
        }
        assert_eq!(format("2026-03-09", "D.M."), "9.3.");
        assert_eq!(format("soon", "D.M."), "soon");
    }

    #[test]
    fn it_reads_with_a_mask() {
        for (text, mask, want) in [
            ("9.3.2026", "D.M.YYYY", "2026-03-09 00:00:00"),
            ("Mon, 09 MAR 26", "ddd, DD MMM YY", "2026-03-09 00:00:00"),
            (
                "31/12/99 11:59 pm",
                "DD/MM/YY h:mm A",
                "1999-12-31 23:59:00",
            ),
            (
                "2026-03-09 12:00 a.m.",
                "YYYY-MM-DD hh:mm aa",
                "2026-03-09 00:00:00",
            ),
            ("March 2026", "MMMM YYYY", "2026-03-01 00:00:00"),
            ("May 1st 2026", "MMM Do YYYY", "2026-05-01 00:00:00"),
            ("2026 at 3", "YYYY [at] M", "2026-03-01 00:00:00"),
            (
                "20260309T143005120",
                "YYYYMMDD[T]HHmmssSSS",
                "2026-03-09 14:30:05.120",
            ),
        ] {
            let read = Date::parse_as(text, mask).map(|d| d.to_string());
            assert_eq!(read.as_deref(), Some(want), "{text}");
        }
        let time = Date::parse_as("14:30", "HH:mm").unwrap();
        assert_eq!(time.diff(Date::today(), Unit::Day), 0);
        assert_eq!((time.hour(), time.minute()), (14, 30));
        assert_eq!(Date::parse_as("86400", "X").map(Date::unix), Some(86_400));
        assert_eq!(Date::parse_as("-1500", "x").map(Date::unix_ms), Some(-1500));
        let zone = "1970-01-01 02:00 +02:00";
        let zone = Date::parse_as(zone, "YYYY-MM-DD HH:mm Z").unwrap();
        assert_eq!(zone.unix(), 0);
        for (text, mask) in [
            ("29.2.2026", "D.M.YYYY"),
            ("9.3.", "D.M.YYYY"),
            ("9.3.2026 x", "D.M.YYYY"),
            ("9-3-2026", "D.M.YYYY"),
            ("13:00 PM", "h:mm A"),
            ("0:00 AM", "h:mm A"),
            ("Mrz", "MMM"),
            ("1nd", "Do"),
            ("68", "DDD"),
            ("99999999999999999999", "X"),
            ("9223372036854775807", "X"),
            ("", ""),
        ] {
            assert_eq!(Date::parse_as(text, mask), None, "{text} {mask}");
        }
    }

    #[test]
    fn months_end_where_they_end() {
        let add = |from: &str, n, unit| d(from).add(n, unit).format("YYYY-MM-DD");
        assert_eq!(add("2026-01-31", 1, Unit::Month), "2026-02-28");
        assert_eq!(add("2024-01-31", 1, Unit::Month), "2024-02-29");
        assert_eq!(add("2024-02-29", 1, Unit::Year), "2025-02-28");
        assert_eq!(add("2024-02-29", 4, Unit::Year), "2028-02-29");
        assert_eq!(add("2026-03-31", -13, Unit::Month), "2025-02-28");
        assert_eq!(add("2026-12-31", 1, Unit::Day), "2027-01-01");
        assert_eq!(add("2026-01-01", -1, Unit::Week), "2025-12-25");
        let time = d("2026-02-28 23:59:59").add(1, Unit::Second);
        assert_eq!(time.to_string(), "2026-03-01 00:00:00");
        // Past the end of the calendar is its end.
        assert_eq!(add("9999-06-01", i32::MAX, Unit::Year), "9999-12-01");
        assert_eq!(add("2026-06-01", i32::MIN, Unit::Week), "0001-01-01");
        assert_eq!(add("2026-06-01", i32::MIN, Unit::Month), "0001-01-01");
        let days = [
            "2024-02-01",
            "2026-02-01",
            "1900-02-01",
            "2000-02-01",
            "2026-12-01",
        ];
        assert_eq!(days.map(|t| d(t).days_in_month()), [29, 28, 28, 29, 31]);
        assert!(d("2000-01-01").is_leap_year() && !d("1900-01-01").is_leap_year());
        assert_eq!(d("2024-12-31").day_of_year(), 366);
    }

    #[test]
    fn units_begin_and_end() {
        use Unit::*;
        let t = d("2026-08-19 14:35:46.789");
        for (unit, start, end) in [
            (Year, "2026-01-01 00:00:00", "2026-12-31 23:59:59.999"),
            (Month, "2026-08-01 00:00:00", "2026-08-31 23:59:59.999"),
            (Week, "2026-08-17 00:00:00", "2026-08-23 23:59:59.999"),
            (Day, "2026-08-19 00:00:00", "2026-08-19 23:59:59.999"),
            (Hour, "2026-08-19 14:00:00", "2026-08-19 14:59:59.999"),
            (Minute, "2026-08-19 14:35:00", "2026-08-19 14:35:59.999"),
            (Second, "2026-08-19 14:35:46", "2026-08-19 14:35:46.999"),
        ] {
            assert_eq!(t.start_of(unit).to_string(), start);
            assert_eq!(t.end_of(unit).to_string(), end);
            assert!(t.same(t.end_of(unit), unit) && t.same(t.start_of(unit), unit));
            assert!(!t.same(t.add(1, unit), unit));
            let last = Date::of(i64::MAX);
            assert_eq!(last.end_of(unit), last, "{unit:?}");
        }
        // Before 1970 too.
        let old = d("1969-12-31 23:30:15");
        assert_eq!(old.start_of(Hour).to_string(), "1969-12-31 23:00:00");
        assert_eq!((old.weekday(), old.hour(), old.second()), (3, 23, 15));
        assert_eq!(
            Date::of(i64::MIN).start_of(Week).to_string(),
            "0001-01-01 00:00:00"
        );
    }

    #[test]
    fn differences() {
        use Unit::*;
        let (late, early) = (d("2026-03-10 01:00"), d("2026-03-09 23:00"));
        assert_eq!((late.diff(early, Day), late.since(early, Day)), (1, 0));
        assert_eq!((early.diff(late, Day), early.since(late, Hour)), (-1, -2));
        let born = d("2000-02-29");
        let age = |on: &str| d(on).since(born, Year);
        assert_eq!((age("2026-02-28"), age("2026-03-01")), (26, 26));
        assert_eq!((age("2027-02-27"), age("2028-02-28")), (26, 27));
        assert_eq!(
            (age("2028-02-29"), born.since(d("2028-02-28"), Year)),
            (28, -27)
        );
        let (a, b) = (d("2026-02-28"), d("2026-01-31"));
        assert_eq!((a.since(b, Month), a.diff(b, Month)), (1, 1));
        assert_eq!(d("2026-02-27").since(b, Month), 0);
        assert_eq!(d("2027-01-01").diff(d("2026-12-31"), Year), 1);
        assert_eq!(d("2026-03-09").diff(d("2026-03-08"), Week), 1);
        assert_eq!(d("9999-12-31").diff(d("0001-01-01"), Day), 3_652_058);
    }

    #[test]
    fn weeks_of_the_year() {
        for (day, year, week) in [
            ("2026-01-01", 2026, 1),
            ("2027-01-01", 2026, 53),
            ("2027-01-04", 2027, 1),
            ("2024-12-30", 2025, 1),
            ("2021-01-03", 2020, 53),
            ("2018-12-31", 2019, 1),
        ] {
            assert_eq!(d(day).iso_week(), (year, week), "{day}");
        }
    }

    #[test]
    fn now_is_now() {
        let (days, seconds) = crate::clock::now();
        let now = Date::now();
        let since = now.total() / 1000 - i64::from(days) * 86_400 - i64::from(seconds);
        assert!((0..=5).contains(&since), "{since}");
        assert_eq!(Date::today().ms, 0);
        assert_eq!(Date::from_unix(i64::MAX).year(), 9999);
        assert_eq!(Date::from_unix(i64::MIN).year(), 1);
    }

    /// Run by the test below, where clocks are put forward and back.
    #[cfg(unix)]
    #[test]
    #[ignore = "needs a time zone of its own"]
    fn in_berlin() {
        let at = |t: &str| d(t).unix();
        assert_eq!(at("2026-01-01") - at("2026-01-01T00:00Z"), -3600);
        assert_eq!(at("2026-07-01") - at("2026-07-01T00:00Z"), -7200);
        assert_eq!(d("2026-01-01").format("Z ZZ"), "+01:00 +0100");
        assert_eq!(d("2026-07-01").format("Z"), "+02:00");
        // From 2:00 to 3:00 on 2026-03-29 there is no time.
        assert_eq!(at("2026-03-29 03:00") - at("2026-03-29 01:59"), 60);
        assert_eq!(at("2026-03-29 02:30"), at("2026-03-29 03:30"));
        let gone = Date::from_unix(at("2026-03-29 02:30"));
        assert_eq!(gone.to_string(), "2026-03-29 03:30:00");
        // From 2:00 to 3:00 on 2026-10-25 there is twice as much.
        assert_eq!(at("2026-10-25 03:00") - at("2026-10-25 02:00"), 7200);
        let second = Date::from_unix(at("2026-10-25 02:30") + 3600);
        assert_eq!(second.to_string(), "2026-10-25 02:30:00");
        // On the wall a day is a day, however long it takes.
        for day in ["2026-03-28 12:00", "2026-10-24 12:00"] {
            let next = d(day).add(1, Unit::Day);
            assert_eq!((next.hour(), next.since(d(day), Unit::Hour)), (12, 24));
        }
        let hours = |a: &str, b: &str| (at(b) - at(a)) / 3600;
        assert_eq!(hours("2026-03-29", "2026-03-30"), 23);
        assert_eq!(hours("2026-10-25", "2026-10-26"), 25);
        assert_eq!(d("2026-03-29").end_of(Unit::Day).hour(), 23);
    }

    #[cfg(unix)]
    #[test]
    fn clocks_are_put_forward_and_back() {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "date::tests::in_berlin", "--ignored"])
            .env("TZ", "CET-1CEST,M3.5.0,M10.5.0/3")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
    }
}
