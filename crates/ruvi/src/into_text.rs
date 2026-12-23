//! How generated code turns what a store holds into a label's text.

use std::borrow::Cow;
use std::fmt::Write;

/// Text for a label, from what a store holds or a getter returns: `&String`,
/// `&str`, `String` or `Cow<str>`. Used by generated code.
#[doc(hidden)]
pub trait IntoText<'a> {
    fn into_text(self) -> Cow<'a, str>;
}

impl<'a> IntoText<'a> for &'a String {
    fn into_text(self) -> Cow<'a, str> {
        Cow::Borrowed(self.as_str())
    }
}

impl<'a> IntoText<'a> for &'a &str {
    fn into_text(self) -> Cow<'a, str> {
        Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for &'a Cow<'_, str> {
    fn into_text(self) -> Cow<'a, str> {
        Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for &'a str {
    fn into_text(self) -> Cow<'a, str> {
        Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for String {
    fn into_text(self) -> Cow<'a, str> {
        Cow::Owned(self)
    }
}

impl<'a> IntoText<'a> for Cow<'a, str> {
    fn into_text(self) -> Cow<'a, str> {
        self
    }
}

#[doc(hidden)]
pub fn __text<'a>(t: impl IntoText<'a>) -> Cow<'a, str> {
    t.into_text()
}

/// Shows `new` in a label, in the buffer the label already has.
#[doc(hidden)]
pub fn __set(label: &mut Cow<'static, str>, new: &str) {
    match label {
        Cow::Owned(s) => {
            s.clear();
            s.push_str(new);
        }
        Cow::Borrowed(old) if *old == new => {}
        Cow::Borrowed(_) => *label = Cow::Owned(new.to_owned()),
    }
}

/// Writes formatted text in a label, in the buffer the label already has.
#[doc(hidden)]
pub fn __write(label: &mut Cow<'static, str>, text: std::fmt::Arguments<'_>) {
    let mut s = match std::mem::take(label) {
        Cow::Owned(s) => s,
        Cow::Borrowed(_) => String::new(),
    };
    s.clear();
    let _ = s.write_fmt(text);
    *label = Cow::Owned(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_keep_their_buffer() {
        let mut label = Cow::Borrowed("");
        __set(&mut label, "a long first text");
        let buffer = label.as_ptr();
        __set(&mut label, "shorter");
        assert_eq!((&*label, label.as_ptr()), ("shorter", buffer));
        __write(&mut label, format_args!("{} of {}", 1, 20));
        assert_eq!((&*label, label.as_ptr()), ("1 of 20", buffer));
    }
}
