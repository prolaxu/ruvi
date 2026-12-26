//! What the ready-made `rules` of a field look at: `:rules="[required, email]"`.
//!
//! Each function says whether a value is right. All but [`required`] take what
//! is empty for right: a field that may be left empty only has to be right if
//! something is in it. They can be used in a rule of your own too:
//!
//! ```
//! /// In the page: `:rules="[required, crate::account]"`.
//! pub fn account(value: &str) -> Option<String> {
//!     let known = ruvi::rules::email(value) || ruvi::rules::pattern(value, "##-####");
//!     (!known).then(|| "An email address or a customer number".to_string())
//! }
//! ```

use std::borrow::Cow;

/// What a field can hold.
pub trait Value {
    /// Nothing is entered or picked. A checkbox that is off counts as empty.
    fn is_empty(&self) -> bool;
    fn text(&self) -> Cow<'_, str>;
    /// As a number, if it is one.
    fn number(&self) -> Option<f32>;
}

impl Value for str {
    fn is_empty(&self) -> bool {
        self.trim().is_empty()
    }
    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
    fn number(&self) -> Option<f32> {
        // Written with a decimal comma in many countries.
        let n = self.trim().replace(',', ".").parse::<f32>().ok();
        n.filter(|n| n.is_finite())
    }
}

impl Value for f32 {
    fn is_empty(&self) -> bool {
        false
    }
    fn text(&self) -> Cow<'_, str> {
        Cow::Owned(self.to_string())
    }
    fn number(&self) -> Option<f32> {
        Some(*self)
    }
}

impl Value for bool {
    fn is_empty(&self) -> bool {
        !self
    }
    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(if *self { "true" } else { "" })
    }
    fn number(&self) -> Option<f32> {
        None
    }
}

/// Something is in it: not only spaces, and a checkbox is on.
pub fn required<V: Value + ?Sized>(v: &V) -> bool {
    !v.is_empty()
}

/// At least `n` characters.
pub fn min_length<V: Value + ?Sized>(v: &V, n: f32) -> bool {
    v.is_empty() || v.text().chars().count() as f32 >= n
}

/// At most `n` characters.
pub fn max_length<V: Value + ?Sized>(v: &V, n: f32) -> bool {
    v.text().chars().count() as f32 <= n
}

/// A number.
pub fn number<V: Value + ?Sized>(v: &V) -> bool {
    v.is_empty() || v.number().is_some()
}

/// A whole number.
pub fn integer<V: Value + ?Sized>(v: &V) -> bool {
    v.is_empty() || v.number().is_some_and(|n| n.fract() == 0.0)
}

/// A number that isn't less than `n`.
pub fn min<V: Value + ?Sized>(v: &V, n: f32) -> bool {
    v.is_empty() || v.number().is_some_and(|x| x >= n)
}

/// A number that isn't more than `n`.
pub fn max<V: Value + ?Sized>(v: &V, n: f32) -> bool {
    v.is_empty() || v.number().is_some_and(|x| x <= n)
}

/// A number from `low` to `high`.
pub fn between<V: Value + ?Sized>(v: &V, low: f32, high: f32) -> bool {
    min(v, low) && max(v, high)
}

/// At least `n` options are picked; `v` is how many are. Here none is not
/// enough.
pub fn min_picked(v: &f32, n: f32) -> bool {
    *v >= n
}

/// At most `n` options are picked.
pub fn max_picked(v: &f32, n: f32) -> bool {
    *v <= n
}

/// The same text as `other`: a password that is typed twice. Here nothing isn't
/// the same as something.
pub fn same<V: Value + ?Sized>(v: &V, other: &str) -> bool {
    v.text() == other
}

/// An email address, as far as its form tells: `ada@example.com`. Whether
/// somebody reads it, only a message to it can show.
pub fn email<V: Value + ?Sized>(v: &V) -> bool {
    let text = v.text();
    let Some((name, host)) = text.trim().rsplit_once('@') else {
        return v.is_empty();
    };
    let odd = |c: char| c.is_whitespace() || c.is_control() || "()<>[]\\,;:\"@".contains(c);
    let dots = |s: &str| s.starts_with('.') || s.ends_with('.') || s.contains("..");
    !name.is_empty() && !name.contains(odd) && !dots(name) && is_host(host) && host.contains('.')
}

