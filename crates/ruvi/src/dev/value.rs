//! JSON, as much as the dev tools need: what state is saved as and what goes
//! over the socket to `ruvi dev`.

use std::fmt::{self, Write};

/// A JSON value. Numbers keep their digits, so a big `i64` isn't rounded.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Num(String),
    Text(String),
    List(Vec<Value>),
    /// In the order they were written.
    Map(Vec<(String, Value)>),
}

/// Deeper than this is not read, so bad input can't overflow the stack.
const DEEPEST: usize = 64;

impl Value {
    /// A map: `Value::map([("a", 1.into())])`.
    pub fn map<const N: usize>(fields: [(&str, Value); N]) -> Self {
        Value::Map(fields.map(|(k, v)| (k.to_string(), v)).into())
    }

    /// A field of a map.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The items of a list; none if it isn't one.
    pub fn items(&self) -> &[Value] {
        match self {
            Value::List(l) => l,
            _ => &[],
        }
    }

    /// The fields of a map; none if it isn't one.
    pub fn fields(&self) -> &[(String, Value)] {
        match self {
            Value::Map(m) => m,
            _ => &[],
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Num(n) => n.parse().ok(),
            _ => None,
        }
    }

    /// A field's text, or "".
    pub fn text(&self, key: &str) -> &str {
        self.get(key).and_then(Value::as_str).unwrap_or("")
    }

    /// A field's number, or 0.
    pub fn num(&self, key: &str) -> f64 {
        self.get(key).and_then(Value::as_f64).unwrap_or(0.0)
    }

    /// Reads JSON. `None` if it isn't.
    pub fn parse(s: &str) -> Option<Value> {
        let mut r = Reader { s, i: 0 };
        let v = r.value(0)?;
        r.space();
        (r.i == s.len()).then_some(v)
    }

    /// The value at `path`, like `todos.items.2.done`, to change it.
    pub fn at_mut(&mut self, path: &str) -> Option<&mut Value> {
        path.split('.').try_fold(self, |v, key| match v {
            Value::Map(m) => m.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            Value::List(l) => l.get_mut(key.parse::<usize>().ok()?),
            _ => None,
        })
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}

impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Text(v.into())
    }
}

impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::Text(v)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        Value::List(v.into_iter().map(Into::into).collect())
    }
}

macro_rules! from_number {
    ($($t:ty)*) => {$(
        impl From<$t> for Value {
            fn from(v: $t) -> Self {
                Value::Num(v.to_string())
            }
        }
    )*};
}
from_number!(i32 i64 u32 u64 usize);

macro_rules! from_float {
    ($($t:ty)*) => {$(
        impl From<$t> for Value {
            /// JSON has no NaN or infinity: those are text.
            fn from(v: $t) -> Self {
                match v.is_finite() {
                    true => Value::Num(v.to_string()),
                    false => Value::Text(v.to_string()),
                }
            }
        }
    )*};
}
from_float!(f32 f64);

/// As JSON, on one line.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => f.write_str("null"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Num(n) => f.write_str(n),
            Value::Text(s) => quote(f, s),
            Value::List(l) => {
                f.write_char('[')?;
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        f.write_char(',')?;
                    }
                    v.fmt(f)?;
                }
                f.write_char(']')
            }
            Value::Map(m) => {
                f.write_char('{')?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        f.write_char(',')?;
                    }
                    quote(f, k)?;
                    f.write_char(':')?;
                    v.fmt(f)?;
                }
                f.write_char('}')
            }
        }
    }
}

