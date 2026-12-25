//! What the app says, as rows for the tools window.

use ruvi::dev::Value;
use std::collections::HashSet;

/// An element of the app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    /// Its number in the app, from 1.
    pub n: usize,
    pub up: usize,
    pub tag: String,
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub rect: [f32; 4],
    pub text: String,
    pub looks: String,
    /// How many of it show, for one in a `v-for`.
    pub times: usize,
    /// How it is laid out in this window, if it says anything about that.
    pub layout: Option<Value>,
}

impl Element {
    /// Part of a built-in component.
    pub fn built_in(&self) -> bool {
        self.file.starts_with("ruvi:")
    }

    pub fn shown(&self) -> bool {
        self.rect[2] > 0.0 && self.rect[3] > 0.0
    }
}

/// The elements in a message, in order.
pub fn elements(all: &Value) -> Vec<Element> {
    let read = |e: &Value| {
        let rect = e.get("rect").map_or(&[][..], Value::items);
        let side = |i: usize| rect.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let (n, up) = (e.num("n") as usize, e.num("up") as usize);
        Element {
            n,
            // What it is in comes before it. Anything else could be a circle,
            // and following that would never end.
            up: if up < n { up } else { 0 },
            tag: e.text("tag").into(),
            file: e.text("file").into(),
            line: e.num("line") as usize,
            col: e.num("col") as usize,
            rect: [side(0), side(1), side(2), side(3)],
            text: e.text("text").into(),
            looks: e.text("looks").into(),
            times: (e.num("times") as usize).max(1),
            layout: e.get("layout").cloned(),
        }
    };
    // They count from 1; 0 stands for none.
    all.items().iter().map(read).filter(|e| e.n > 0).collect()
}

/// An element in the list, and how it is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Node<'e> {
    pub element: &'e Element,
    pub depth: usize,
    /// Nothing is listed under it.
    pub leaf: bool,
    pub open: bool,
}

/// The elements to list: those whose tag, text or place has `find` in it, and
/// only the app's own unless `inside`. Without anything to find, also not
/// what is in one of `closed`.
pub fn tree<'e>(
    all: &'e [Element],
    find: &str,
    inside: bool,
    closed: &HashSet<usize>,
) -> Vec<Node<'e>> {
    let query = ruvi::Query::new(find);
    let mut out: Vec<Node> = Vec::new();
    // For each: how deep what is in it is, whether that is hidden, and the
    // row it is under.
    let mut around = vec![(0usize, false, None::<usize>); all.len() + 1];
    for e in all {
        let (depth, hidden, row) = around.get(e.up).copied().unwrap_or_default();
        let listed = inside || !e.built_in();
        let mut below = (depth, hidden, row);
        if listed {
            if let Some(up) = row.and_then(|r| out.get_mut(r)) {
                up.leaf = false;
            }
            let open = !closed.contains(&e.n);
            below = (depth + 1, hidden || !open, None);
            let found = match query.is_empty() {
                true => !hidden,
                false => query.any([e.tag.as_str(), &e.text, &e.file]),
            };
            if found {
                below.2 = Some(out.len());
                out.push(Node {
                    element: e,
                    depth: if query.is_empty() { depth } else { 0 },
                    leaf: true,
                    open,
                });
            }
        }
        if let Some(a) = around.get_mut(e.n) {
            *a = below;
        }
    }
    out
}

/// A field of the state.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// `todos.items.2.done`
    pub path: String,
    pub name: String,
    pub depth: usize,
    /// As text; for a list or map, how much is in it.
    pub value: String,
    /// `text`, `number`, `bool`, `none`, `group`, or `more` for items that
    /// aren't listed.
    pub kind: &'static str,
    /// What is in it is listed.
    pub open: bool,
}

/// The most items of one list that are shown.
const ITEMS: usize = 200;
/// A list longer than this starts closed.
const LONG: usize = 20;

/// Every field of the state whose path has `find` in it. Lists are open unless
/// they are long; those in `turned` are the other way around.
pub fn fields(state: &Value, find: &str, turned: &HashSet<String>) -> Vec<Field> {
    let query = ruvi::Query::new(find);
    let mut out = Vec::new();
    let mut list = Lister {
        all: !query.is_empty(),
        turned,
        out: &mut out,
    };
    for (name, v) in state.fields() {
        list.add(v, name.clone(), name, 0);
    }
    if !query.is_empty() {
        out.retain(|f| {
            !matches!(f.kind, "group" | "more") && query.any([f.path.as_str(), &f.value])
        });
        for f in &mut out {
            (f.name, f.depth) = (f.path.clone(), 0);
        }
    }
    out
}