/// A web address: `https://example.com/page`, or without the `https://`.
pub fn url<V: Value + ?Sized>(v: &V) -> bool {
    if v.is_empty() {
        return true;
    }
    let text = v.text();
    let text = text.trim();
    let rest = match text.split_once("://") {
        Some((scheme, rest)) => {
            let known = ["http", "https"];
            if !known.iter().any(|k| scheme.eq_ignore_ascii_case(k)) {
                return false;
            }
            rest
        }
        None => text,
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let (host, port) = host.split_once(':').unwrap_or((host, "80"));
    let local = host.eq_ignore_ascii_case("localhost");
    !text.contains(char::is_whitespace)
        && is_host(host)
        && (local || host.contains('.'))
        && port.parse::<u16>().is_ok()
}

/// `example.com`: parts of letters, digits and `-`, and an end that is more
/// than one letter. An address like `10.0.0.1` too.
fn is_host(host: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with('-')
            && !p.ends_with('-')
            && p.chars().all(|c| c.is_alphanumeric() || c == '-')
    };
    let last = host.rsplit('.').next().unwrap_or_default();
    let digits = |s: &str| s.parse::<u8>().is_ok();
    let numbers = host.split('.').count() == 4 && host.split('.').all(digits);
    host.split('.').all(part)
        && (numbers || last.chars().count() > 1 && last.chars().any(char::is_alphabetic))
}

/// A day that there is: `2026-02-28`.
pub fn date<V: Value + ?Sized>(v: &V) -> bool {
    let text = v.text();
    let parts: Vec<&str> = text.trim().split('-').collect();
    let [y, m, d] = parts[..] else {
        return v.is_empty();
    };
    let (Some(y), Some(m), Some(d)) = (digits(y, 4), digits(m, 2), digits(d, 2)) else {
        return false;
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&d) && y > 0
}

/// A time of day: `14:30` or `14:30:15`.
pub fn time<V: Value + ?Sized>(v: &V) -> bool {
    let text = v.text();
    let parts: Vec<&str> = text.trim().split(':').collect();
    let fits = |s: &str, max: u32| digits(s, 2).is_some_and(|n| n <= max);
    match parts[..] {
        [h, m] => fits(h, 23) && fits(m, 59),
        [h, m, s] => fits(h, 23) && fits(m, 59) && fits(s, 59),
        _ => v.is_empty(),
    }
}

