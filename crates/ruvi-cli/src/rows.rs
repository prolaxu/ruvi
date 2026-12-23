//! What the app says, as rows for the tools window.

use ruvi::dev::Value;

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
        Element {
            n: e.num("n") as usize,
            up: e.num("up") as usize,
            tag: e.text("tag").into(),
            file: e.text("file").into(),
            line: e.num("line") as usize,
            col: e.num("col") as usize,
            rect: [side(0), side(1), side(2), side(3)],
            text: e.text("text").into(),
            looks: e.text("looks").into(),
        }
    };
    all.items().iter().map(read).collect()
}

/// The elements to list and how deep each is: those whose tag, text or place
/// has `find` in it, and only the app's own unless `inside`.
pub fn tree<'e>(all: &'e [Element], find: &str, inside: bool) -> Vec<(&'e Element, usize)> {
    let query = ruvi::Query::new(find);
    // Each one's depth, counting only those that can be listed.
    let mut depth = vec![0usize; all.len() + 1];
    let mut out = Vec::new();
    for e in all {
        let listed = inside || !e.built_in();
        let around = depth.get(e.up).copied().unwrap_or(0);
        if let Some(d) = depth.get_mut(e.n) {
            *d = around + usize::from(listed);
        }
        if listed && query.any([e.tag.as_str(), &e.text, &e.file]) {
            out.push((e, if query.is_empty() { around } else { 0 }));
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
    /// `text`, `number`, `bool`, `none` or `group`.
    pub kind: &'static str,
}

/// The most items of one list that are shown.
const ITEMS: usize = 200;

/// Every field of the state whose path has `find` in it.
pub fn fields(state: &Value, find: &str) -> Vec<Field> {
    let mut out = Vec::new();
    for (name, v) in state.fields() {
        add(v, name.clone(), name, 0, &mut out);
    }
    let query = ruvi::Query::new(find);
    if !query.is_empty() {
        out.retain(|f| f.kind != "group" && query.matches(&f.path));
        for f in &mut out {
            (f.name, f.depth) = (f.path.clone(), 0);
        }
    }
    out
}

fn add(v: &Value, path: String, name: &str, depth: usize, out: &mut Vec<Field>) {
    let (kind, value) = match v {
        Value::Null => ("none", "none".to_string()),
        Value::Bool(b) => ("bool", b.to_string()),
        Value::Num(n) => ("number", n.clone()),
        Value::Text(t) => ("text", t.clone()),
        Value::List(l) => (
            "group",
            if l.len() == 1 {
                "1 item".into()
            } else {
                format!("{} items", l.len())
            },
        ),
        Value::Map(_) => ("group", String::new()),
    };
    out.push(Field {
        path: path.clone(),
        name: name.into(),
        depth,
        value,
        kind,
    });
    for (name, v) in v.fields() {
        add(v, format!("{path}.{name}"), name, depth + 1, out);
    }
    for (i, v) in v.items().iter().take(ITEMS).enumerate() {
        add(v, format!("{path}.{i}"), &i.to_string(), depth + 1, out);
    }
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
            let t = tree(&all, find, inside);
            t.into_iter().map(|(e, d)| (e.n, d)).collect()
        };
        assert_eq!(look("", false), [(1, 0), (2, 1), (4, 2)]);
        assert_eq!(look("", true), [(1, 0), (2, 1), (3, 2), (4, 3)]);
        assert_eq!(look("text", false), [(4, 0)]);
    }

    #[test]
    fn fields_of_a_state() {
        let v = Value::parse(r#"{"todos":{"new":"x","items":[{"done":true}]}}"#).expect("JSON");
        let all = fields(&v, "");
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
        let found = fields(&v, "done");
        assert_eq!(
            (found.len(), found[0].name.as_str()),
            (1, "todos.items.0.done")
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
