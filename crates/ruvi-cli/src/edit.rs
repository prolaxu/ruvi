//! Changes the classes of an element in a `.rui` file, and nothing else in
//! it.

use std::ops::Range;

/// A start tag's static `class`: where its text is, or where to add one.
enum Class {
    There(Range<usize>),
    Missing(usize),
}

/// The byte where line `line`, column `col` (both from 1) starts.
fn offset(source: &str, line: usize, col: usize) -> Option<usize> {
    let line = line.checked_sub(1)?;
    let start: usize = source.split_inclusive('\n').take(line).map(str::len).sum();
    let text = source[start..].split('\n').next()?;
    let (i, _) = text.char_indices().nth(col.checked_sub(1)?)?;
    Some(start + i)
}

/// An attribute of a start tag: its name, and where its value is.
struct Attribute<'s> {
    name: &'s str,
    /// `None` for one without a value, like `dense`.
    value: Option<Range<usize>>,
}

/// The attributes of the tag that starts at `line:col`, and the byte after
/// its name.
fn scan(source: &str, line: usize, col: usize) -> Result<(usize, Vec<Attribute<'_>>), String> {
    let gone = || format!("there is no element at {line}:{col} any more; save and look again");
    let start = offset(source, line, col).ok_or_else(gone)?;
    let rest = source[start..].strip_prefix('<').ok_or_else(gone)?;
    if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(gone());
    }
    let end_of_name = rest.find(|c: char| c.is_whitespace() || c == '>' || c == '/');
    let mut i = start + 1 + end_of_name.ok_or_else(gone)?;
    let after_name = i;
    let mut all = Vec::new();
    let b = source.as_bytes();
    while i < b.len() && b[i] != b'>' {
        if b[i].is_ascii_whitespace() || b[i] == b'/' {
            i += 1;
            continue;
        }
        // An attribute: its name, then maybe a quoted value.
        let name = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && !b"=>/".contains(&b[i]) {
            i += 1;
        }
        if i == name {
            i += 1; // a stray `=`
            continue;
        }
        let name = &source[name..i];
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) != Some(&b'=') {
            all.push(Attribute { name, value: None });
            continue;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let quote = *b.get(i).ok_or_else(gone)?;
        if quote != b'"' && quote != b'\'' {
            return Err(gone());
        }
        let value = i + 1;
        let len = source[value..].find(quote as char).ok_or_else(gone)?;
        all.push(Attribute {
            name,
            value: Some(value..value + len),
        });
        i = value + len + 1;
    }
    Ok((after_name, all))
}

/// Finds the `class` of the tag that starts at `line:col`.
fn find(source: &str, line: usize, col: usize) -> Result<Class, String> {
    let (after_name, all) = scan(source, line, col)?;
    let class = all.into_iter().find(|a| a.name == "class");
    Ok(match class.and_then(|a| a.value) {
        Some(at) => Class::There(at),
        None => Class::Missing(after_name),
    })
}

/// The attributes written on the element at `line:col`, with their values:
/// what it is given, and the events it hears.
pub fn attributes(source: &str, line: usize, col: usize) -> Vec<(String, String)> {
    let all = scan(source, line, col).map_or(Vec::new(), |(_, all)| all);
    let value = |a: &Attribute| match &a.value {
        Some(at) => source[at.clone()]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        None => String::new(),
    };
    all.iter().map(|a| (a.name.to_string(), value(a))).collect()
}

/// The classes written on the element at `line:col`.
pub fn classes(source: &str, line: usize, col: usize) -> Result<String, String> {
    Ok(match find(source, line, col)? {
        Class::There(at) => source[at].split_whitespace().collect::<Vec<_>>().join(" "),
        Class::Missing(_) => String::new(),
    })
}

/// `source` with other classes on the element at `line:col`.
pub fn with_classes(source: &str, line: usize, col: usize, new: &str) -> Result<String, String> {
    let new = new.trim();
    if let Some(c) = new.chars().find(|c| "\"'<>&\n".contains(*c)) {
        return Err(format!("a class can't have {c:?} in it"));
    }
    let mut out = source.to_string();
    match find(source, line, col)? {
        Class::There(at) => out.replace_range(at, new),
        Class::Missing(at) if !new.is_empty() => out.insert_str(at, &format!(" class=\"{new}\"")),
        Class::Missing(_) => {}
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<template>\n  <col>\n    <!-- é --> <box :class=\"{ 'a': x > 1 }\"\n         class='p-4\n gap-2' @click=\"a.b\"><text>Hi</text></box>\n  </col>\n</template>\n";

    #[test]
    fn finds_and_changes_a_class() {
        assert_eq!(classes(PAGE, 3, 16), Ok("p-4 gap-2".into()));
        let new = with_classes(PAGE, 3, 16, " p-6 ").expect("changed");
        assert_eq!(new, PAGE.replace("p-4\n gap-2", "p-6"));
    }

    #[test]
    fn lists_what_is_written() {
        let tag = "<btn dense\n  :label=\"a > 1 ? 'x' : 'y'\" @click='a.b' />";
        let all = attributes(tag, 1, 1);
        let all: Vec<_> = all.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        assert_eq!(
            all,
            [
                ("dense", ""),
                (":label", "a > 1 ? 'x' : 'y'"),
                ("@click", "a.b")
            ]
        );
        assert!(attributes(tag, 2, 1).is_empty());
    }

    #[test]
    fn adds_a_class() {
        assert_eq!(classes(PAGE, 2, 3), Ok(String::new()));
        let new = with_classes(PAGE, 2, 3, "gap-4").expect("added");
        assert_eq!(new, PAGE.replace("<col>", "<col class=\"gap-4\">"));
        assert_eq!(with_classes(PAGE, 2, 3, ""), Ok(PAGE.into()));
        let bare = with_classes("<space/>", 1, 1, "w-4");
        assert_eq!(bare, Ok("<space class=\"w-4\"/>".into()));
    }

    #[test]
    fn leaves_the_rest_alone() {
        for (line, col) in [(0, 0), (1, 5), (3, 5), (9, 1), (2, 99), (7, 1)] {
            assert!(
                with_classes(PAGE, line, col, "p-1").is_err(),
                "{line}:{col}"
            );
        }
        for bad in ["a\"b", "a<b", "a&b", "a'b"] {
            assert!(with_classes(PAGE, 2, 3, bad).is_err(), "{bad}");
        }
    }
}