/// A color: `#f80`, `#ff8800` or, with how solid it is, `#ff8800cc`.
pub fn hex_color<V: Value + ?Sized>(v: &V) -> bool {
    let text = v.text();
    let Some(hex) = text.trim().strip_prefix('#') else {
        return v.is_empty();
    };
    [3, 4, 6, 8].contains(&hex.len()) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `s` as a number of exactly `n` digits.
fn digits(s: &str, n: usize) -> Option<u32> {
    let all = s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    all.then(|| s.parse().ok()).flatten()
}

/// Written like `pattern`, all of it: `##-AAA` is two digits, a `-` and three
/// letters.
///
/// | In a pattern | It is |
/// | --- | --- |
/// | `#` | a digit |
/// | `S` | a letter |
/// | `N` | a letter or a digit |
/// | `A`, `a` | a letter in upper or in lower case |
/// | `X`, `x` | the same, or a digit |
/// | `[a-z_]` | one of these: here a lower case letter or `_`; `[^0-9]` is any other |
/// | `+`, `*`, `?` after one of them | one or more of it, any number, one or none |
/// | `\` | what comes after it, as it is |
/// | anything else | itself |
pub fn pattern<V: Value + ?Sized>(v: &V, pattern: &str) -> bool {
    let text: Vec<char> = v.text().chars().collect();
    v.is_empty() || fits(&text, &marks(pattern))
}

/// One place of a pattern, and how often it is there.
#[derive(Debug)]
struct Mark {
    is: Is,
    least: usize,
    many: bool,
}

#[derive(Debug)]
enum Is {
    One(char),
    /// `#`, `S`, ...
    Kind(char),
    /// `[a-z]`: from and to, and whether it is all but these.
    Set(Vec<(char, char)>, bool),
}

impl Is {
    fn takes(&self, c: char) -> bool {
        match self {
            Is::One(x) => *x == c,
            Is::Kind(k) => kind(*k, c),
            Is::Set(ranges, but) => ranges.iter().any(|(a, b)| (*a..=*b).contains(&c)) != *but,
        }
    }
}

/// Whether `c` can stand where a mask or a pattern has the mark `k`.
pub(crate) fn kind(k: char, c: char) -> bool {
    match k {
        '#' => c.is_ascii_digit(),
        'S' => c.is_alphabetic(),
        'N' => c.is_alphanumeric(),
        'A' => c.is_uppercase(),
        'a' => c.is_lowercase(),
        'X' => c.is_uppercase() || c.is_ascii_digit(),
        'x' => c.is_lowercase() || c.is_ascii_digit(),
        _ => false,
    }
}

fn marks(pattern: &str) -> Vec<Mark> {
    let mut out = Vec::new();
    let mut rest = pattern.chars();
    while let Some(c) = rest.next() {
        let is = match c {
            '\\' => Is::One(rest.next().unwrap_or('\\')),
            '#' | 'S' | 'N' | 'A' | 'a' | 'X' | 'x' => Is::Kind(c),
            '[' => match rest.as_str().split_once(']') {
                Some((inside, after)) => {
                    rest = after.chars();
                    set(inside)
                }
                None => Is::One('['),
            },
            c => Is::One(c),
        };
        let mut next = rest.clone();
        let (least, many) = match next.next().filter(|_| !matches!(is, Is::One(_))) {
            Some('+') => (1, true),
            Some('*') => (0, true),
            Some('?') => (0, false),
            _ => {
                next = rest.clone();
                (1, false)
            }
        };
        rest = next;
        out.push(Mark { is, least, many });
    }
    out
}

/// What is between `[` and `]`.
fn set(inside: &str) -> Is {
    let (but, inside) = match inside.strip_prefix('^') {
        Some(rest) => (true, rest),
        None => (false, inside),
    };
    let c: Vec<char> = inside.chars().collect();
    let (mut ranges, mut i) = (Vec::new(), 0);
    while i < c.len() {
        if i + 2 < c.len() && c[i + 1] == '-' {
            ranges.push((c[i], c[i + 2]));
            i += 3;
        } else {
            ranges.push((c[i], c[i]));
            i += 1;
        }
    }
    Is::Set(ranges, but)
}

/// Whether `text` is what `marks` say. It keeps every place in the marks that
/// the text so far can have led to, so no pattern takes long.
fn fits(text: &[char], marks: &[Mark]) -> bool {
    let mut at = vec![false; marks.len() + 1];
    at[0] = true;
    // Past those that may be left out.
    let skip = |at: &mut Vec<bool>| {
        for (k, m) in marks.iter().enumerate() {
            if at[k] && m.least == 0 {
                at[k + 1] = true;
            }
        }
    };
    skip(&mut at);
    for &c in text {
        let mut next = vec![false; marks.len() + 1];
        for (k, m) in marks.iter().enumerate() {
            if at[k] && m.is.takes(c) {
                next[k + 1] = true;
                next[k] |= m.many;
            }
        }
        // `next[k]` after one of a `+`: it may end there as well, which
        // `next[k + 1]` says already.
        at = next;
        skip(&mut at);
    }
    at[marks.len()]
}

/// What a rule of the app's own returns: what is wrong, if anything is.
#[doc(hidden)]
pub trait Says {
    fn says(self) -> Option<String>;
}

impl Says for Option<String> {
    fn says(self) -> Option<String> {
        self.filter(|s| !s.is_empty())
    }
}

impl Says for Option<&str> {
    fn says(self) -> Option<String> {
        self.map(str::to_string).says()
    }
}

impl Says for Option<Cow<'_, str>> {
    fn says(self) -> Option<String> {
        self.map(Cow::into_owned).says()
    }
}