fn quote(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result {
    f.write_char('"')?;
    for c in s.chars() {
        match c {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            c if c < ' ' => write!(f, "\\u{:04x}", c as u32)?,
            c => f.write_char(c)?,
        }
    }
    f.write_char('"')
}

struct Reader<'s> {
    s: &'s str,
    i: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        let rest = &self.s[self.i..];
        self.i += rest.len() - rest.trim_start().len();
    }

    /// Whether `c` is next; if so, goes past it.
    fn eat(&mut self, c: char) -> bool {
        self.space();
        let yes = self.s[self.i..].starts_with(c);
        self.i += usize::from(yes) * c.len_utf8();
        yes
    }

    fn word(&mut self, w: &str, v: Value) -> Option<Value> {
        let yes = self.s[self.i..].starts_with(w);
        self.i += w.len() * usize::from(yes);
        yes.then_some(v)
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > DEEPEST {
            return None;
        }
        self.space();
        match self.s[self.i..].chars().next()? {
            'n' => self.word("null", Value::Null),
            't' => self.word("true", Value::Bool(true)),
            'f' => self.word("false", Value::Bool(false)),
            '"' => self.string().map(Value::Text),
            '[' => {
                self.eat('[');
                let mut out = Vec::new();
                while !self.eat(']') {
                    if !out.is_empty() && !self.eat(',') {
                        return None;
                    }
                    out.push(self.value(depth + 1)?);
                }
                Some(Value::List(out))
            }
            '{' => {
                self.eat('{');
                let mut out = Vec::new();
                while !self.eat('}') {
                    if !out.is_empty() && !self.eat(',') {
                        return None;
                    }
                    self.space();
                    let key = self.string()?;
                    if !self.eat(':') {
                        return None;
                    }
                    out.push((key, self.value(depth + 1)?));
                }
                Some(Value::Map(out))
            }
            _ => {
                let rest = &self.s[self.i..];
                let end = rest
                    .find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c)))
                    .unwrap_or(rest.len());
                rest[..end].parse::<f64>().ok()?;
                self.i += end;
                Some(Value::Num(rest[..end].to_string()))
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if !self.eat('"') {
            return None;
        }
        let mut out = String::new();
        loop {
            let c = self.next()?;
            match c {
                '"' => return Some(out),
                '\\' => out.push(match self.next()? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => self.unicode()?,
                    c => c,
                }),
                c => out.push(c),
            }
        }
    }

    fn next(&mut self) -> Option<char> {
        let c = self.s[self.i..].chars().next()?;
        self.i += c.len_utf8();
        Some(c)
    }

    /// The four digits after `\u`, and the second half of a pair.
    fn unicode(&mut self) -> Option<char> {
        let first = self.hex()?;
        if !(0xD800..0xDC00).contains(&first) {
            return Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        if !self.s[self.i..].starts_with("\\u") {
            return Some(char::REPLACEMENT_CHARACTER);
        }
        self.i += 2;
        let second = self.hex()?.wrapping_sub(0xDC00) & 0x3FF;
        char::from_u32(0x10000 + ((first - 0xD800) << 10) + second)
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = self.s.get(self.i..self.i + 4)?;
        self.i += 4;
        u32::from_str_radix(digits, 16).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_writes() {
        let v = Value::map([
            ("text", "a \"b\"\\\n\u{1}é😀".into()),
            ("big", i64::MAX.into()),
            ("float", 0.1f32.into()),
            ("list", vec![true, false].into()),
            ("none", Value::Null),
            ("empty", Value::Map(Vec::new())),
        ]);
        assert_eq!(Value::parse(&v.to_string()), Some(v));
    }

    #[test]
    fn reads_other_json() {
        let v = Value::parse(" { \"a\" : [ 1 , -2.5e3 ] , \"b\":\"\\ud83d\\ude00\\u00e9\" } ");
        let v = v.expect("JSON");
        assert_eq!(v.get("a").expect("a").items()[1].as_f64(), Some(-2500.0));
        assert_eq!(v.text("b"), "😀é");
        for bad in [
            "", "{", "[1", "\"a", "{\"a\"}", "1 2", "nul", "[1 2]", "\"\\u12",
        ] {
            assert_eq!(Value::parse(bad), None, "{bad:?}");
        }
        assert_eq!(Value::parse(&"[".repeat(100_000)), None);
    }

    #[test]
    fn finds_a_place() {
        let mut v = Value::parse(r#"{"todos":{"items":[{"done":false}]}}"#).expect("JSON");
        *v.at_mut("todos.items.0.done").expect("there") = true.into();
        assert_eq!(v.to_string(), r#"{"todos":{"items":[{"done":true}]}}"#);
        assert!(v.at_mut("todos.items.1").is_none());
    }
}