struct Lister<'a> {
    /// Also what is in closed ones.
    all: bool,
    turned: &'a HashSet<String>,
    out: &'a mut Vec<Field>,
}

impl Lister<'_> {
    fn add(&mut self, v: &Value, path: String, name: &str, depth: usize) {
        let (kind, value) = match v {
            Value::Null => ("none", "none".to_string()),
            Value::Bool(b) => ("bool", b.to_string()),
            Value::Num(n) => ("number", n.clone()),
            Value::Text(t) => ("text", t.clone()),
            Value::List(l) if l.len() == 1 => ("group", "1 item".into()),
            Value::List(l) => ("group", format!("{} items", l.len())),
            Value::Map(_) => ("group", String::new()),
        };
        let long = v.items().len() > LONG;
        let open = kind == "group" && long == self.turned.contains(&path);
        self.out.push(Field {
            path: path.clone(),
            name: name.into(),
            depth,
            value,
            kind,
            open,
        });
        if !open && !self.all {
            return;
        }
        for (name, v) in v.fields() {
            self.add(v, format!("{path}.{name}"), name, depth + 1);
        }
        for (i, v) in v.items().iter().take(ITEMS).enumerate() {
            self.add(v, format!("{path}.{i}"), &i.to_string(), depth + 1);
        }
        let more = v.items().len().saturating_sub(ITEMS);
        if more > 0 {
            self.out.push(Field {
                name: String::new(),
                depth: depth + 1,
                value: format!("and {more} more"),
                kind: "more",
                open: false,
                path,
            });
        }
    }
}

/// The value at `path` in `state`: `todos.items.2.done`.
pub fn at<'v>(state: &'v Value, path: &str) -> Option<&'v Value> {
    path.split('.').try_fold(state, |v, name| match v {
        Value::List(l) => l.get(name.parse::<usize>().ok()?),
        v => v.get(name),
    })
}

/// A new item for a list like `list`: the fields it doesn't name start as they
/// do in Rust.
fn blank(list: &[Value]) -> Value {
    match list.last() {
        Some(Value::Text(_)) => "".into(),
        Some(Value::Num(_)) => 0.into(),
        Some(Value::Bool(_)) => false.into(),
        Some(Value::List(_)) => Value::List(Vec::new()),
        _ => Value::Map(Vec::new()),
    }
}

/// The list at `path` with one more item.
pub fn longer(state: &Value, path: &str) -> Option<Value> {
    let Value::List(mut l) = at(state, path)?.clone() else {
        return None;
    };
    l.push(blank(&l));
    Some(Value::List(l))
}

/// The path of the list that the item at `path` is in, and that list without
/// the item, or with it twice.
pub fn with_item(state: &Value, path: &str, twice: bool) -> Option<(String, Value)> {
    let (list, i) = path.rsplit_once('.')?;
    let Value::List(mut l) = at(state, list)?.clone() else {
        return None;
    };
    let i = i.parse().ok().filter(|i| *i < l.len())?;
    match twice {
        true => l.insert(i, l[i].clone()),
        false => drop(l.remove(i)),
    }
    Some((list.into(), Value::List(l)))
}

/// JSON on several lines, to read or copy.
pub fn pretty(v: &Value) -> String {
    fn add(v: &Value, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth + 1);
        let end = "  ".repeat(depth);
        let (open, close, len) = match v {
            Value::List(l) if !l.is_empty() => ('[', ']', l.len()),
            Value::Map(m) if !m.is_empty() => ('{', '}', m.len()),
            v => return *out += &v.to_string(),
        };
        out.push(open);
        for i in 0..len {
            *out += if i == 0 { "\n" } else { ",\n" };
            *out += &pad;
            if let Some((name, v)) = v.fields().get(i) {
                *out += &format!("{}: ", Value::from(name.as_str()));
                add(v, depth + 1, out);
            } else if let Some(v) = v.items().get(i) {
                add(v, depth + 1, out);
            }
        }
        *out += &format!("\n{end}{close}");
    }
    let mut out = String::new();
    add(v, 0, &mut out);
    out
}