/// Text: empty when nothing is wrong.
impl Says for Cow<'_, str> {
    fn says(self) -> Option<String> {
        Some(self).says()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_may_be_empty_is_right_when_it_is() {
        for v in ["", "  "] {
            assert!(!required(v));
            assert!(min_length(v, 3.0) && email(v) && url(v) && number(v) && integer(v));
            assert!(min(v, 3.0) && max(v, 3.0) && date(v) && time(v) && hex_color(v));
            assert!(pattern(v, "##"));
        }
        assert!(!same("", "secret"));
        assert!(!required(&false) && required(&true) && required(&0.0));
    }

    #[test]
    fn lengths_count_characters() {
        assert!(min_length("äöü", 3.0) && !min_length("äö", 3.0));
        assert!(max_length("äöü", 3.0) && !max_length("äöüß", 3.0));
    }

    #[test]
    fn numbers_have_limits() {
        assert!(between("18", 18.0, 99.0) && !between("17.9", 18.0, 99.0));
        assert!(min(&18.0, 18.0) && !max(&99.5, 99.0));
        assert!(number("1,5") && number(" -2 ") && !number("1.2.3") && !number("nan"));
        assert!(!number("inf") && !min("abc", 0.0));
        assert!(integer("3") && integer("3.0") && !integer("3.5"));
    }

    #[test]
    fn email_addresses() {
        for ok in [
            "ada@example.com",
            "ada.l+x@mail.example.co.uk",
            "o'hara@example.org",
            " ada@example.com ",
            "ada@exämple.de",
        ] {
            assert!(email(ok), "{ok}");
        }
        for bad in [
            "ada",
            "ada@",
            "@example.com",
            "ada@example",
            "ada@example.c",
            "ada@.com",
            "ada@example..com",
            "a da@example.com",
            "ada@@example.com",
            ".ada@example.com",
            "ada@-example.com",
            "ada@example.com.",
        ] {
            assert!(!email(bad), "{bad}");
        }
    }

    #[test]
    fn web_addresses() {
        for ok in [
            "https://example.com",
            "http://localhost:3000/x",
            "example.com/a?b=c#d",
            "HTTPS://10.0.0.1:80",
        ] {
            assert!(url(ok), "{ok}");
        }
        for bad in [
            "example",
            "ftp://example.com",
            "https://",
            "https://exa mple.com",
            "example.com:99999",
        ] {
            assert!(!url(bad), "{bad}");
        }
    }

    #[test]
    fn days_and_times_that_there_are() {
        for ok in ["2024-02-29", "2000-02-29", "2026-12-31", "0001-01-01"] {
            assert!(date(ok), "{ok}");
        }
        for bad in [
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "2026-1-1",
            "0000-01-01",
            "2026-01",
            "+026-01-01",
            "x",
        ] {
            assert!(!date(bad), "{bad}");
        }
        assert!(time("00:00") && time("23:59:59"));
        assert!(!time("24:00") && !time("7:30") && !time("12:60") && !time("12"));
    }

    #[test]
    fn colors() {
        assert!(hex_color("#f80") && hex_color("#FF8800") && hex_color("#ff8800cc"));
        assert!(!hex_color("ff8800") && !hex_color("#ff88") == hex_color("#ff880"));
        assert!(!hex_color("#ggg") && !hex_color("red"));
    }

    #[test]
    fn patterns() {
        for (p, ok, bad) in [
            ("##-AAA", "12-ABC", "12-abc"),
            ("+1 ###", "+1 234", "1 234"),
            ("[a-z_][a-z0-9_]+", "a_1", "1_a"),
            ("[a-z]+@[a-z]+", "ab@cd", "ab@"),
            ("[^0-9]*", "ab c", "ab1"),
            ("S?#+", "123", "ab1"),
            ("\\#N", "#ä", "1a"),
            ("Xx", "1a", "aA"),
            ("[a-c-]+", "a-b", "d"),
            ("[ab", "[ab", "a"),
            ("", "", "x"),
        ] {
            assert!(pattern(ok, p), "{p} takes {ok}");
            assert!(!pattern(bad, p), "{p} doesn't take {bad}");
        }
        assert!(pattern("S123", "\\S###"));
        // What would keep a careless matcher busy for years.
        let long = "a".repeat(5000);
        assert!(!pattern(&*format!("{long}!"), "[a-z]*[a-z]*[a-z]*[a-z]*#"));
    }
}