/// The request in message `m`, for a terminal.
pub fn curl(m: &Value) -> String {
    let quoted = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let mut out = format!("curl -X {} {}", m.text("method"), quoted(m.text("url")));
    let headers = m.get("headers").map_or(&[][..], Value::items);
    for h in headers.iter().filter_map(Value::as_str) {
        out += &format!(" \\\n  -H {}", quoted(h));
    }
    if !m.text("body").is_empty() {
        out += &format!(" \\\n  --data-raw {}", quoted(m.text("body")));
    }
    out
}

/// What was typed for a field, as a value like the one it has.
pub fn typed(kind: &str, text: &str) -> Result<Value, String> {
    match kind {
        "text" => Ok(text.into()),
        "bool" => match text.trim() {
            "true" => Ok(true.into()),
            "false" => Ok(false.into()),
            _ => Err("type true or false".into()),
        },
        "number" => match text.trim().parse::<f64>() {
            Ok(n) if n.is_finite() => Ok(Value::Num(text.trim().into())),
            _ => Err(format!("{text:?} is not a number")),
        },
        "json" => Value::parse(text).ok_or("this is not JSON".into()),
        _ => Err("this can't be typed in".into()),
    }
}

/// `text` in pieces of at most `width` characters, one a line.
pub fn lines(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.replace('\t', "    ").chars().collect();
        if chars.is_empty() {
            out.push(String::new());
        }
        out.extend(chars.chunks(width).map(|c| c.iter().collect::<String>()));
    }
    out
}

/// Text without the codes that color it in a terminal.
pub fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("\u{1b}[") {
        out += &rest[..i];
        let code = &rest[i + 2..];
        let end = code.find(|c: char| c.is_ascii_alphabetic());
        rest = end.map_or("", |e| &code[e + 1..]);
    }
    out + rest
}

/// A test of the app `krate` that does `steps`.
pub fn test(krate: &str, steps: &[String]) -> String {
    let has = |name: &str| {
        steps
            .iter()
            .any(|s| !s.starts_with("//") && s.contains(name))
    };
    let names = [
        ("Key::", "Key"),
        ("ModifiersState::", "ModifiersState"),
        ("NamedKey::", "NamedKey"),
    ];
    // `NamedKey::` ends in `Key::`, too.
    let used = |n: &(&str, &str)| match n.1 {
        "Key" => has("(Key::") || has(" Key::"),
        _ => has(n.0),
    };
    let names: Vec<&str> = names.iter().filter(|n| used(n)).map(|n| n.1).collect();
    let import = match names.as_slice() {
        [] => String::new(),
        [one] => format!("use ruvi::{one};\n"),
        all => format!("use ruvi::{{{}}};\n", all.join(", ")),
    };
    let steps: String = steps.iter().map(|s| format!("    {s}\n")).collect();
    format!(
        "//! Recorded with ruvi dev. The notes say what each step changed: turn the ones
//! that matter into assertions, like `assert!(s.shows(\"Saved\"));`.
//! For an app with its own events, start it with `Screen::with_app`.

use {krate}::ui;
use ruvi::testing::Screen;
{import}
#[test]
fn recorded() {{
    let mut s = Screen::new(ui::UiState::new());
{steps}    s.check();
}}
"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(n: usize, up: usize, tag: &str, file: &str) -> Element {
        Element {
            n,
            up,
            tag: tag.into(),
            file: file.into(),
            ..Element::default()
        }
    }

    #[test]
    fn a_tree_leaves_out_what_is_built_in() {
        let all = [
            element(1, 0, "col", "ui/app.rui"),
            element(2, 1, "card", "ui/app.rui"),
            element(3, 2, "box", "ruvi:kit/card/card"),
            element(4, 3, "text", "ui/app.rui"),
        ];
        let look = |find, inside| -> Vec<(usize, usize)> {
            let t = tree(&all, find, inside, &HashSet::new());
            t.into_iter().map(|n| (n.element.n, n.depth)).collect()
        };
        assert_eq!(look("", false), [(1, 0), (2, 1), (4, 2)]);
        assert_eq!(look("", true), [(1, 0), (2, 1), (3, 2), (4, 3)]);
        assert_eq!(look("text", false), [(4, 0)]);

        let t = tree(&all, "", false, &HashSet::from([2]));
        let of = |n: &Node| (n.element.n, n.leaf, n.open);
        let short: Vec<_> = t.iter().map(of).collect();
        assert_eq!(short, [(1, false, true), (2, false, false)], "closed");
    }

    #[test]
    fn nothing_is_in_itself() {
        let all = r#"[{"n":0},{"n":1,"up":2},{"n":2,"up":2},{"n":3,"up":2}]"#;
        let all = elements(&Value::parse(all).expect("JSON"));
        let ups: Vec<_> = all.iter().map(|e| e.up).collect();
        assert_eq!(ups, [0, 0, 2]);
    }

    #[test]
    fn fields_of_a_state() {
        let v = Value::parse(r#"{"todos":{"new":"x","items":[{"done":true}]}}"#).expect("JSON");
        let none = HashSet::new();
        let all = fields(&v, "", &none);
        let short: Vec<_> = all
            .iter()
            .map(|f| (f.path.as_str(), f.depth, f.kind))
            .collect();
        assert_eq!(
            short,
            [
                ("todos", 0, "group"),
                ("todos.new", 1, "text"),
                ("todos.items", 1, "group"),
                ("todos.items.0", 2, "group"),
                ("todos.items.0.done", 3, "bool"),
            ]
        );
        let found = fields(&v, "done", &none);
        assert_eq!(
            (found.len(), found[0].name.as_str()),
            (1, "todos.items.0.done")
        );
    }

    #[test]
    fn long_lists_start_closed() {
        let v = Value::map([("n", vec![1.0; 300].into())]);
        let list = |turned: &[&str]| {
            let turned = turned.iter().map(|t| t.to_string()).collect();
            fields(&v, "", &turned)
        };
        assert_eq!(list(&[]).len(), 1);
        let open = list(&["n"]);
        assert_eq!(open.len(), 1 + ITEMS + 1);
        let last = &open[ITEMS + 1];
        assert_eq!((last.kind, last.value.as_str()), ("more", "and 100 more"));
    }

    #[test]
    fn items_come_and_go() {
        let v = Value::parse(r#"{"a":{"l":[{"x":1},{"x":2}]}}"#).expect("JSON");
        let text = |v: Option<Value>| v.expect("a list").to_string();
        assert_eq!(text(longer(&v, "a.l")), r#"[{"x":1},{"x":2},{}]"#);
        let (path, list) = with_item(&v, "a.l.0", false).expect("there");
        assert_eq!(
            (path.as_str(), text(Some(list)).as_str()),
            ("a.l", r#"[{"x":2}]"#)
        );
        let (_, list) = with_item(&v, "a.l.1", true).expect("there");
        assert_eq!(text(Some(list)), r#"[{"x":1},{"x":2},{"x":2}]"#);
        assert!(longer(&v, "a").is_none() && with_item(&v, "a.l.2", true).is_none());
    }

    #[test]
    fn json_to_read() {
        let v = Value::parse(r#"{"a":[1,{}],"b":"x\"y"}"#).expect("JSON");
        assert_eq!(
            pretty(&v),
            "{\n  \"a\": [\n    1,\n    {}\n  ],\n  \"b\": \"x\\\"y\"\n}"
        );
        assert_eq!(Value::parse(&pretty(&v)), Some(v));
    }

    #[test]
    fn a_request_for_a_terminal() {
        let m =
            r#"{"method":"POST","url":"https://a.test/?q=it's","headers":["A: b"],"body":"{}"}"#;
        assert_eq!(
            curl(&Value::parse(m).expect("JSON")),
            "curl -X POST 'https://a.test/?q=it'\\''s' \\\n  -H 'A: b' \\\n  --data-raw '{}'"
        );
    }

    #[test]
    fn typed_values_keep_their_kind() {
        assert_eq!(typed("number", " 5 "), Ok(Value::Num("5".into())));
        assert!(typed("number", "five").is_err() && typed("number", "NaN").is_err());
        assert_eq!(typed("bool", "true"), Ok(true.into()));
        assert_eq!(typed("text", " a"), Ok(" a".into()));
    }

    #[test]
    fn output_is_plain_and_short() {
        assert_eq!(plain("\u{1b}[1m\u{1b}[31merror\u{1b}[0m: x"), "error: x");
        assert_eq!(lines("abcde\n\nf", 2), ["ab", "cd", "e", "", "f"]);
    }
}
