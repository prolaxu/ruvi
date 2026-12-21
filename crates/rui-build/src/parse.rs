//! Reads a `.rui` document and the files it imports, validates them and
//! builds the layout tree.
//!
//! The template syntax is Vue's: `{{ expr }}` in text, `:attr="expr"` to
//! bind, `@click="store.action"`, `v-if` / `v-else-if` / `v-else`,
//! `v-for="(item, i) in store.list"` and `v-model="store.field"`. State lives
//! in Rust: structs with `#[derive(rui::Store)]` in `<rscript>`
//! blocks (inline, or `src="file.rs"`), read here with `syn`.
//!
//! Positions are not computed here: codegen turns the tree into layout
//! functions that run with the real window size, so the UI is responsive.

use crate::expr::{self, Access, Resolve};
use crate::model::*;
use crate::rust::{self, Read, RustTy};
use crate::utility;
use crate::Error;
use roxmltree::{Document, Node as XNode};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

const STYLE_ATTRS: &[&str] = &[
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "padding",
    "margin",
    "gap",
    "radius",
    "bg",
    "shadow",
    "border",
    "align",
    "justify",
    "wrap",
    "transition",
    "hover-bg",
    "press-bg",
    "hover-shadow",
    "hover-border",
    "hover-scale",
    "press-scale",
    "hover-lift",
    "ripple",
];
const TEXT_STYLE_ATTRS: &[&str] = &["size", "color", "weight", "wrap"];
/// Attributes every layout element takes besides its style.
const ELEMENT_ATTRS: &[&str] = &[
    "id",
    "class",
    "v-if",
    "v-else-if",
    "v-else",
    "v-show",
    "v-for",
    "virtual",
];
/// What a box with `v-model` also takes.
const INPUT_ATTRS: &[&str] = &[
    "v-model",
    "@submit",
    "@change",
    "maxlength",
    "autofocus",
    "multiline",
];
const UI_ATTRS: &[&str] = &[
    "title",
    "width",
    "height",
    "min-width",
    "min-height",
    "bg",
    "resizable",
    "focus-color",
];
const BUILTIN_TAGS: &[&str] = &[
    "template",
    "style",
    "import",
    "rscript",
    "color",
    "gradient",
    "shadow",
    "class",
    "component",
    "slot",
    "overlay",
    "icon",
    "img",
    "scroll",
    "row",
    "col",
    "box",
    "text",
];
/// Declarations allowed directly in `<ui>` and `<module>`.
const DECL_TAGS: &[&str] = &["import", "rscript", "style", "component", "template"];
/// Upper bound on a list's `max`, to keep the box arrays sane.
const MAX_LIST: usize = 10_000;
/// Rows a virtual list keeps: enough to fill a tall window with short rows.
/// The most row slots a list inside a list may have in all (outer max
/// times inner max).
const MAX_NESTED: usize = 4000;
const VIRTUAL_SLOTS: usize = 64;
/// Components nested deeper than this are taken to be recursive.
const MAX_DEPTH: usize = 32;
const INTERACTION_ATTRS: &[&str] = &[
    "hover-bg",
    "press-bg",
    "hover-shadow",
    "hover-border",
    "hover-scale",
    "press-scale",
    "hover-lift",
    "ripple",
    "@click",
    "@drag",
];

const DEFAULT_TEXT_SIZE: f32 = 16.0;
const DEFAULT_TEXT_COLOR: [f32; 4] = [0.973, 0.980, 0.988, 1.0];
/// Clickable elements get these unless they say otherwise.
const DEFAULT_PRESS_SCALE: f32 = 0.97;
const DEFAULT_RIPPLE: [f32; 4] = [1.0, 1.0, 1.0, 0.22];
const DEFAULT_TRANSITION_MS: f32 = 160.0;

/// Names the generated `UiState` already uses, plus keywords.
const RESERVED: &[&str] = &[
    "new",
    "default",
    "layout",
    "boxes",
    "texts",
    "meta",
    "dirty",
    "sync",
    "action",
    "len",
    "as",
    "break",
    "const",
    "continue",
    "crate",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "async",
    "await",
    "dyn",
    "abstract",
    "become",
    "box",
    "do",
    "final",
    "macro",
    "override",
    "priv",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    "try",
    "gen",
    "and",
    "or",
    "not",
    "focused",
    "focus",
    "focused_input",
    "key",
    "transparent",
];

/// In the XML handed to roxmltree, `@name` and `:name` attributes are
/// spelled with these (valid XML name) characters, one for one so columns
/// stay right.
const EVENT: char = '\u{C0}';
const BIND: char = '\u{C1}';
/// `#name` on a `<template>` filling a named slot.
const SLOT: char = '\u{C2}';

/// Reads an imported file.
pub type Loader<'l> = &'l dyn Fn(&Path) -> std::io::Result<String>;

enum Fill {
    Solid([f32; 4]),
    Gradient([f32; 4], [f32; 4]),
}

/// A `<component>`: one root element, and props with optional defaults.
struct ComponentDef<'a, 'input> {
    root: XNode<'a, 'input>,
    props: Vec<(String, Option<String>)>,
    /// Events it sends with `$emit('name')`, handled at the use site.
    emits: Vec<String>,
}

/// A prop's value: expression source, and its text when given statically.
#[derive(Clone)]
struct Prop {
    expr: String,
    text: Option<String>,
}

/// An attribute: its name as written (`bg`, `:bg`, `@click`, `v-if`), its
/// value, and whether it fell through from a component's use site (then any
/// props in it were already filled in).
#[derive(Clone)]
struct Attr {
    name: String,
    value: String,
    outer: bool,
    /// An event handler from a use site, parsed there (its names and
    /// `$emit`s mean what they mean where it was written).
    action: Option<Action>,
}

/// A component being expanded.
struct Frame<'a, 'input> {
    props: HashMap<String, Prop>,
    /// The use site; its children fill `<slot/>`.
    site: XNode<'a, 'input>,
    /// The component's root element, which gets `fallthrough`.
    root: XNode<'a, 'input>,
    /// Use-site attributes that are not props, as in Vue.
    fallthrough: Vec<Attr>,
    /// The store holding this use's own state, if the component has one.
    local: Option<usize>,
    /// Its events, and the handlers the use site gave (parsed there).
    emits: Vec<String>,
    events: HashMap<String, Action>,
}

/// `v-for="(item, i) in store.list"` being expanded.
#[derive(Clone)]
struct Alias {
    item: String,
    index: Option<String>,
    list: usize,
}

/// How the parent lays out its children, which a `v-for` list follows.
#[derive(Clone, Copy)]
struct Flow {
    row: bool,
    gap: f32,
    align: Align,
}

/// What an element's classes set, and which class or utility set each.
type ClassAttrs = (HashMap<String, String>, HashMap<String, String>);

/// A container's layout, at one breakpoint.
struct Layout {
    row: bool,
    wrap: bool,
    gap: f32,
    justify: Justify,
    align: Align,
    padding: Edges,
    margin: Edges,
    width: Width,
    height: Height,
    min_width: f32,
    max_width: Option<f32>,
    min_height: f32,
    hidden: bool,
}

impl Layout {
    fn node(
        self,
        box_index: Option<usize>,
        children: Vec<Node>,
        boxes: (usize, usize),
        texts: (usize, usize),
    ) -> Node {
        Node {
            kind: NodeKind::Container(Container {
                row: self.row,
                wrap: self.wrap,
                gap: self.gap,
                justify: self.justify,
                align: self.align,
                padding: self.padding,
                box_index,
                children,
            }),
            margin: self.margin,
            width: self.width,
            height: self.height,
            min_width: self.min_width,
            max_width: self.max_width,
            min_height: self.min_height,
            show: None,
            hidden: self.hidden,
            alts: Vec::new(),
            boxes,
            texts,
        }
    }
}

/// A `<rscript>` body, cut out before the XML is parsed.
#[derive(Clone)]
struct RawScript {
    code: String,
    line: usize,
    col: usize,
}

struct Ctx<'a, 'input> {
    docs: &'a [Document<'input>],
    names: &'a [String],
    paths: &'a [PathBuf],
    raw_scripts: &'a [Vec<RawScript>],
    load: Loader<'a>,
    colors: HashMap<String, [f32; 4]>,
    color_order: Vec<String>,
    grads: HashMap<String, ([f32; 4], [f32; 4])>,
    shadows: HashMap<String, Shadow>,
    classes: HashMap<String, HashMap<String, String>>,
    components: HashMap<String, ComponentDef<'a, 'input>>,
    frames: Vec<Frame<'a, 'input>>,
    stores: Vec<Store>,
    /// Each store's methods, for checking actions.
    methods: Vec<Vec<rust::Method>>,
    vars: Vec<Var>,
    lists: Vec<ListDef>,
    getters: Vec<Getter>,
    scripts: Vec<Script>,
    linked: Vec<PathBuf>,
    /// The `v-for` whose template is being parsed.
    alias: Option<Alias>,
    /// In a nested `v-for`: the outer one's names.
    outer: Option<Alias>,
    /// The element with that `v-for`, while it is parsed as the template.
    for_node: Option<XNode<'a, 'input>>,
    /// Tokens, classes and components the app declares itself: the built-in
    /// kit's ones with these names are skipped, so the app's win.
    overrides: HashSet<(&'static str, String)>,
    /// The app file's own `ref` state, which its template reads by bare name.
    root_local: Option<usize>,
    /// Every struct in the scripts.
    structs: Vec<rust::Struct>,
    /// A component file's own store, by document: made once per use.
    local_stores: HashMap<String, rust::Struct>,
    /// How many instances of each component's state there are, for names.
    instances: HashMap<String, usize>,
    /// `<overlay>`s found so far.
    overlays: Vec<Overlay>,
    /// Closing actions of the `auto-close` overlays being parsed: every
    /// click inside one also closes it.
    auto_close: Vec<Action>,
    /// Virtual lists so far.
    windows: usize,
    /// `<scroll>` areas so far.
    scrolls: Vec<ScrollArea>,
    /// Inside a `<scroll>`.
    in_scroll: bool,
    /// Parsing a `@drag` handler, where `$event.x` and `$event.y` work.
    in_drag: std::cell::Cell<bool>,
    /// Handlers made so far, for their ids.
    handlers: std::cell::Cell<usize>,
    /// The window width being laid out, for `md:` utilities (0: the base).
    bp: std::cell::Cell<f32>,
    /// The `v-model` box being parsed, for `focused`.
    cur_input: Option<usize>,
    inputs: Vec<Input>,
    autofocus: Option<usize>,
    ids: HashSet<String>,
    boxes: Vec<GenBox>,
    texts: Vec<GenText>,
}

/// One file: its name in messages, its path for resolving imports, its
/// text as roxmltree reads it, and its `<rscript>` bodies.
struct Source {
    name: String,
    path: PathBuf,
    text: String,
    scripts: Vec<RawScript>,
}

/// Parses `source` (named `file`), reading imports from disk relative to it.
pub fn parse(source: &str, file: &str) -> Result<Ui, Error> {
    parse_with(source, file, &|p: &Path| std::fs::read_to_string(p), false)
}

/// Like [`parse`], with imports read by `load`. With `module_ok`, a file whose
/// root is `<module>` is accepted and checked on its own.
pub fn parse_with(source: &str, file: &str, load: Loader, module_ok: bool) -> Result<Ui, Error> {
    let (text, scripts) = prepare(source);
    let mut sources = vec![Source {
        name: file.to_string(),
        path: PathBuf::from(file),
        text,
        scripts,
    }];
    let mut order = Vec::new();
    load_imports(0, &mut sources, &mut order, &mut Vec::new(), load)?;
    let docs = sources
        .iter()
        .map(|s| Document::parse(&s.text).map_err(|e| xml_error(&e, &s.name)))
        .collect::<Result<Vec<_>, _>>()?;
    let names: Vec<String> = sources.iter().map(|s| s.name.clone()).collect();
    let paths: Vec<PathBuf> = sources.iter().map(|s| s.path.clone()).collect();
    let raw_scripts: Vec<Vec<RawScript>> = sources.iter().map(|s| s.scripts.clone()).collect();
    let mut cx = Ctx {
        docs: &docs,
        names: &names,
        paths: &paths,
        raw_scripts: &raw_scripts,
        load,
        colors: HashMap::new(),
        color_order: Vec::new(),
        grads: HashMap::new(),
        shadows: HashMap::new(),
        classes: HashMap::new(),
        components: HashMap::new(),
        frames: Vec::new(),
        stores: Vec::new(),
        methods: Vec::new(),
        vars: Vec::new(),
        lists: Vec::new(),
        getters: Vec::new(),
        scripts: Vec::new(),
        linked: Vec::new(),
        alias: None,
        outer: None,
        for_node: None,
        overrides: HashSet::new(),
        bp: std::cell::Cell::new(0.0),
        handlers: std::cell::Cell::new(0),
        in_drag: std::cell::Cell::new(false),
        windows: 0,
        scrolls: Vec::new(),
        in_scroll: false,
        overlays: Vec::new(),
        auto_close: Vec::new(),
        structs: Vec::new(),
        root_local: None,
        local_stores: HashMap::new(),
        instances: HashMap::new(),
        cur_input: None,
        inputs: Vec::new(),
        autofocus: None,
        ids: HashSet::new(),
        boxes: Vec::new(),
        texts: Vec::new(),
    };
    let mut ui = cx.document(&order, module_ok)?;
    let linked = std::mem::take(&mut cx.linked);
    drop(cx);
    ui.files = paths;
    ui.files.extend(linked);
    Ok(ui)
}

fn xml_error(e: &roxmltree::Error, file: &str) -> Error {
    // roxmltree appends " at line:col"; the position has its own fields.
    let message = e.to_string();
    let message = match message.rsplit_once(" at ") {
        Some((m, pos)) if pos.contains(':') => m.to_string(),
        _ => message,
    };
    let (line, col) = place(e.pos().row, e.pos().col);
    Error::Xml {
        file: file.to_string(),
        line,
        col,
        message,
    }
}

/// `{ 'bg-accent p-2': on, 'bg-surface': !on }` -> (utilities, condition) pairs.
fn class_object(src: &str) -> Result<Vec<(String, String)>, String> {
    let s = src.trim();
    let Some(body) = s.strip_prefix('{').and_then(|b| b.strip_suffix('}')) else {
        return Err(format!(
            ":class takes an object of utilities and conditions, like :class=\"{{ 'bg-accent': on }}\", not '{s}'"
        ));
    };
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut parts = Vec::new();
    for (i, c) in body.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    for p in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
        let q = p.chars().next().unwrap_or(' ');
        let rest = if q == '\'' || q == '"' { &p[1..] } else { "" };
        let Some((names, cond)) = rest
            .split_once(q)
            .and_then(|(n, r)| Some((n, r.trim().strip_prefix(':')?)))
        else {
            return Err(format!(
                ":class entries are 'utilities': condition, not '{p}'"
            ));
        };
        out.push((names.trim().to_string(), cond.trim().to_string()));
    }
    Ok(out)
}

/// `~3~p-2` (a fixed `:class` entry, see `class_names`) -> (Some(3), "p-2").
fn unmark(n: &str) -> (Option<usize>, &str) {
    n.strip_prefix('~')
        .and_then(|r| r.split_once('~'))
        .and_then(|(k, u)| Some((Some(k.parse().ok()?), u)))
        .unwrap_or((None, n))
}

/// Attributes that can't follow state, so `:key="1 color"` just fills in props.
const TEXT_BOUND: &[&str] = &[
    "border",
    "hover-border",
    "padding",
    "margin",
    "shadow",
    "hover-shadow",
    "radius",
    "gap",
];

/// Props that take a color, where a token's bare name works: `color="primary"`.
const COLOR_PROPS: &[&str] = &["color", "text_color", "tone", "fg", "bg", "track"];

/// `$emit('close')` -> `close`.
fn emitted(stmt: &str) -> Option<&str> {
    let inner = stmt.strip_prefix("$emit(")?.strip_suffix(')')?.trim();
    inner
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| inner.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
}

/// Splits `s` at `sep` outside quotes and brackets.
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut out = Vec::new();
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, c) if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// `count += 1` -> ("count", "+=", "1"); `n++` -> ("n", "+=", "1").
/// `None` for anything else (a method call).
fn assignment(stmt: &str) -> Option<(&str, String, String)> {
    if let Some(l) = stmt.strip_suffix("++") {
        return Some((l, "+=".into(), "1".into()));
    }
    if let Some(l) = stmt.strip_suffix("--") {
        return Some((l, "-=".into(), "1".into()));
    }
    let b = stmt.as_bytes();
    let mut quote = None;
    for i in 0..b.len() {
        let c = b[i] as char;
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => continue,
            None if c == '\'' || c == '"' => quote = Some(c),
            _ => {}
        }
        if quote.is_some() || c != '=' {
            continue;
        }
        let next = b.get(i + 1).copied();
        let prev = if i > 0 { b[i - 1] as char } else { ' ' };
        if next == Some(b'=') || prev == '=' || prev == '!' {
            continue; // == or !=
        }
        let (lhs_end, op) = match prev {
            '+' | '-' | '*' | '/' => (i - 1, format!("{prev}=")),
            _ => (i, "=".to_string()),
        };
        // `<=` and `>=` arrive as stand-ins or '>'; not assignments.
        if prev == '>' || stmt[..i].ends_with(crate::expr::LT) {
            continue;
        }
        let lhs = stmt[..lhs_end].trim();
        let ok = !lhs.is_empty()
            && lhs
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
        return ok.then(|| (lhs, op, stmt[i + 1..].trim().to_string()));
    }
    None
}

/// `a/./b/../c` -> `a/c`, without touching the file system.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if out.file_name().is_some() => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// Turns `.rui` text into XML roxmltree accepts, keeping every line and
/// column where it was:
///
/// - `<rscript>` bodies are cut out (blanked) and returned;
/// - `@event` and `:prop` attribute names get XML-safe first characters;
/// - `<` and `&&` inside attribute values and `{{ }}` become stand-ins the
///   expression parser reads back.
fn prepare(src: &str) -> (String, Vec<RawScript>) {
    let c: Vec<char> = src.chars().collect();
    let at = |i: usize, s: &str| {
        s.chars()
            .enumerate()
            .all(|(k, ch)| c.get(i + k) == Some(&ch))
    };
    let mut out = String::with_capacity(src.len());
    let mut scripts = Vec::new();
    let (mut line, mut col) = (1usize, 1usize);
    let mut i = 0;
    // Copies c[i] and keeps the position up to date.
    macro_rules! put {
        ($ch:expr) => {{
            let ch: char = $ch;
            out.push(ch);
            if c[i] == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
        }};
    }
    let escape = |out: &mut String, c: &[char], i: usize| -> usize {
        // Returns how many characters were consumed (0: none special).
        if c[i] == '<' {
            out.push(crate::expr::LT);
            1
        } else if c[i] == '&' && c.get(i + 1) == Some(&'&') {
            out.push(crate::expr::AMP);
            out.push(crate::expr::AMP);
            2
        } else {
            0
        }
    };
    while i < c.len() {
        if at(i, "<!--") {
            while i < c.len() && !at(i, "-->") {
                put!(c[i]);
            }
            for _ in 0..3.min(c.len() - i) {
                put!(c[i]);
            }
            continue;
        }
        if at(i, "{{") {
            put!('{');
            put!('{');
            let (mut depth, mut quote) = (0i32, None::<char>);
            while i < c.len() {
                let ch = c[i];
                if quote.is_none() && depth == 0 && at(i, "}}") {
                    break;
                }
                // Unclosed: leave the rest as it is, for the text parser to report.
                if quote.is_none() && at(i, "</") {
                    break;
                }
                match (quote, ch) {
                    (Some(q), _) if ch == q => quote = None,
                    (None, '\'' | '"') => quote = Some(ch),
                    (None, '{') => depth += 1,
                    (None, '}') => depth -= 1,
                    _ => {}
                }
                let n = escape(&mut out, &c, i);
                if n > 0 {
                    i += n;
                    col += n;
                } else {
                    put!(ch);
                }
            }
            continue;
        }
        let tag_start = c[i] == '<' && c.get(i + 1).is_some_and(|n| n.is_alphabetic());
        if !tag_start {
            put!(c[i]);
            continue;
        }
        // An opening tag: its name, then attributes up to '>'.
        put!('<');
        let name_start = i;
        while i < c.len() && !c[i].is_whitespace() && c[i] != '>' && c[i] != '/' {
            put!(c[i]);
        }
        let name: String = c[name_start..i].iter().collect();
        let mut name_next = false;
        let mut self_closing = false;
        while i < c.len() && c[i] != '>' {
            let ch = c[i];
            if ch == '"' || ch == '\'' {
                put!(ch);
                while i < c.len() && c[i] != ch {
                    let n = escape(&mut out, &c, i);
                    if n > 0 {
                        i += n;
                        col += n;
                    } else {
                        put!(c[i]);
                    }
                }
                if i < c.len() {
                    put!(ch);
                }
                name_next = false;
                continue;
            }
            if ch.is_whitespace() {
                name_next = true;
                put!(ch);
                continue;
            }
            self_closing = ch == '/';
            if name_next && ch != '/' {
                // An attribute name; a bare one (`autofocus`) gets `=""`.
                let mapped = match ch {
                    '@' => EVENT,
                    ':' => BIND,
                    '#' => SLOT,
                    _ => ch,
                };
                put!(mapped);
                while i < c.len() && !c[i].is_whitespace() && !"=>/".contains(c[i]) {
                    put!(c[i]);
                }
                let mut k = i;
                while k < c.len() && c[k].is_whitespace() {
                    k += 1;
                }
                if c.get(k) != Some(&'=') {
                    out.push_str("=\"\"");
                }
                name_next = false;
                continue;
            }
            name_next = false;
            put!(ch);
        }
        if i < c.len() {
            put!('>');
        }
        if name == "rscript" && !self_closing {
            let (l, k) = (line, col);
            let start = i;
            while i < c.len() && !at(i, "</rscript") {
                i += 1;
            }
            let body: String = c[start..i].iter().collect();
            for ch in body.chars() {
                if ch == '\n' {
                    out.push('\n');
                    line += 1;
                    col = 1;
                } else {
                    out.push(' ');
                    col += 1;
                }
            }
            scripts.push(RawScript {
                code: body,
                line: l,
                col: k,
            });
        }
    }
    (format!("{WRAP}{out}</rui-file>"), scripts)
}

/// Every file is a list of sections (`<import>`, `<rscript>`, `<style>`,
/// `<component>`, `<template>`), as in a Vue single-file component. XML
/// wants one root, so the text is wrapped in this before parsing.
const WRAP: &str = "<rui-file>";

/// A position in the wrapped text, as a position in the file.
fn place(row: u32, col: u32) -> (u32, u32) {
    if row == 1 {
        (row, col.saturating_sub(WRAP.len() as u32).max(1))
    } else {
        (row, col)
    }
}

/// Loads the files `sources[i]` imports, depth first. `order` gets every file
/// after the files it imports, so declarations come before their uses.
fn load_imports(
    i: usize,
    sources: &mut Vec<Source>,
    order: &mut Vec<usize>,
    stack: &mut Vec<usize>,
    load: Loader,
) -> Result<(), Error> {
    stack.push(i);
    let text = sources[i].text.clone();
    let name = sources[i].name.clone();
    let doc = Document::parse(&text).map_err(|e| xml_error(&e, &name))?;
    let dir = sources[i]
        .path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let at = |node: XNode, message: String| {
        let pos = doc.text_pos_at(node.range().start);
        let (line, col) = place(pos.row, pos.col);
        Error::Schema {
            file: name.clone(),
            line,
            col,
            message,
        }
    };
    for node in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("import"))
    {
        for a in node.attributes() {
            if a.name() != "src" {
                return Err(at(
                    node,
                    format!("unknown attribute '{}' on <import>; expected src", a.name()),
                ));
            }
        }
        let Some(src) = node.attribute("src") else {
            return Err(at(node, "<import> needs a 'src' attribute".into()));
        };
        let builtin = src.starts_with("rui:");
        let path = if builtin {
            PathBuf::from(src)
        } else {
            normalize(&dir.join(src))
        };
        if let Some(j) = sources.iter().position(|s| s.path == path) {
            if stack.contains(&j) {
                return Err(at(
                    node,
                    format!("'{src}' imports this file back: imports cannot form a cycle"),
                ));
            }
            continue; // already loaded through another import
        }
        let text = if builtin {
            match crate::kit::source(src) {
                Some(t) => t.to_string(),
                None => {
                    return Err(at(
                        node,
                        format!(
                            "unknown built-in module '{src}'; expected one of {}",
                            crate::kit::NAMES.join(", ")
                        ),
                    ))
                }
            }
        } else {
            load(&path).map_err(|e| at(node, format!("cannot read '{}': {e}", path.display())))?
        };
        let (text, scripts) = prepare(&text);
        sources.push(Source {
            name: path.display().to_string(),
            path,
            text,
            scripts,
        });
        load_imports(sources.len() - 1, sources, order, stack, load)?;
    }
    stack.pop();
    order.push(i);
    Ok(())
}

/// Resolves names in an expression from where it is written.
struct Scope<'c, 'a, 'input> {
    cx: &'c Ctx<'a, 'input>,
}

fn var_type(t: &RustTy) -> Option<(VarType, Access)> {
    Some(match t {
        RustTy::Num { exact: true } => (VarType::F32, Access::Plain),
        RustTy::Num { exact: false } => (VarType::F32, Access::Num),
        RustTy::Bool => (VarType::Bool, Access::Plain),
        RustTy::Text { .. } => (VarType::String, Access::Text),
        RustTy::Color => (VarType::Color, Access::Plain),
        RustTy::List(_) | RustTy::Other => return None,
    })
}

impl Resolve for Scope<'_, '_, '_> {
    fn token(&self, name: &str) -> Result<[f32; 4], String> {
        self.cx
            .colors
            .get(name)
            .copied()
            .ok_or_else(|| format!("undefined color token '${name}'"))
    }

    fn path(&self, path: &str) -> Result<(Sym, VarType), String> {
        let cx = self.cx;
        if let Some(axis) = path.strip_prefix("$event") {
            if !cx.in_drag.get() {
                return Err("$event.x and $event.y only work in @drag=\"...\"".into());
            }
            return match axis {
                ".x" => Ok((Sym::Event(0), VarType::F32)),
                ".y" => Ok((Sym::Event(1), VarType::F32)),
                _ => Err(format!(
                    "$event{axis}: a drag has $event.x and $event.y (0 to 1 across the box)"
                )),
            };
        }
        let parts: Vec<&str> = path.split('.').collect();
        if path == "focused" {
            return match cx.cur_input {
                Some(k) => Ok((Sym::Focused(k), VarType::Bool)),
                None => Err("'focused' can only be used inside a box with v-model".into()),
            };
        }
        for a in cx.alias.iter().chain(cx.outer.as_ref()) {
            if a.index.as_deref() == Some(path) {
                return Ok((Sym::Index(a.list), VarType::F32));
            }
            if parts[0] == a.item {
                let l = &cx.lists[a.list];
                // `g.tasks.len`: how many items a nested list has.
                if let [_, sub, "len"] = parts[..] {
                    if l.subs.iter().any(|x| x.0 == sub) {
                        return Ok((
                            Sym::Item {
                                list: a.list,
                                field: format!("{sub}.len"),
                                ty: VarType::F32,
                                access: Access::Num,
                                call: true,
                            },
                            VarType::F32,
                        ));
                    }
                }
                let [_, member] = parts[..] else {
                    let names: Vec<&str> = l.members.iter().map(|m| m.name.as_str()).collect();
                    return Err(format!(
                        "'{path}' is an item; use one of its fields: {}",
                        names.join(", ")
                    ));
                };
                let m = l.members.iter().find(|m| m.name == member).ok_or_else(|| {
                    let names: Vec<&str> = l.members.iter().map(|m| m.name.as_str()).collect();
                    let subs = if l.subs.iter().any(|x| x.0 == member) {
                        format!("; '{member}' is a list: repeat it with v-for=\"x in {path}\", or count it with {path}.len")
                    } else {
                        String::new()
                    };
                    format!(
                        "'{}' items have no field or getter '{member}'; they have: {}{subs}",
                        l.name,
                        names.join(", ")
                    )
                })?;
                return Ok((
                    Sym::Item {
                        list: a.list,
                        field: m.name.clone(),
                        ty: m.ty,
                        access: m.access,
                        call: m.call,
                    },
                    m.ty,
                ));
            }
        }
        let full = cx.local(path);
        let path = full.as_str();
        let parts: Vec<&str> = path.split('.').collect();
        let Some(s) = cx.stores.iter().position(|s| s.name == parts[0]) else {
            let names: Vec<&str> = cx.stores.iter().map(|s| s.name.as_str()).collect();
            return Err(if names.is_empty() {
                format!("undefined name '{path}'; there are no stores (#[derive(rui::Store)] in an <rscript>)")
            } else {
                format!(
                    "undefined name '{path}'; the stores are: {}",
                    names.join(", ")
                )
            });
        };
        let store = &cx.stores[s];
        match parts[1..] {
            [] => Err(format!(
                "'{path}' is a store; use one of its fields, like {path}.<name>"
            )),
            [name] => {
                if let Some(i) = cx.vars.iter().position(|v| v.store == s && v.name == name) {
                    return Ok((Sym::Var(i), cx.vars[i].ty));
                }
                if let Some(g) = cx
                    .getters
                    .iter()
                    .position(|g| g.store == s && g.name == name)
                {
                    return Ok((Sym::Getter(g), cx.getters[g].ty));
                }
                if cx.lists.iter().any(|l| l.store == s && l.name == name) {
                    return Err(format!(
                        "'{path}' is a list; repeat over it with v-for=\"x in {path}\" or count it with {path}.len"
                    ));
                }
                Err(cx.no_member(s, name, &store.ty))
            }
            [name, "len"] => match cx.lists.iter().position(|l| l.store == s && l.name == name) {
                Some(l) => Ok((Sym::ListLen(l), VarType::F32)),
                None => Err(format!("store '{}' has no list '{name}'", store.name)),
            },
            _ => Err(format!(
                "'{path}': write store.field, store.getter or store.list.len"
            )),
        }
    }
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// Why store `s` has no usable `name`, with what it does have.
    fn no_member(&self, s: usize, name: &str, ty: &str) -> String {
        let store = &self.stores[s];
        if let Some(m) = self.methods[s].iter().find(|m| m.name == name) {
            return if !m.public {
                format!("{ty}::{name} is private; make it pub")
            } else if m.mutable == Some(true) {
                format!("{ty}::{name} is an action (it takes &mut self); call it with @click")
            } else {
                format!("{ty}::{name} can't be shown: a getter takes only &self and returns a number, bool, color or text")
            };
        }
        let mut have: Vec<String> = self
            .vars
            .iter()
            .filter(|v| v.store == s)
            .map(|v| v.name.clone())
            .chain(
                self.getters
                    .iter()
                    .filter(|g| g.store == s)
                    .map(|g| g.name.clone()),
            )
            .collect();
        have.sort();
        format!(
            "store '{}' ({ty}) has no pub field or getter '{name}'{}",
            store.name,
            if have.is_empty() {
                String::new()
            } else {
                format!("; it has: {}", have.join(", "))
            }
        )
    }

    fn doc_of(&self, node: XNode) -> usize {
        self.docs
            .iter()
            .position(|d| std::ptr::eq(d, node.document()))
            .unwrap_or(0)
    }

    /// True for a declaration of the built-in kit that the app replaces.
    fn overridden(&self, node: XNode, kind: &'static str, name: &str) -> bool {
        self.names[self.doc_of(node)].starts_with("rui:")
            && self.overrides.contains(&(kind, name.to_string()))
    }

    fn err(&self, node: XNode, message: impl Into<String>) -> Error {
        let message = message.into();
        let i = self.doc_of(node);
        // Inside a built-in component: point at where the app used it.
        if self.names[i].starts_with("rui:") {
            if let Some(f) = self
                .frames
                .iter()
                .rev()
                .find(|f| !self.names[self.doc_of(f.site)].starts_with("rui:"))
            {
                let j = self.doc_of(f.site);
                let pos = self.docs[j].text_pos_at(f.site.range().start);
                let (line, col) = place(pos.row, pos.col);
                return Error::Schema {
                    file: self.names[j].clone(),
                    line,
                    col,
                    message: format!(
                        "{message} (in <{}> from {})",
                        f.site.tag_name().name(),
                        self.names[i]
                    ),
                };
            }
        }
        let pos = self.docs[i].text_pos_at(node.range().start);
        let (line, col) = place(pos.row, pos.col);
        Error::Schema {
            file: self.names[i].clone(),
            line,
            col,
            message,
        }
    }

    fn rust_err(file: &str, line: usize, message: impl Into<String>) -> Error {
        Error::Schema {
            file: file.to_string(),
            line: line as u32,
            col: 1,
            message: message.into(),
        }
    }

    fn document(&mut self, order: &[usize], module_ok: bool) -> Result<Ui, Error> {
        let roots: Vec<XNode<'a, 'input>> =
            order.iter().map(|&i| self.docs[i].root_element()).collect();
        // The window: the main file's <template> (when checking a single
        // file, one with `props` is a component instead).
        let mut window = None;
        for (k, r) in roots.iter().enumerate() {
            let main = order[k] == 0;
            let mut templates = 0;
            for c in r.children().filter(XNode::is_element) {
                let tag = c.tag_name().name();
                let fix = match tag {
                    "ui" => Some("<ui> is gone: write the layout in <template title=\"...\" width=\"...\">, with <rscript>, <style> and <import> beside it, as in a Vue file"),
                    "module" => Some("<module> is gone: a file is just its sections, <import>, <rscript>, <style>, <component> and <template>"),
                    "tokens" | "styles" => Some("<tokens> and <styles> are now one <style> section: put <color>, <gradient>, <shadow> and <class> in it"),
                    "script" => Some("Rust goes in <rscript> ... </rscript>, or <rscript src=\"store.rs\"/>"),
                    "state" | "store" => Some("state lives in Rust now: write a struct with #[derive(rui::Store)] in an <rscript>"),
                    _ => None,
                };
                if let Some(m) = fix {
                    return Err(self.err(c, m));
                }
                if !DECL_TAGS.contains(&tag) {
                    return Err(self.err(
                        c,
                        format!("<{tag}> can't be at the top of a file; layout goes inside <template>. A file holds <import>, <rscript>, <style>, <component> and <template>"),
                    ));
                }
                if tag == "template" {
                    templates += 1;
                    if templates > 1 {
                        return Err(self.err(c, "a file has one <template>; put more parts in <component>s or other files"));
                    }
                    if main && !(module_ok && c.attribute("props").is_some()) {
                        window = Some(c);
                    }
                }
            }
            self.check_stray_text(*r)?;
        }
        if window.is_none() && !module_ok {
            return Err(self.err(
                roots[roots.len() - 1],
                "the app needs a <template> with its layout",
            ));
        }

        // Declarations first, so everything below can refer to anything in any order.
        let decls = |tag: &'static str| {
            roots
                .iter()
                .flat_map(move |r| r.children().filter(move |n| n.has_tag_name(tag)))
                .collect::<Vec<_>>()
        };
        for (k, r) in roots.iter().enumerate() {
            if self.names[order[k]].starts_with("rui:") {
                continue;
            }
            for d in r.children().filter(XNode::is_element) {
                match d.tag_name().name() {
                    "style" => {
                        for t in d.children().filter(XNode::is_element) {
                            let kind = if t.has_tag_name("class") {
                                "class"
                            } else {
                                "token"
                            };
                            if let Some(n) = t.attribute("name") {
                                self.overrides.insert((kind, n.to_string()));
                            }
                        }
                    }
                    "component" => {
                        if let Some(n) = d.attribute("name") {
                            self.overrides.insert(("component", n.to_string()));
                        }
                    }
                    "template" if Some(d) != window => {
                        self.overrides.insert(("component", self.file_component(d)));
                    }
                    _ => {}
                }
            }
        }
        for node in decls("style") {
            self.tokens(node)?;
        }
        self.scripts(&roots)?;
        for node in decls("style") {
            self.styles(node)?;
        }
        for node in decls("component") {
            self.component(node)?;
        }
        for node in decls("template") {
            if Some(node) != window {
                let name = self.file_component(node);
                self.component_def(node, name)?;
            }
        }

        let (title, width, height, min_width, min_height, resizable, background, focus_color);
        let mut nodes = Vec::new();
        if let Some(root) = window {
            self.check_attrs(root, UI_ATTRS)?;
            width = self.number_attr(root, "width")?.unwrap_or(900.0);
            height = self.number_attr(root, "height")?.unwrap_or(600.0);
            min_width = self.number_attr(root, "min-width")?.unwrap_or(320.0);
            min_height = self.number_attr(root, "min-height")?.unwrap_or(240.0);
            resizable = match root.attribute("resizable") {
                None | Some("true") => true,
                Some("false") => false,
                Some(v) => {
                    return Err(
                        self.err(root, format!("resizable must be true or false, not '{v}'"))
                    )
                }
            };
            title = root.attribute("title").unwrap_or("rui").to_string();
            background = match root.attribute("bg") {
                Some(v) => self.color(root, v)?,
                None => [0.059, 0.090, 0.165, 1.0],
            };
            focus_color = match root.attribute("focus-color") {
                Some(v) => self.color(root, v)?,
                None => [0.506, 0.549, 0.973, 1.0],
            };
            let flow = Flow {
                row: false,
                gap: 0.0,
                align: Align::Start,
            };
            nodes = self.children(root, None, flow)?;
            self.check_stray_text(root)?;
        } else {
            (title, width, height, min_width, min_height) = (String::new(), 0.0, 0.0, 0.0, 0.0);
            (resizable, background, focus_color) = (true, [0.0; 4], [0.0; 4]);
        }

        Ok(Ui {
            source_name: self.names[0].clone(),
            files: Vec::new(),
            title,
            width,
            height,
            min_width,
            min_height,
            background,
            resizable,
            focus_color,
            colors: self
                .color_order
                .iter()
                .map(|n| (n.clone(), self.colors[n]))
                .collect(),
            stores: std::mem::take(&mut self.stores),
            scripts: std::mem::take(&mut self.scripts),
            autofocus: self.autofocus,
            vars: std::mem::take(&mut self.vars),
            lists: std::mem::take(&mut self.lists),
            getters: std::mem::take(&mut self.getters),
            inputs: std::mem::take(&mut self.inputs),
            boxes: std::mem::take(&mut self.boxes),
            texts: std::mem::take(&mut self.texts),
            root: nodes,
            overlays: std::mem::take(&mut self.overlays),
            scrolls: std::mem::take(&mut self.scrolls),
        })
    }

    // ------------------------------------------------------------ scripts and stores

    /// Reads every `<rscript>`, then makes stores of its `#[derive(rui::Store)]` structs.
    fn scripts(&mut self, roots: &[XNode<'a, 'input>]) -> Result<(), Error> {
        let mut codes: Vec<(String, String, usize)> = Vec::new(); // code, file, first line
                                                                  // Scripts of components (file, first and last line, component): their
                                                                  // store is that component's own state, made once per use.
        let mut local: Vec<(String, usize, usize, String)> = Vec::new();
        for r in roots {
            let d = self.doc_of(*r);
            let file_component = (d != 0)
                .then(|| r.children().find(|n| n.has_tag_name("template")))
                .flatten()
                .map(|t| self.file_component(t));
            // In document order, as the preprocessor cut them out.
            for (k, node) in r
                .descendants()
                .filter(|n| n.has_tag_name("rscript"))
                .enumerate()
            {
                self.check_attrs(node, &["src"])?;
                let parent = node.parent().filter(|p| p.is_element());
                let component =
                    match parent {
                        Some(p) if p == *r => file_component.clone(),
                        Some(p) if p.has_tag_name("component") && p.parent() == Some(*r) => {
                            Some(p.attribute("name").unwrap_or_default().to_string())
                        }
                        _ => return Err(self.err(
                            node,
                            "<rscript> goes at the top of the file, or first inside a <component>",
                        )),
                    };
                let raw = self.raw_scripts[d].get(k).cloned();
                let body = raw.as_ref().map_or("", |r| r.code.as_str());
                match node.attribute("src") {
                    Some(src) => {
                        if !body.trim().is_empty() {
                            return Err(self.err(node, "an <rscript src=\"...\"> has no code of its own; put it in the file"));
                        }
                        let dir = self.paths[d]
                            .parent()
                            .map(Path::to_path_buf)
                            .unwrap_or_default();
                        let path = normalize(&dir.join(src));
                        let path = std::path::absolute(&path).unwrap_or(path);
                        let code = (self.load)(&path).map_err(|e| {
                            self.err(node, format!("cannot read '{}': {e}", path.display()))
                        })?;
                        if let Some(c) = &component {
                            local.push((path.display().to_string(), 0, usize::MAX, c.clone()));
                        }
                        codes.push((code, path.display().to_string(), 1));
                        self.scripts.push(Script::Linked(path.clone()));
                        self.linked.push(path);
                    }
                    None => {
                        let Some(raw) = raw else { continue };
                        if raw.code.trim().is_empty() {
                            continue;
                        }
                        // Pad so rustc's line numbers are the .rui file's.
                        let mut code = "\n".repeat(raw.line - 1);
                        code.push_str(&" ".repeat(raw.col - 1));
                        code.push_str(&raw.code);
                        code.push('\n');
                        let base: String = self.names[d]
                            .chars()
                            .map(|c| {
                                if c.is_ascii_alphanumeric() || c == '.' {
                                    c
                                } else {
                                    '_'
                                }
                            })
                            .collect();
                        let name = format!("{base}.{k}.rs");
                        if let Some(c) = &component {
                            let end = raw.line + raw.code.lines().count();
                            local.push((self.names[d].clone(), raw.line, end, c.clone()));
                        }
                        codes.push((code.clone(), self.names[d].clone(), 1));
                        self.scripts.push(Script::Inline { name, code });
                    }
                }
            }
        }
        let sources: Vec<rust::Source> = codes
            .iter()
            .map(|(code, file, line)| rust::Source {
                code,
                file,
                line: *line,
            })
            .collect();
        let structs = rust::read(&sources).map_err(|(file, line, col, msg)| Error::Schema {
            file,
            line: line as u32,
            col: col as u32,
            message: format!("Rust syntax: {msg}"),
        })?;
        self.stores_from(&structs, &local)
    }

    /// `<overlay v-if="ui.open" position="center" @close="ui.open = false">`:
    /// its one element is drawn above the page, placed against the window
    /// (or under its parent, for `position="anchor"`), over a backdrop that
    /// runs `@close` when clicked; Esc runs it too.
    fn overlay(&mut self, node: XNode<'a, 'input>, clip: Option<usize>) -> Result<(), Error> {
        for a in self.attrs(node) {
            let base = a.name.strip_prefix(':').unwrap_or(&a.name);
            let ok = [
                "v-if",
                "position",
                "backdrop",
                "@close",
                "auto-close",
                "hover",
                "key",
            ]
            .contains(&base);
            if !ok {
                return Err(self.err(node, format!("unknown attribute '{}' on <overlay>; it takes v-if, position, backdrop, @close, auto-close and hover", a.name)));
            }
        }
        if self.alias.is_some() {
            return Err(self.err(
                node,
                "an <overlay> can't be inside v-for; put it beside the list",
            ));
        }
        let place = match self.raw(node, "position").as_deref().unwrap_or("center") {
            "center" => Place::Center,
            "top" => Place::Top,
            "bottom" => Place::Bottom,
            "left" => Place::Left,
            "right" => Place::Right,
            "top-right" => Place::TopRight,
            "bottom-right" => Place::BottomRight,
            "anchor" => Place::Anchor,
            "anchor-top" => Place::AnchorTop,
            p => return Err(self.err(node, format!("position '{p}' is not one of center, top, bottom, left, right, top-right, bottom-right, anchor, anchor-top"))),
        };
        let anchored = matches!(place, Place::Anchor | Place::AnchorTop);
        let hover = self.has(node, "hover");
        if hover && (!anchored || self.has(node, "@close") || self.has(node, "auto-close")) {
            return Err(self.err(node, "a hover overlay (a tooltip) is placed at its parent, position=\"anchor\" or \"anchor-top\", and has no @close or auto-close"));
        }
        let anchor = if anchored {
            Some(clip.ok_or_else(|| self.err(node, "position=\"anchor\" places it under its parent, which must draw: put it inside a <box>"))?)
        } else {
            None
        };
        let show = if self.has(node, "v-if") {
            Some(self.cond(node, "v-if")?)
        } else {
            None
        };
        let close = match self.raw(node, "@close") {
            Some(src) => Some(self.action(node, "@close", &src)?),
            None => None,
        };
        let backdrop_color = match self.raw(node, "backdrop") {
            Some(v) => self.color(node, &v)?,
            None if anchored || matches!(place, Place::TopRight | Place::BottomRight) => [0.0; 4],
            None => [0.0, 0.0, 0.0, 0.55],
        };
        let mut kids = node.children().filter(XNode::is_element);
        let (Some(content), None) = (kids.next(), kids.next()) else {
            return Err(self.err(
                node,
                "an <overlay> holds exactly one element: what it shows",
            ));
        };
        let (b0, t0) = (self.boxes.len(), self.texts.len());
        self.boxes.push(GenBox {
            id: None,
            bg: (backdrop_color, backdrop_color),
            radius: 0.0,
            shadow: Shadow::default(),
            border: (0.0, [0.0; 4]),
            transition: 0.0,
            bind_bg: None,
            // Catches every click outside the content, so the page under it can't be used.
            interact: (!hover).then(|| Interact {
                hover_bg: None,
                press_bg: None,
                hover_shadow: None,
                hover_border: None,
                hover_scale: 1.0,
                press_scale: 1.0,
                hover_lift: 0.0,
                ripple: None,
                boxes: (b0, b0 + 1),
                texts: (t0, t0),
            }),
            action: close.clone(),
            drag: None,
            image: None,
            input: None,
            in_list: false,
            copy: false,
        });
        let auto = self.has(node, "auto-close");
        if auto {
            let Some(c) = &close else {
                return Err(self.err(node, "auto-close needs @close, to know how to close it"));
            };
            self.auto_close.push(c.clone());
        }
        let flow = Flow {
            row: false,
            gap: 0.0,
            align: Align::Start,
        };
        let r = self.node(content, Some(b0), flow);
        if auto {
            self.auto_close.pop();
        }
        let content = r?;
        self.overlays.push(Overlay {
            node: content,
            backdrop: b0,
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
            show,
            close,
            place,
            anchor,
            hover,
        });
        Ok(())
    }

    /// An `<icon>`'s content: the character of `name`, or for `:name` an
    /// expression whose every name is turned into its character here.
    fn icon_template(&self, node: XNode) -> Result<Vec<Segment>, Error> {
        let unknown = |n: &str| {
            let hint = utility::closest(n, crate::icons::ICONS.iter().map(|(n, _)| *n))
                .map(|c| format!("; did you mean '{c}'?"))
                .unwrap_or_default();
            self.err(node, format!("unknown icon '{n}'{hint}"))
        };
        let Some(src) = self.raw(node, "name") else {
            return Err(self.err(node, "<icon> needs name=\"...\", like name=\"search\""));
        };
        let Some(inner) = binding(&src) else {
            let c = crate::icons::get(src.trim()).ok_or_else(|| unknown(src.trim()))?;
            return Ok(vec![Segment::Lit(c.to_string())]);
        };
        let (e, _) = self.parse_expr(node, ":name", inner)?;
        fn map(e: Expr, get: &dyn Fn(&str) -> Result<char, String>) -> Result<Expr, String> {
            Ok(match e {
                Expr::Str(s) => Expr::Str(get(&s)?.to_string()),
                Expr::If(c, a, b) => Expr::If(c, Box::new(map(*a, get)?), Box::new(map(*b, get)?)),
                Expr::Match(x, arms, other) => Expr::Match(
                    x,
                    arms.into_iter()
                        .map(|(p, v)| Ok((p, map(v, get)?)))
                        .collect::<Result<_, String>>()?,
                    Box::new(map(*other, get)?),
                ),
                _ => return Err(
                    "an icon's :name picks between names written out, like on ? 'check' : 'close'"
                        .into(),
                ),
            })
        }
        let get = |n: &str| {
            crate::icons::get(n).ok_or_else(|| match unknown(n) {
                Error::Schema { message, .. } => message,
                e => e.to_string(),
            })
        };
        let e = map(e, &get).map_err(|m| self.err(node, m))?;
        Ok(vec![Segment::Expr {
            expr: e,
            ty: VarType::String,
            precision: None,
        }])
    }

    /// `<template #header>` -> `header`.
    fn slot_name(&self, node: XNode) -> Option<String> {
        node.attributes()
            .find_map(|a| a.name().strip_prefix(SLOT).map(str::to_string))
    }

    /// Makes the app's stores; a store in a component file is kept to be
    /// made once per use of the component.
    fn stores_from(
        &mut self,
        structs: &[rust::Struct],
        local: &[(String, usize, usize, String)],
    ) -> Result<(), Error> {
        self.structs = structs.to_vec();
        for st in structs {
            let rust::Kind::Store(name) = &st.kind else {
                continue;
            };
            let owner = local
                .iter()
                .find(|(f, a, b, _)| *f == st.file && (*a..=*b).contains(&st.line))
                .map(|l| l.3.clone());
            if let Some(d) = owner {
                if let Some(prev) = self.local_stores.get(&d) {
                    return Err(Self::rust_err(
                        &st.file,
                        st.line,
                        format!(
                        "a component has one store, its own state; {} is already this component's",
                        prev.name
                    ),
                    ));
                }
                self.check_store(st)?;
                self.local_stores.insert(d, st.clone());
                continue;
            }
            self.instantiate(st, name.clone(), None)?;
        }
        Ok(())
    }

    fn check_store(&self, st: &rust::Struct) -> Result<(), Error> {
        let fail = |m: String| Err(Self::rust_err(&st.file, st.line, m));
        if !st.public {
            return fail(format!("store {} must be pub", st.name));
        }
        if st.generic {
            return fail(format!("store {} can't be generic", st.name));
        }
        if ["UiState", "RuiPrev"].contains(&st.name.as_str()) {
            return fail(format!("{} is a name rui uses; rename the struct", st.name));
        }
        Ok(())
    }

    /// Adds a store named `name` of type `st`: a field of `UiState`, with
    /// its fields, lists and getters. Returns its index.
    fn instantiate(
        &mut self,
        st: &rust::Struct,
        name: String,
        rows: Option<(usize, usize)>,
    ) -> Result<usize, Error> {
        let fail = |m: String| Err(Self::rust_err(&st.file, st.line, m));
        self.check_store(st)?;
        if !valid_name(&name) || RESERVED.contains(&name.as_str()) {
            return fail(format!("store name '{name}' can't be used; rename the struct or add #[rui(name = \"...\")]"));
        }
        if self.stores.iter().any(|s| s.name == name) {
            return fail(format!("two stores are named '{name}'"));
        }
        let s = self.stores.len();
        let on_error = st.methods.iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        self.stores.push(Store {
            name: name.clone(),
            ty: st.name.clone(),
            whole: false,
            init: st
                .methods
                .iter()
                .find(|m| {
                    m.name == "init" && m.public && m.mutable == Some(true) && m.args.is_empty()
                })
                .map(|m| Call {
                    store: name.clone(),
                    name: "init".into(),
                    index: None,
                    nested: None,
                    outer: false,
                    row: false,
                    fallible: m.fallible,
                    on_error,
                }),
            rows,
        });
        self.methods.push(st.methods.clone());
        for f in st.fields.iter().filter(|f| f.public) {
            if let RustTy::List(item) = &f.ty {
                let members = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => item_members(it),
                    None => Vec::new(),
                };
                let max = f.max.unwrap_or(100);
                if !(1..=MAX_LIST).contains(&max) {
                    return fail(format!("max for '{}' must be 1 to {MAX_LIST}", f.name));
                }
                let subs = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => item_lists(it),
                    None => Vec::new(),
                };
                self.lists.push(ListDef {
                    name: f.name.clone(),
                    max,
                    store: s,
                    members,
                    subs,
                    parent: None,
                });
            } else if let Some((ty, access)) = var_type(&f.ty) {
                self.vars.push(Var {
                    name: f.name.clone(),
                    ty,
                    store: s,
                    access,
                    editable: f.ty == (RustTy::Text { owned: true }),
                });
            }
        }
        // Getters, with what they read: fields directly, or through other methods.
        let methods = &st.methods;
        for m in methods {
            let getter = m.public && m.mutable == Some(false) && m.args.is_empty();
            let Some((ty, access)) = m.ret.as_ref().and_then(var_type) else {
                continue;
            };
            if !getter || self.vars.iter().any(|v| v.store == s && v.name == m.name) {
                continue;
            }
            let mut deps: Vec<Dep> = Vec::new();
            let mut seen = HashSet::new();
            let mut todo = vec![m.name.clone()];
            while let Some(name) = todo.pop() {
                if !seen.insert(name.clone()) {
                    continue;
                }
                let Some(mm) = methods.iter().find(|x| x.name == name) else {
                    deps.push(Dep::Whole(s));
                    continue;
                };
                if mm.opaque {
                    deps.push(Dep::Whole(s));
                }
                for r in &mm.reads {
                    match r {
                        Read::Call(c) => todo.push(c.clone()),
                        Read::Field(f) => {
                            if let Some(v) =
                                self.vars.iter().position(|v| v.store == s && v.name == *f)
                            {
                                deps.push(Dep::Var(v));
                            } else if let Some(l) =
                                self.lists.iter().position(|l| l.store == s && l.name == *f)
                            {
                                deps.push(Dep::List(l));
                            } else {
                                deps.push(Dep::Whole(s));
                            }
                        }
                    }
                }
            }
            if deps.contains(&Dep::Whole(s)) {
                self.stores[s].whole = true;
            }
            deps.sort_by_key(|d| format!("{d:?}"));
            deps.dedup();
            self.getters.push(Getter {
                name: m.name.clone(),
                store: s,
                ty,
                access,
                deps,
            });
        }
        Ok(s)
    }

    /// An expression written in the current component, to be read in
    /// another (a prop, or an attribute falling through to a child's root):
    /// its own members get the instance's name in front (`!open` ->
    /// `!dropdown_1.open`), so they still mean this instance.
    fn localize(&self, src: &str) -> String {
        let Some(s) = self.frames.last().and_then(|f| f.local) else {
            return src.to_string();
        };
        let st = &self.stores[s].name;
        let mut members: HashMap<String, Prop> = HashMap::new();
        let names = self
            .vars
            .iter()
            .filter(|v| v.store == s)
            .map(|v| v.name.clone())
            .chain(
                self.lists
                    .iter()
                    .filter(|l| l.store == s)
                    .map(|l| l.name.clone()),
            )
            .chain(self.methods[s].iter().map(|m| m.name.clone()));
        for n in names {
            members.insert(
                n.clone(),
                Prop {
                    expr: format!("{st}.{n}"),
                    text: None,
                },
            );
        }
        subst_words(src, &members, true)
    }

    /// Inside a component with its own state: `path` with the instance's
    /// name in front when it starts with one of its members (`on` ->
    /// `toggle_1.on`), as `this` works in Vue.
    fn local(&self, path: &str) -> String {
        let here = match self.frames.last() {
            Some(f) => f.local,
            None => self.root_local,
        };
        let Some(s) = here else {
            return path.to_string();
        };
        let head = path.split(['.', '(']).next().unwrap_or("").trim();
        let st = &self.stores[s];
        let member = self.vars.iter().any(|v| v.store == s && v.name == head)
            || self.lists.iter().any(|l| l.store == s && l.name == head)
            || self.methods[s].iter().any(|m| m.name == head);
        if member {
            format!("{}.{}", st.name, path.trim())
        } else {
            path.to_string()
        }
    }

    /// The `<color>`, `<gradient>` and `<shadow>` tokens of a `<style>`.
    fn tokens(&mut self, node: XNode) -> Result<(), Error> {
        self.check_attrs(node, &[])?;
        self.check_stray_text(node)?;
        for t in node.children().filter(XNode::is_element) {
            let tag = t.tag_name().name();
            if tag == "class" {
                continue;
            }
            let name = self.required(t, "name")?;
            if !is_token_name(&name) {
                return Err(self.err(
                    t,
                    format!("token name '{name}' must start with a letter and use only letters, digits, - and _"),
                ));
            }
            if self.overridden(t, "token", &name) {
                continue;
            }
            if self.colors.contains_key(&name)
                || self.grads.contains_key(&name)
                || self.shadows.contains_key(&name)
            {
                return Err(self.err(t, format!("token '${name}' is declared twice")));
            }
            match tag {
                "color" => {
                    self.check_attrs(t, &["name", "value"])?;
                    let c = self.hex(t, &self.required(t, "value")?)?;
                    if self
                        .color_order
                        .iter()
                        .any(|n| const_name(n) == const_name(&name))
                    {
                        return Err(self.err(
                            t,
                            format!(
                                "color '${name}' clashes with another color's Rust name colors::{}",
                                const_name(&name)
                            ),
                        ));
                    }
                    self.colors.insert(name.clone(), c);
                    self.color_order.push(name);
                }
                "gradient" => {
                    self.check_attrs(t, &["name", "from", "to"])?;
                    let from = self.color(t, &self.required(t, "from")?)?;
                    let to = self.color(t, &self.required(t, "to")?)?;
                    self.grads.insert(name, (from, to));
                }
                "shadow" => {
                    self.check_attrs(t, &["name", "x", "y", "blur", "color"])?;
                    let shadow = Shadow {
                        x: self.number_attr(t, "x")?.unwrap_or(0.0),
                        y: self.number_attr(t, "y")?.unwrap_or(0.0),
                        blur: self.number_attr(t, "blur")?.unwrap_or(0.0),
                        color: match t.attribute("color") {
                            Some(c) => self.color(t, c)?,
                            None => [0.0, 0.0, 0.0, 0.4],
                        },
                    };
                    self.shadows.insert(name, shadow);
                }
                other => {
                    return Err(self.err(
                        t,
                        format!(
                        "<style> holds <color>, <gradient>, <shadow> and <class>, found <{other}>"
                    ),
                    ))
                }
            }
        }
        Ok(())
    }

    /// The `<class>`es of a `<style>`.
    fn styles(&mut self, node: XNode) -> Result<(), Error> {
        for c in node.children().filter(XNode::is_element) {
            if c.tag_name().name() != "class" {
                continue;
            }
            for a in c.attributes() {
                let n = a.name();
                if n.starts_with([EVENT, BIND]) {
                    return Err(self.err(
                        c,
                        "a <class> is static: it can't bind (:) or handle events (@)",
                    ));
                }
                if n != "name"
                    && n != "apply"
                    && !STYLE_ATTRS.contains(&n)
                    && !TEXT_STYLE_ATTRS.contains(&n)
                {
                    return Err(self.err(c, format!("unknown attribute '{n}' on <class>")));
                }
            }
            let name = self.required(c, "name")?;
            if self.overridden(c, "class", &name) {
                continue;
            }
            if self.classes.contains_key(&name) {
                return Err(self.err(c, format!("class '{name}' is declared twice")));
            }
            // `apply="p-4 rounded-xl"`: utilities first, its own attributes win.
            let mut attrs = match c.attribute("apply") {
                Some(list) => {
                    let names: Vec<String> = list.split_whitespace().map(str::to_string).collect();
                    if let Some(n) = names.iter().find(|n| self.classes.contains_key(*n)) {
                        return Err(self.err(c, format!("apply takes utilities; '{n}' is a class")));
                    }
                    self.expand_classes(&names).map_err(|m| self.err(c, m))?.0
                }
                None => HashMap::new(),
            };
            for a in c
                .attributes()
                .filter(|a| a.name() != "name" && a.name() != "apply")
            {
                attrs.insert(a.name().to_string(), a.value().to_string());
            }
            self.classes.insert(name, attrs);
        }
        Ok(())
    }

    /// `<component name="stat" props="label value tone=$accent">`: one root
    /// element. Inside, props are used by name: `{{ label }}`, `:bg="tone"`.
    fn component(&mut self, node: XNode<'a, 'input>) -> Result<(), Error> {
        self.check_attrs(node, &["name", "props", "emits"])?;
        let name = self.required(node, "name")?;
        self.component_def(node, name)
    }

    /// The component an imported file's `<template>` defines: the file's
    /// name, so `components/process-row.rui` gives `<process-row>`.
    fn file_component(&self, node: XNode) -> String {
        let path = &self.paths[self.doc_of(node)];
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// A component from `node` (a `<component>` or a file's `<template>`):
    /// its `props` and its one root element.
    fn component_def(&mut self, node: XNode<'a, 'input>, name: String) -> Result<(), Error> {
        if node.has_tag_name("template") {
            self.check_attrs(node, &["props", "emits"])?;
        }
        self.check_stray_text(node)?;
        let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
        if !ok {
            return Err(self.err(
                node,
                format!(
                    "component name '{name}' must be lowercase: a-z, 0-9, - and _{}",
                    if node.has_tag_name("template") {
                        " (it is the file's name)"
                    } else {
                        ""
                    }
                ),
            ));
        }
        if self.overridden(node, "component", &name) {
            return Ok(());
        }
        if BUILTIN_TAGS.contains(&name.as_str()) || ["state", "store"].contains(&name.as_str()) {
            return Err(self.err(
                node,
                format!("<{name}> is a built-in element; pick another component name"),
            ));
        }
        if self.components.contains_key(&name) {
            return Err(self.err(node, format!("component '{name}' is declared twice")));
        }
        let mut props: Vec<(String, Option<String>)> = Vec::new();
        for p in node.attribute("props").unwrap_or("").split_whitespace() {
            let (n, d) = match p.split_once('=') {
                Some((n, d)) => (n, Some(d.to_string())),
                None => (p, None),
            };
            let n = n.replace('-', "_");
            if props.iter().any(|(x, _)| *x == n) {
                return Err(self.err(node, format!("prop '{n}' is listed twice")));
            }
            self.check_rust_name(node, &n, "prop")?;
            props.push((n, d));
        }
        let mut kids = node
            .children()
            .filter(|k| k.is_element() && !k.has_tag_name("rscript"));
        let (Some(root), None) = (kids.next(), kids.next()) else {
            return Err(self.err(
                node,
                format!("component '{name}' holds exactly one element: its root"),
            ));
        };
        // The old `{@prop}` spelling: say what to write now.
        for d in root.descendants() {
            let texts = d
                .attributes()
                .map(|a| a.value())
                .chain(d.is_text().then(|| d.text()).flatten());
            for t in texts {
                if t.contains("{@") || (t.contains('@') && t.contains('{') && !d.is_text()) {
                    let at = if d.is_text() {
                        d.parent().unwrap_or(d)
                    } else {
                        d
                    };
                    return Err(self.err(at, "props are used by name now: {{ label }} in text, :bg=\"tone\" in attributes"));
                }
            }
        }
        let mut emits = Vec::new();
        for e in node.attribute("emits").unwrap_or("").split_whitespace() {
            if !e
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                return Err(self.err(
                    node,
                    format!("event name '{e}' must be lowercase: a-z, 0-9 and -"),
                ));
            }
            if ["click", "submit", "change"].contains(&e) {
                return Err(self.err(
                    node,
                    format!(
                        "'{e}' is a built-in event; @{e} at the use site already goes on the root"
                    ),
                ));
            }
            emits.push(e.to_string());
        }
        self.components
            .insert(name, ComponentDef { root, props, emits });
        Ok(())
    }

    // ------------------------------------------------------------ tree

    /// The layout children of `node`, with components expanded, `<slot/>`
    /// replaced by the use site's children and `v-if` chains joined up.
    fn children(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Vec<Node>, Error> {
        let mut out = Vec::new();
        // In a v-if chain: that none of its conditions so far held.
        let mut chain: Option<Expr> = None;
        for c in node.children().filter(XNode::is_element) {
            let tag = c.tag_name().name();
            if tag == "template" && self.slot_name(c).is_some() {
                if !self.components.contains_key(node.tag_name().name()) {
                    return Err(self.err(c, "<template #name> fills a named <slot> of a component; put it directly inside that component's tag"));
                }
                continue; // used by the component's <slot name="...">
            }
            if DECL_TAGS.contains(&tag) {
                return Err(self.err(c, format!("<{tag}> is a section: it belongs at the top of the file, not inside the layout")));
            }
            if tag == "overlay" {
                self.overlay(c, clip)?;
                chain = None;
                continue;
            }
            if tag == "slot" {
                self.check_attrs(c, &["name"])?;
                let Some(site) = self.frames.last().map(|f| f.site) else {
                    return Err(self.err(c, "<slot/> can only be used inside a <component>"));
                };
                // What the use site gives: the <template #name>, or for the
                // default slot its other children.
                let given = match c.attribute("name").filter(|n| *n != "default") {
                    Some(name) => site.children().find(|k| {
                        k.has_tag_name("template") && self.slot_name(*k).as_deref() == Some(name)
                    }),
                    None => site
                        .children()
                        .find(|k| {
                            k.has_tag_name("template")
                                && self.slot_name(*k).as_deref() == Some("default")
                        })
                        .or_else(|| {
                            site.children()
                                .any(|k| {
                                    k.is_element()
                                        && !(k.has_tag_name("template")
                                            && self.slot_name(k).is_some())
                                })
                                .then_some(site)
                        }),
                };
                let r = match given {
                    Some(from) => {
                        let frame = self.frames.pop().expect("in a component");
                        let r = self.children(from, clip, flow);
                        self.frames.push(frame);
                        r
                    }
                    // Nothing given: the slot's own children are the fallback, as in Vue.
                    None => self.children(c, clip, flow),
                };
                out.extend(r?);
                chain = None;
                continue;
            }
            let has = |k: &str| self.has(c, k);
            let mut show = if has("v-for") {
                if has("v-else-if") || has("v-else") {
                    return Err(self.err(
                        c,
                        "v-else and v-else-if can't be on an element with v-for; wrap it",
                    ));
                }
                chain = None;
                None // a v-if here is per item: see `list_node`
            } else if has("v-if") {
                let cond = self.cond(c, "v-if")?;
                chain = Some(not(cond.clone()));
                Some(cond)
            } else if has("v-else-if") {
                let Some(prev) = chain.take() else {
                    return Err(self.err(
                        c,
                        "v-else-if must come right after an element with v-if or v-else-if",
                    ));
                };
                let cond = self.cond(c, "v-else-if")?;
                chain = Some(and(prev.clone(), not(cond.clone())));
                Some(and(prev, cond))
            } else if has("v-else") {
                let Some(prev) = chain.take() else {
                    return Err(self.err(
                        c,
                        "v-else must come right after an element with v-if or v-else-if",
                    ));
                };
                if self.raw(c, "v-else").is_some_and(|v| !v.trim().is_empty()) {
                    return Err(self.err(c, "v-else takes no value; use v-else-if=\"...\""));
                }
                Some(prev)
            } else {
                chain = None;
                None
            };
            if has("v-show") && !has("v-for") {
                let s = self.cond(c, "v-show")?;
                show = Some(match show {
                    Some(x) => and(x, s),
                    None => s,
                });
            }
            // Known at build time: drop what never shows, keep what always does.
            match show.as_ref().and_then(Expr::fold) {
                Some(Expr::Bool(false)) => continue,
                Some(Expr::Bool(true)) => show = None,
                _ => {}
            }
            let mut n = self.node(c, clip, flow)?;
            if let Some(s) = show {
                n.show = Some(match n.show.take() {
                    Some(inner) => and(s, inner),
                    None => s,
                });
            }
            out.push(n);
        }
        Ok(out)
    }

    /// A `v-if` / `v-show` / `v-else-if` condition.
    fn cond(&self, node: XNode, key: &str) -> Result<Expr, Error> {
        let src = self.raw(node, key).unwrap_or_default();
        if src.trim().is_empty() {
            return Err(self.err(
                node,
                format!("{key} needs a condition, like {key}=\"notes.all.len > 0\""),
            ));
        }
        self.expr_src(node, key, &src, VarType::Bool)
    }

    fn node(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        if self.has(node, "v-for") && self.for_node != Some(node) {
            return self.list_node(node, clip, flow);
        }
        if self.has(node, "virtual") && !self.has(node, "v-for") {
            return Err(self.err(node, "virtual goes on an element with v-for"));
        }
        match node.tag_name().name() {
            "row" | "col" | "box" | "text" | "icon" | "img" | "scroll" => self.element(node, clip),
            "overlay" => {
                // A component whose root is an overlay: nothing in the page.
                self.overlay(node, clip)?;
                let (b, t) = (self.boxes.len(), self.texts.len());
                Ok(Node {
                    kind: NodeKind::Container(Container {
                        row: false,
                        wrap: false,
                        gap: 0.0,
                        justify: Justify::Start,
                        align: Align::Start,
                        padding: Edges::default(),
                        box_index: None,
                        children: Vec::new(),
                    }),
                    margin: Edges::default(),
                    width: Width::Px(0.0),
                    height: Height::Px(0.0),
                    min_width: 0.0,
                    max_width: None,
                    min_height: 0.0,
                    show: None,
                    hidden: true,
                    alts: Vec::new(),
                    boxes: (b, b),
                    texts: (t, t),
                })
            }
            "list" if !self.components.contains_key("list") => Err(self.err(node, "<list> is gone: put v-for on the element to repeat, like <row v-for=\"p in table.procs\">")),
            _ => self.use_component(node, clip, flow),
        }
    }

    /// `<stat label="CPU" :value="sys.cpu" @click="sys.reset">children</stat>`
    fn use_component(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        let tag = node.tag_name().name();
        let Some(def) = self.components.get(tag) else {
            let hint = if DECL_TAGS.contains(&tag) || BUILTIN_TAGS.contains(&tag) {
                format!("<{tag}> cannot be used here")
            } else {
                format!("unknown element <{tag}>; expected row, col, box, text or a <component>")
            };
            return Err(self.err(node, hint));
        };
        let (root, declared, emits) = (def.root, def.props.clone(), def.emits.clone());
        let mut events = HashMap::new();
        if self.frames.len() >= MAX_DEPTH {
            return Err(self.err(
                node,
                format!(
                    "component '{tag}' is nested more than {MAX_DEPTH} deep; does it use itself?"
                ),
            ));
        }
        let mut props = HashMap::new();
        let mut fallthrough = Vec::new();
        for a in self.attrs(node) {
            let base = a.name.strip_prefix(':').unwrap_or(&a.name);
            if [
                "v-if",
                "v-else-if",
                "v-else",
                "v-show",
                "v-for",
                "virtual",
                "key",
            ]
            .contains(&base)
            {
                continue; // the use site's own
            }
            if let Some(ev) = a
                .name
                .strip_prefix('@')
                .filter(|e| emits.iter().any(|x| x == e))
            {
                // Parsed here, where its names mean what the use site means.
                let value = if a.outer {
                    a.value.clone()
                } else {
                    self.sub(&a.value)
                };
                let act = self.action(node, &a.name, &value)?;
                events.insert(ev.to_string(), act);
                continue;
            }
            let prop = if base == "v-model" {
                "model".to_string()
            } else {
                base.replace('-', "_")
            };
            if !declared.iter().any(|(p, _)| *p == prop) {
                // Not a prop: it goes on the component's root element, as in Vue.
                if !is_element_attr(base) {
                    let list: Vec<&str> = declared.iter().map(|(p, _)| p.as_str()).collect();
                    return Err(self.err(
                        node,
                        format!(
                            "component '{tag}' has no prop '{base}'; its props are: {}",
                            if list.is_empty() {
                                "(none)".into()
                            } else {
                                list.join(", ")
                            }
                        ),
                    ));
                }
                let dynamic = a.name.starts_with([':', '@']) || a.name.starts_with("v-");
                if !dynamic && !a.outer {
                    self.check_static(node, &a)?;
                }
                let value = if dynamic && !a.outer {
                    self.localize(&self.sub(&a.value))
                } else {
                    a.value.clone()
                };
                let action = match (&a.action, a.name.starts_with('@')) {
                    (Some(act), _) => Some(act.clone()),
                    (None, true) => Some(self.action(node, &a.name, &value)?),
                    (None, false) => None,
                };
                fallthrough.push(Attr {
                    name: a.name.clone(),
                    value,
                    outer: true,
                    action,
                });
                continue;
            }
            let p = if a.name.starts_with(':') || base == "v-model" {
                let expr = if a.outer {
                    a.value.clone()
                } else {
                    self.localize(&self.sub(&a.value))
                };
                Prop { expr, text: None }
            } else {
                self.check_static(node, &a)?;
                let default = declared
                    .iter()
                    .find(|(p, _)| *p == prop)
                    .and_then(|(_, d)| d.as_deref());
                let v = a.value.trim();
                if v.is_empty() && matches!(default, Some("true" | "false")) {
                    // A bare flag, as in Quasar: <btn flat/>.
                    literal_prop("true")
                } else if COLOR_PROPS.contains(&prop.as_str()) && self.colors.contains_key(v) {
                    // color="primary": the token, without the $.
                    literal_prop(&format!("${v}"))
                } else {
                    literal_prop(&a.value)
                }
            };
            props.insert(prop, p);
        }
        for (p, d) in &declared {
            if !props.contains_key(p) {
                match d {
                    Some(d) => {
                        props.insert(p.clone(), literal_prop(d));
                    }
                    None => {
                        let how = if p == "model" {
                            "v-model=\"store.field\"".to_string()
                        } else {
                            format!("{p}=\"...\" or :{p}=\"...\"")
                        };
                        return Err(self.err(node, format!("component '{tag}' needs {how}")));
                    }
                }
            }
        }
        let local = match self.local_stores.get(tag).cloned() {
            None => None,
            Some(st) => {
                // Inside v-for: one copy of the state per row slot.
                let rows = match &self.alias {
                    None => None,
                    Some(a) => {
                        if self.for_node.is_some_and(|n| self.has(n, "virtual")) {
                            return Err(self.err(node, format!("<{tag}> has its own state, so it can't be in a virtual list's rows (they show different items as you scroll); keep the state in the item")));
                        }
                        if st
                            .fields
                            .iter()
                            .any(|f| f.public && matches!(f.ty, RustTy::List(_)))
                        {
                            return Err(self.err(node, format!("<{tag}> has a list in its state, so v-for can't repeat it yet; keep the list in the item")));
                        }
                        let l = &self.lists[a.list];
                        let count = l.max * l.parent.map_or(1, |p| self.lists[p].max);
                        Some((a.list, count))
                    }
                };
                // Named by its id, so Rust can reach it (`ui.wifi`); else <tag>_<n>.
                let name = match node.attribute("id") {
                    Some(id) => id.to_string(),
                    None => {
                        let base = tag.replace('-', "_");
                        let n = self.instances.entry(base.clone()).or_insert(0);
                        *n += 1;
                        format!("{base}_{n}")
                    }
                };
                if self.stores.iter().any(|s| s.name == name) {
                    return Err(self.err(
                        node,
                        format!("'{name}' is already a store; give this <{tag}> another id"),
                    ));
                }
                for (p, _) in &declared {
                    if st.fields.iter().any(|f| f.name == *p)
                        || st.methods.iter().any(|m| m.name == *p)
                    {
                        return Err(self.err(node, format!("component '{tag}': prop '{p}' has the name of a member of {}; rename one", st.name)));
                    }
                }
                Some(self.instantiate(&st, name, rows).map_err(|e| match e {
                    Error::Schema { message, .. } => self.err(node, message),
                    e => e,
                })?)
            }
        };
        self.frames.push(Frame {
            props,
            site: node,
            root,
            fallthrough,
            local,
            emits,
            events,
        });
        let r = self.node(root, clip, flow).and_then(|mut n| {
            // The root's own v-if / v-show, with this use's props.
            for key in ["v-if", "v-show"] {
                if root.attribute(key).is_none() {
                    continue;
                }
                let c = self.cond(root, key)?;
                if c.fold() == Some(Expr::Bool(true)) {
                    continue;
                }
                n.show = Some(match n.show.take() {
                    Some(inner) => and(c, inner),
                    None => c,
                });
            }
            if root.attribute("v-else").is_some() || root.attribute("v-else-if").is_some() {
                return Err(self.err(root, "a component's root can't have v-else; use v-if"));
            }
            Ok(n)
        });
        self.frames.pop();
        r
    }

    fn element(&mut self, node: XNode<'a, 'input>, clip: Option<usize>) -> Result<Node, Error> {
        let tag = node.tag_name().name();
        let boxes_start = self.boxes.len();
        let texts_start = self.texts.len();
        if tag == "text" || tag == "icon" {
            let index = self.text(node, clip)?;
            let mut n = Node {
                kind: NodeKind::Text(index),
                margin: Edges::default(),
                width: Width::Auto,
                height: Height::Auto,
                min_width: 0.0,
                max_width: None,
                min_height: 0.0,
                show: None,
                hidden: self.hidden(node),
                alts: Vec::new(),
                boxes: (boxes_start, boxes_start),
                texts: (index, index + 1),
            };
            // `md:hidden`, `md:block`: only visibility changes by window width.
            let base = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
            for bp in self.breakpoints(node) {
                self.bp.set(bp);
                let here = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
                let hidden = self.hidden(node);
                self.bp.set(0.0);
                if let Some(k) = ["size", "color", "weight"]
                    .iter()
                    .find(|k| here.get(**k) != base.get(**k))
                {
                    return Err(self.err(
                        node,
                        format!(
                            "<text> {k} can't change with window width; only hidden / block can"
                        ),
                    ));
                }
                let mut alt = n.clone();
                alt.hidden = hidden;
                alt.alts.clear();
                n.alts.push((bp, alt));
            }
            return Ok(n);
        }
        let mut allowed = ELEMENT_ATTRS.to_vec();
        allowed.extend_from_slice(STYLE_ATTRS);
        allowed.extend_from_slice(INPUT_ATTRS);
        allowed.extend(["@click", "@drag", "key"]);
        if tag == "img" {
            allowed.extend(["src", "fit", "alt"]);
        }
        self.check_attrs(node, &allowed)?;
        if tag == "img" {
            if let Some(c) = node.children().find(XNode::is_element) {
                return Err(self.err(c, "<img> holds nothing; put it next to other elements"));
            }
        }
        let mut style = STYLE_ATTRS.to_vec();
        style.extend(["hidden", "dir"]);
        self.check_class(node, &style)?;
        self.check_stray_text(node)?;
        let id = self.id(node)?;
        let base = self.layout(node)?;
        let (row, gap, align) = (base.row, base.gap, base.align);

        let bg = self.attr(node, "bg");
        let shadow = self.attr(node, "shadow");
        let border = self.attr(node, "border");
        let action = match self.raw(node, "@click") {
            Some(a) => Some(self.event(node, "@click", &a)?),
            None => None,
        };
        let drag = match self.raw(node, "@drag") {
            Some(a) => Some(self.event(node, "@drag", &a)?),
            None => None,
        };
        let input = self.input(node, id.as_deref(), action.is_some())?;
        let (image, natural) = if tag == "img" {
            let (i, n) = self.img(node)?;
            (Some(i), n)
        } else {
            (None, None)
        };
        let outer_input = self.cur_input;
        if input.is_some() {
            self.cur_input = input;
        }
        let interactive = input.is_some()
            || INTERACTION_ATTRS
                .iter()
                .any(|a| self.attr(node, a).is_some());
        let scroll = if tag == "scroll" {
            if self.in_scroll {
                return Err(self.err(node, "a <scroll> can't be inside another one yet"));
            }
            if self.alias.is_some() {
                return Err(self.err(node, "a <scroll> can't be inside v-for"));
            }
            Some(self.scrolls.len())
        } else {
            None
        };
        let draws = tag == "box"
            || scroll.is_some()
            || image.is_some()
            || bg.is_some()
            || shadow.is_some()
            || border.is_some()
            || id.is_some()
            || interactive;

        let mut box_index = None;
        if draws {
            let (fill, bind_bg) = match &bg {
                Some(v) => match binding(v) {
                    Some(_) => (
                        Fill::Solid([0.0; 4]),
                        Some(self.expr_of(node, "bg", v, VarType::Color)?),
                    ),
                    None => (self.fill(node, v)?, None),
                },
                None => (Fill::Solid([0.0; 4]), None),
            };
            let transition = match self.attr_number(node, "transition")? {
                Some(ms) => ms / 1000.0,
                None if interactive => DEFAULT_TRANSITION_MS / 1000.0,
                None => 0.0,
            };
            let interact = if interactive {
                Some(self.interact(node, id.is_some() || action.is_some() || input.is_some())?)
            } else {
                None
            };
            box_index = Some(self.boxes.len());
            self.boxes.push(GenBox {
                id,
                bg: fill_pair(fill),
                radius: self.attr_number(node, "radius")?.unwrap_or(0.0),
                shadow: match &shadow {
                    Some(v) => self.shadow(node, v)?,
                    None => Shadow::default(),
                },
                border: match &border {
                    Some(v) => self.border(node, v)?,
                    None => (0.0, [0.0; 4]),
                },
                transition,
                bind_bg,
                interact,
                action,
                drag,
                image,
                input: input.map(|k| (k, self.inputs[k].id.clone())),
                in_list: false,
                copy: false,
            });
        } else if let Some(attr) = ["radius", "transition"]
            .into_iter()
            .find(|a| self.attr(node, a).is_some())
        {
            return Err(self.err(node, format!("{attr} only applies to elements that draw: a <box>, or one with bg, shadow, border or id")));
        }

        let child_clip = box_index.or(clip);
        if scroll.is_some() {
            // Reserved now so areas are numbered in document order.
            self.scrolls.push(ScrollArea {
                index: box_index.unwrap_or(0),
                boxes: (0, 0),
                texts: (0, 0),
            });
        }
        let outer_scroll = self.in_scroll;
        self.in_scroll |= scroll.is_some();
        let children = self.children(node, child_clip, Flow { row, gap, align });
        self.in_scroll = outer_scroll;
        let children = children?;
        if let (Some(k), Some(b)) = (scroll, box_index) {
            self.scrolls[k].boxes = (b + 1, self.boxes.len());
            self.scrolls[k].texts = (texts_start, self.texts.len());
        }
        self.cur_input = outer_input;
        if let Some(k) = input {
            // The caret goes on the first label inside that shows the value.
            let var = self.inputs[k].var;
            self.inputs[k].label = (texts_start..self.texts.len()).find(|&t| {
                self.texts[t].template.iter().any(|s| match s {
                    Segment::Expr { expr, .. } => mentions(expr, var),
                    _ => false,
                })
            });
        }

        let boxes = (boxes_start, self.boxes.len());
        let texts = (texts_start, self.texts.len());
        if let Some(i) = box_index {
            if let Some(it) = &mut self.boxes[i].interact {
                it.boxes = boxes;
                it.texts = texts;
            }
        }

        let has_list = children.iter().any(|c| matches!(c.kind, NodeKind::List(_)));
        let mut n = base.node(box_index, children, boxes, texts);
        if scroll.is_some() && matches!(n.height, Height::Auto) {
            return Err(self.err(
                node,
                "a <scroll> needs a height, like class=\"h-80\" or h-full; its content scrolls inside it",
            ));
        }
        if tag == "img" {
            size_image(&mut n, natural);
            if matches!(n.width, Width::Auto) || matches!(n.height, Height::Auto) {
                return Err(self.err(
                    node,
                    "an <img> with :src needs a size, like class=\"w-16 h-16\" (its picture's size is only known when it loads)",
                ));
            }
        }
        // `md:` variants: the same element laid out again at each breakpoint.
        for bp in self.breakpoints(node) {
            self.bp.set(bp);
            let alt = self.layout(node);
            self.bp.set(0.0);
            let alt = alt?;
            if has_list && (alt.row, alt.gap, alt.align) != (row, gap, align) {
                return Err(self.err(node, "a v-for list here lays out like this element's base direction, gap and align, which md: can't change; wrap the v-for in its own <row> or <col>"));
            }
            let mut alt = alt.node(box_index, Vec::new(), boxes, texts);
            if tag == "img" {
                size_image(&mut alt, natural);
            }
            n.alts.push((bp, alt));
        }
        Ok(n)
    }

    /// An `<img>`'s `src` (a file next to the .rui, embedded; or `:src`, a
    /// path read when shown) and `fit`, and for a file its pixel size.
    fn img(&mut self, node: XNode) -> Result<(Img, Option<(f32, f32)>), Error> {
        let fit = match self.attr(node, "fit").as_deref() {
            None | Some("cover") => 0,
            Some("contain") => 1,
            Some("fill") => 2,
            Some(v) => {
                return Err(self.err(node, format!("fit is cover, contain or fill, not '{v}'")))
            }
        };
        let Some(src) = self.raw(node, "src") else {
            return Err(self.err(
                node,
                "<img> needs src=\"file.png\" (or :src for a path in state)",
            ));
        };
        if binding(&src).is_some() {
            let e = self.expr_of(node, "src", &src, VarType::String)?;
            return Ok((
                Img {
                    src: ImgSrc::Expr(e),
                    fit,
                },
                None,
            ));
        }
        let d = self.doc_of(node);
        if self.names[d].starts_with("rui:") {
            return Err(self.err(node, "a built-in component can't embed a file; pass :src"));
        }
        let dir = self.paths[d]
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let path = normalize(&dir.join(src.trim()));
        let path = std::path::absolute(&path).unwrap_or(path);
        let bytes = std::fs::read(&path)
            .map_err(|e| self.err(node, format!("cannot read '{}': {e}", path.display())))?;
        let Some(size) = picture_size(&bytes) else {
            return Err(self.err(
                node,
                format!("'{}' is not a PNG or JPEG picture", path.display()),
            ));
        };
        self.linked.push(path.clone());
        Ok((
            Img {
                src: ImgSrc::File(path),
                fit,
            },
            Some(size),
        ))
    }

    fn hidden(&self, node: XNode) -> bool {
        self.attr(node, "hidden").as_deref() == Some("true")
    }

    /// How a row, col or box is laid out (at the breakpoint in `self.bp`).
    fn layout(&self, node: XNode) -> Result<Layout, Error> {
        let row = match self.attr(node, "dir").as_deref() {
            Some("row") => true,
            Some("col") => false,
            _ => node.tag_name().name() == "row",
        };
        let wrap = match self.attr(node, "wrap").as_deref() {
            None | Some("false") => false,
            Some("true") if row => true,
            Some("true") => return Err(self.err(node, "wrap only applies to <row>")),
            Some(v) => return Err(self.err(node, format!("wrap must be true or false, not '{v}'"))),
        };
        let justify = match self.attr(node, "justify").as_deref() {
            None | Some("start") => Justify::Start,
            Some("center") => Justify::Center,
            Some("end") => Justify::End,
            Some("between") => Justify::Between,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("justify must be start, center, end or between, not '{v}'"),
                ))
            }
        };
        let max_width = self.attr_number(node, "max-width")?;
        let min_width = self.attr_number(node, "min-width")?.unwrap_or(0.0);
        if max_width.is_some_and(|m| m < min_width) {
            return Err(self.err(node, "max-width is smaller than min-width"));
        }
        Ok(Layout {
            row,
            wrap,
            gap: self.attr_number(node, "gap")?.unwrap_or(0.0),
            justify,
            align: self.align(node)?,
            padding: self.edges(node, "padding")?,
            margin: self.edges(node, "margin")?,
            width: self.width(node)?,
            height: self.height(node)?,
            min_width,
            max_width,
            min_height: self.attr_number(node, "min-height")?.unwrap_or(0.0),
            hidden: self.hidden(node),
        })
    }

    fn align(&self, node: XNode) -> Result<Align, Error> {
        Ok(match self.attr(node, "align").as_deref() {
            None | Some("start") => Align::Start,
            Some("center") => Align::Center,
            Some("end") => Align::End,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("align must be start, center or end, not '{v}'"),
                ))
            }
        })
    }

    /// `v-model="store.field"` (with `@submit`, `@change`, `maxlength` and
    /// `autofocus`): makes the box a text field editing that `String` field.
    /// Returns its index in `inputs`.
    fn input(
        &mut self,
        node: XNode,
        id: Option<&str>,
        clicks: bool,
    ) -> Result<Option<usize>, Error> {
        let Some(path) = self.raw(node, "v-model") else {
            for a in ["@submit", "@change", "maxlength", "autofocus", "multiline"] {
                if self.has(node, a) {
                    return Err(self.err(
                        node,
                        format!("{a} only applies to a box with v-model=\"...\""),
                    ));
                }
            }
            return Ok(None);
        };
        if self.alias.is_some() {
            return Err(self.err(node, "v-model can't be used inside v-for yet"));
        }
        if self.cur_input.is_some() {
            return Err(self.err(node, "a box with v-model can't contain another one"));
        }
        if clicks {
            return Err(self.err(
                node,
                "a box with v-model can't also have @click; clicking it focuses it",
            ));
        }
        let path = self.local(path.trim());
        let scope = Scope { cx: self };
        let var = match scope.path(&path) {
            Ok((Sym::Var(v), _)) if self.vars[v].editable => v,
            Ok((Sym::Var(v), VarType::String)) => {
                return Err(self.err(
                    node,
                    format!(
                        "v-model needs a String field; '{path}' is {} in Rust",
                        if self.vars[v].access == Access::Text {
                            "&str or Cow"
                        } else {
                            "not a String"
                        }
                    ),
                ))
            }
            Ok((_, ty)) if ty != VarType::String => {
                return Err(self.err(
                    node,
                    format!("v-model needs a String field; '{path}' is a {}", ty.name()),
                ))
            }
            Ok(_) => {
                return Err(self.err(
                    node,
                    format!("v-model needs a pub String field, not a getter: '{path}'"),
                ))
            }
            Err(e) => return Err(self.err(node, format!("v-model: {e}"))),
        };
        let id = id.map_or_else(|| format!("input.{path}"), str::to_string);
        if self.inputs.iter().any(|i| i.path == path) {
            return Err(self.err(node, format!("'{path}' already has a v-model box")));
        }
        let submit = match self.raw(node, "@submit") {
            Some(a) => Some(self.event(node, "@submit", &a)?),
            None => None,
        };
        let change = match self.raw(node, "@change") {
            Some(a) => Some(self.event(node, "@change", &a)?),
            None => None,
        };
        let max = match self.attr_number(node, "maxlength")? {
            Some(n) if n >= 1.0 && n.fract() == 0.0 => n as usize,
            Some(_) => return Err(self.err(node, "maxlength must be a whole number of at least 1")),
            None => 0,
        };
        let multiline = match self.raw(node, "multiline").as_deref() {
            None | Some("false") => false,
            Some("" | "true") => true,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("multiline takes no value (or true/false), not '{v}'"),
                ))
            }
        };
        let k = self.inputs.len();
        match self.raw(node, "autofocus").as_deref() {
            None | Some("false") => {}
            Some("" | "true") => {
                if self.autofocus.is_some() {
                    return Err(self.err(node, "only one box can have autofocus"));
                }
                self.autofocus = Some(k);
            }
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("autofocus takes no value (or true/false), not '{v}'"),
                ))
            }
        }
        self.inputs.push(Input {
            var,
            path,
            id,
            max,
            submit,
            change,
            multiline,
            label: None,
        });
        Ok(Some(k))
    }

    /// `@click="store.action"`: a `pub fn action(&mut self)` of a store, or
    /// inside `v-for`, one that takes the item's index: `store.open(i)`.
    fn action(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        self.in_drag.set(key == "@drag");
        let r = self.action_steps(node, key, src);
        self.in_drag.set(false);
        r
    }

    fn action_steps(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        let mut steps = Vec::new();
        let (mut any_emit, mut emitted_list) = (false, None);
        for stmt in split_top(src, ';') {
            let stmt = stmt.trim();
            if stmt.is_empty() {
                continue;
            }
            if let Some(ev) = emitted(stmt) {
                let Some(frame) = self.frames.last() else {
                    return Err(
                        self.err(node, format!("{key}: $emit only works inside a component"))
                    );
                };
                if !frame.emits.iter().any(|e| e == ev) {
                    let have = if frame.emits.is_empty() {
                        "(none)".to_string()
                    } else {
                        frame.emits.join(", ")
                    };
                    return Err(self.err(node, format!("{key}: this component doesn't list '{ev}' in emits=\"...\"; its events are: {have}")));
                }
                if let Some(h) = frame.events.get(ev) {
                    emitted_list = emitted_list.or(h.list);
                    steps.extend(h.steps.iter().cloned());
                }
                any_emit = true;
                continue;
            }
            steps.push(match assignment(stmt) {
                Some((lhs, op, rhs)) => self.set(node, key, lhs, &op, &rhs)?,
                None => Step::Call(self.call(node, key, stmt)?),
            });
        }
        if steps.is_empty() && !any_emit {
            return Err(self.err(node, format!("{key} is empty")));
        }
        // Inside an auto-close overlay (a menu): the click also closes it.
        if key == "@click" {
            if let Some(close) = self.auto_close.last() {
                steps.extend(close.steps.iter().cloned());
            }
        }
        let id = match steps.as_slice() {
            // In a nested list the row number means (outer, inner), so the
            // same call elsewhere needs a handler of its own.
            [Step::Call(c)] if self.outer.is_none() => c.path(),
            _ => {
                let n = self.handlers.get() + 1;
                self.handlers.set(n);
                format!("@{n}")
            }
        };
        let list = self.alias.as_ref().map(|a| a.list).or(emitted_list);
        let per_row = |s: usize| self.stores[s].rows.is_some();
        let row = steps.iter().any(|st| match st {
            Step::Call(c) => c.row,
            Step::Set { var, value, .. } => {
                let mut any = per_row(self.vars[*var].store);
                value.each_sym(&mut |s| match s {
                    Sym::Var(v) => any |= per_row(self.vars[*v].store),
                    Sym::Getter(g) => any |= per_row(self.getters[*g].store),
                    _ => {}
                });
                any
            }
        });
        Ok(Action {
            id,
            steps,
            list,
            row,
        })
    }

    /// The node's handler for `key`: parsed at its use site if it fell
    /// through from one, else here.
    fn event(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        let given = self
            .attrs(node)
            .into_iter()
            .rev()
            .find(|a| a.name == key)
            .and_then(|a| a.action);
        match given {
            Some(a) => Ok(a),
            None => self.action(node, key, src),
        }
    }

    /// `count += 1`, `on = !on`, `draft = ''`: changes a store field.
    fn set(&self, node: XNode, key: &str, lhs: &str, op: &str, rhs: &str) -> Result<Step, Error> {
        let scope = Scope { cx: self };
        let var = match scope.path(lhs.trim()) {
            Ok((Sym::Var(v), _)) => v,
            Ok((Sym::Getter(_), _)) => {
                return Err(self.err(
                    node,
                    format!(
                    "{key}: '{lhs}' is a getter, worked out from other fields; set those instead"
                ),
                ))
            }
            Ok(_) => {
                return Err(self.err(
                    node,
                    format!("{key}: only a store's own field can be set, not '{lhs}'"),
                ))
            }
            Err(m) => return Err(self.err(node, format!("{key}: {m}"))),
        };
        let v = &self.vars[var];
        let (value, ty) = self.parse_expr(node, key, rhs)?;
        if ty != v.ty {
            return Err(self.err(
                node,
                format!(
                    "{key}: '{lhs}' is a {} but '{}' is a {}",
                    v.ty.name(),
                    rhs.trim(),
                    ty.name()
                ),
            ));
        }
        match (v.ty, op) {
            (_, "=") => {}
            (VarType::F32, "+=" | "-=" | "*=" | "/=") => {}
            (VarType::String, "+=") => {}
            _ => {
                return Err(self.err(
                    node,
                    format!("{key}: {op} doesn't work on a {}", v.ty.name()),
                ))
            }
        }
        if v.ty == VarType::String && !v.editable && !(op == "=" && value.fold().is_some()) {
            return Err(self.err(node, format!("{key}: '{lhs}' is a &str in Rust, so it can only be set to fixed text like '...'; make it a String to set it to anything")));
        }
        Ok(Step::Set {
            var,
            op: op.to_string(),
            value,
        })
    }

    /// `store.method` or `store.method(i)`.
    fn call(&self, node: XNode, key: &str, a: &str) -> Result<Call, Error> {
        let a = self.local(a.trim());
        let a = a.as_str();
        let (path, args) = match a.split_once('(') {
            Some((p, rest)) => match rest.strip_suffix(')') {
                Some(args) => (p.trim(), Some(args.trim())),
                None => return Err(self.err(node, format!("{key}: missing ')' in '{a}'"))),
            },
            None => (a, None),
        };
        let Some((store, name)) = path.split_once('.') else {
            let eg = self.stores.first().map_or("notes", |s| s.name.as_str());
            return Err(self.err(
                node,
                format!("{key} calls a store's method: write {key}=\"{eg}.{path}\""),
            ));
        };
        let Some(s) = self.stores.iter().position(|x| x.name == store) else {
            let names: Vec<&str> = self.stores.iter().map(|s| s.name.as_str()).collect();
            return Err(self.err(
                node,
                format!(
                    "{key}: no store '{store}'; the stores are: {}",
                    names.join(", ")
                ),
            ));
        };
        let ty = &self.stores[s].ty;
        let actions = || {
            let mut v: Vec<&str> = self.methods[s]
                .iter()
                .filter(|m| m.public && m.mutable == Some(true))
                .map(|m| m.name.as_str())
                .collect();
            v.sort();
            if v.is_empty() {
                format!(
                    "{ty} has no actions yet: add pub fn {name}(&mut self) {{ ... }} to impl {ty}"
                )
            } else {
                format!("its actions are: {}", v.join(", "))
            }
        };
        let Some(m) = self.methods[s].iter().find(|m| m.name == name) else {
            return Err(self.err(
                node,
                format!("{key}: {ty} has no method '{name}'; {}", actions()),
            ));
        };
        if !m.public {
            return Err(self.err(node, format!("{key}: {ty}::{name} is private; make it pub")));
        }
        if m.mutable != Some(true) {
            return Err(self.err(
                node,
                format!("{key}: {ty}::{name} must take &mut self to be an action"),
            ));
        }
        if m.ret.is_some() && !m.fallible {
            return Err(self.err(node, format!("{key}: {ty}::{name} is an action, so it returns nothing, or a Result whose errors go to on_error")));
        }
        let n_args = match m.args.as_slice() {
            [] => 0,
            [RustTy::Num { .. }] => 1,
            [RustTy::Num { .. }, RustTy::Num { .. }] => 2,
            _ => {
                return Err(self.err(
                    node,
                    format!(
                        "{key}: {ty}::{name} must take nothing, the item index (index: usize), or in a nested v-for the outer and inner indexes (group: usize, index: usize)"
                    ),
                ))
            }
        };
        if n_args > 0 && self.alias.is_none() {
            return Err(self.err(
                node,
                format!(
                    "{key}: {ty}::{name} takes an item index, so it can only be used inside v-for"
                ),
            ));
        }
        let inner = self.alias.clone();
        let outer = self.outer.clone();
        let idx = |a: &Option<Alias>| {
            a.as_ref()
                .and_then(|a| a.index.clone())
                .unwrap_or_else(|| "i".into())
        };
        let want = match (n_args, &outer) {
            (0, _) => String::new(),
            (1, None) => idx(&inner),
            (1, Some(_)) => idx(&outer),
            (_, Some(_)) => format!("{}, {}", idx(&outer), idx(&inner)),
            (_, None) => {
                return Err(self.err(
                    node,
                    format!("{key}: {ty}::{name} takes two indexes, for a v-for inside another; here there is one list"),
                ))
            }
        };
        if n_args == 2 || (outer.is_some() && n_args > 0) {
            let unnamed = |a: &Option<Alias>| a.as_ref().is_some_and(|a| a.index.is_none());
            if unnamed(&outer) || (n_args == 2 && unnamed(&inner)) {
                return Err(self.err(node, format!("{key}: {ty}::{name} takes {}; name the index in v-for, like v-for=\"(g, gi) in ...\"", if n_args == 2 { "the outer and inner indexes" } else { "the outer row's index" })));
            }
            // The names must be written out, so which index goes where is clear.
            let given = args
                .unwrap_or("")
                .split(',')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(", ");
            if given != want {
                return Err(self.err(node, format!("{key}: write {store}.{name}({want}); name the indexes in both v-for, like v-for=\"(g, gi) in ...\" and v-for=\"(t, ti) in g.tasks\"")));
            }
        } else if let Some(args) = args {
            match (args, n_args) {
                ("", 0) => {}
                (x, 1) if x == want => {}
                ("", _) => return Err(self.err(node, format!("{key}: {ty}::{name} takes the item index: {store}.{name}({want})"))),
                (_, 0) => return Err(self.err(node, format!("{key}: {ty}::{name} takes no arguments"))),
                (_, _) => return Err(self.err(node, format!("{key}: only the v-for index can be passed; write v-for=\"(item, i) in ...\" and {store}.{name}(i)"))),
            }
        }
        // The list the (first) index is of: the outer one when nested.
        let first = if outer.is_some() { &outer } else { &inner };
        let index = match (first, n_args) {
            (_, 0) => None,
            (Some(a), _) if self.lists[a.list].store == s => Some(self.lists[a.list].name.clone()),
            (Some(a), _) => {
                let l = &self.lists[a.list];
                return Err(self.err(
                    node,
                    format!(
                        "{key}: the index is of {}.{}, so the action must be on the {} store",
                        self.stores[l.store].name, l.name, self.stores[l.store].name
                    ),
                ));
            }
            (None, _) => None,
        };
        let nested = match (&inner, n_args) {
            (Some(a), 2) => Some(self.lists[a.list].name.clone()),
            _ => None,
        };
        let on_error = self.methods[s].iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        // A component's state in a list row: the row's own copy.
        let row = self.stores[s].rows.map(|(l, _)| self.row_code(l));
        Ok(Call {
            store: match &row {
                Some(r) => format!("{store}[{r}]"),
                None => store.to_string(),
            },
            name: name.to_string(),
            index,
            nested,
            outer: outer.is_some() && n_args == 1,
            row: row.is_some(),
            fallible: m.fallible,
            on_error,
        })
    }

    /// In an action here, the slot of list `l`'s row being clicked: `i`, or
    /// in a nested list `i0` (the outer row) and `i`.
    fn row_code(&self, l: usize) -> String {
        match (&self.alias, &self.outer) {
            (Some(a), _) if a.list == l => match self.lists[l].parent {
                None => "i".into(),
                Some(_) => format!("(i0 * {} + i)", self.lists[l].max),
            },
            _ => "i0".into(),
        }
    }

    /// `v-for="t in g.tasks"` inside `v-for="g in store.groups"`: the list
    /// for the outer item's `Vec` field, made the first time it is used.
    fn nested_list(&mut self, node: XNode, outer: &Alias, path: &str) -> Result<usize, Error> {
        if self.for_node.is_some_and(|n| self.has(n, "virtual")) {
            return Err(self.err(
                node,
                "a virtual list's rows can't have a v-for of their own",
            ));
        }
        let o = &self.lists[outer.list];
        let Some(field) = path.strip_prefix(&format!("{}.", outer.item)) else {
            return Err(self.err(
                node,
                format!(
                    "a v-for inside another repeats over a list of the outer item, like v-for=\"x in {}.{}\"",
                    outer.item,
                    o.subs.first().map_or("items", |x| x.0.as_str())
                ),
            ));
        };
        let Some((_, ty, max)) = o.subs.iter().find(|x| x.0 == field).cloned() else {
            let have: Vec<&str> = o.subs.iter().map(|x| x.0.as_str()).collect();
            return Err(self.err(
                node,
                format!(
                    "v-for: '{}' items have no pub Vec field '{field}'{}",
                    o.name,
                    if have.is_empty() {
                        String::new()
                    } else {
                        format!("; their lists are: {}", have.join(", "))
                    }
                ),
            ));
        };
        if self.lists[outer.list].max * max.unwrap_or(100) > MAX_NESTED {
            return Err(self.err(
                node,
                format!(
                    "{} rows of {} items each is too many slots ({}, at most {MAX_NESTED}); lower one with #[rui(max = N)] on the Vec field",
                    self.lists[outer.list].max,
                    max.unwrap_or(100),
                    self.lists[outer.list].max * max.unwrap_or(100)
                ),
            ));
        }
        if let Some(k) = self
            .lists
            .iter()
            .position(|l| l.parent == Some(outer.list) && l.name == field)
        {
            return Ok(k);
        }
        let members = match self.structs.iter().find(|x| x.name == ty) {
            Some(it) => item_members(it),
            None => Vec::new(),
        };
        let store = self.lists[outer.list].store;
        self.lists.push(ListDef {
            name: field.to_string(),
            max: max.unwrap_or(100),
            store,
            members,
            subs: Vec::new(),
            parent: Some(outer.list),
        });
        Ok(self.lists.len() - 1)
    }

    /// An element with `v-for="(item, i) in store.list"`: the element itself
    /// is the template for each item, laid out like its siblings.
    fn list_node(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        if self.outer.is_some() {
            return Err(self.err(node, "v-for goes two deep at most: a list in a list's rows"));
        }
        let spec = self.raw(node, "v-for").unwrap_or_default();
        let bad = || {
            self.err(
                node,
                format!("v-for is written \"item in store.list\" or \"(item, i) in store.list\", not '{spec}'"),
            )
        };
        let (names, path) = spec
            .split_once(" in ")
            .or_else(|| spec.split_once(" of "))
            .ok_or_else(bad)?;
        let names = names.trim();
        let names = names
            .strip_prefix('(')
            .and_then(|n| n.strip_suffix(')'))
            .unwrap_or(names);
        let mut parts = names.split(',').map(str::trim);
        let item = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(bad)?
            .to_string();
        let index = parts.next().map(str::to_string);
        if parts.next().is_some() {
            return Err(bad());
        }
        for n in std::iter::once(&item).chain(index.as_ref()) {
            self.check_rust_name(node, n, "v-for name")?;
            if let Some(a) = &self.alias {
                if a.item == *n || a.index.as_deref() == Some(n.as_str()) {
                    return Err(self.err(
                        node,
                        format!("v-for name '{n}' is already the outer v-for's; pick another"),
                    ));
                }
            }
            if self.stores.iter().any(|s| s.name == *n) {
                return Err(self.err(
                    node,
                    format!("v-for name '{n}' hides the store of that name; pick another"),
                ));
            }
        }
        let list = if let Some(outer) = self.alias.clone() {
            self.nested_list(node, &outer, path.trim())?
        } else {
            let path = self.local(path.trim());
            let path = path.as_str();
            let (store, name) = path.split_once('.').ok_or_else(|| {
                self.err(
                    node,
                    format!("v-for repeats over a store's list: write store.{path}"),
                )
            })?;
            let Some(s) = self.stores.iter().position(|x| x.name == store) else {
                return Err(self.err(node, format!("v-for: no store '{store}'")));
            };
            let Some(list) = self
                .lists
                .iter()
                .position(|l| l.store == s && l.name == name)
            else {
                let have: Vec<&str> = self
                    .lists
                    .iter()
                    .filter(|l| l.store == s)
                    .map(|l| l.name.as_str())
                    .collect();
                return Err(self.err(
                    node,
                    format!(
                        "v-for: {} has no pub Vec field '{name}'{}",
                        self.stores[s].ty,
                        if have.is_empty() {
                            String::new()
                        } else {
                            format!("; its lists are: {}", have.join(", "))
                        }
                    ),
                ));
            };
            list
        };
        if self.lists[list].members.is_empty() {
            return Err(self.err(node, format!("v-for: the items of '{path}' have no pub fields; make the item struct and its fields pub, in an <rscript>")));
        }
        if node.has_tag_name("slot") {
            return Err(self.err(node, "v-for can't be on a <slot/>; wrap it in a <col>"));
        }
        let (b0, t0) = (self.boxes.len(), self.texts.len());
        let nested = self.alias.is_some();
        if nested && self.has(node, "virtual") {
            return Err(self.err(node, "a list inside another list's rows can't be virtual"));
        }
        self.outer = self.alias.take();
        self.alias = Some(Alias { item, index, list });
        let outer_for = self.for_node.replace(node);
        let r = (|| {
            let show = if self.has(node, "v-if") {
                Some(self.cond(node, "v-if")?)
            } else {
                None
            };
            let mut item = self.node(node, clip, flow)?;
            if let Some(s) = show {
                item.show = Some(match item.show.take() {
                    Some(inner) => and(s, inner),
                    None => s,
                });
            }
            Ok(item)
        })();
        self.for_node = outer_for;
        self.alias = self.outer.take();
        let item = r?;
        let (b1, t1) = (self.boxes.len(), self.texts.len());
        let window = if self.has(node, "virtual") {
            if flow.row {
                return Err(self.err(node, "a virtual list goes top to bottom; put it in a <col>"));
            }
            if item.show.is_some() {
                return Err(self.err(
                    node,
                    "a virtual list can't hide rows with v-if; filter the list in the store",
                ));
            }
            let Height::Px(h) = item.height else {
                return Err(self.err(node, "a virtual list's rows need a fixed height, like class=\"h-14\", so it knows where every row is without laying them all out"));
            };
            if item
                .alts
                .iter()
                .any(|(_, a)| a.height != item.height || a.margin != item.margin)
            {
                return Err(self.err(node, "a virtual list's row height can't change with md:"));
            }
            let pitch = h + item.margin.top + item.margin.bottom + flow.gap;
            self.windows += 1;
            Some((self.windows - 1, pitch))
        } else {
            None
        };
        for b in &mut self.boxes[b0..b1] {
            b.in_list = true;
        }
        for t in &mut self.texts[t0..t1] {
            t.in_list = true;
        }
        // Slots 1.. are copies of slot 0 with shifted indices; codegen builds
        // them with a loop, but every index is reserved here.
        let max = if window.is_some() {
            VIRTUAL_SLOTS
        } else {
            self.lists[list].max
        };
        let (sb, st) = (b1 - b0, t1 - t0);
        for i in 1..max {
            for j in b0..b1 {
                let mut b = self.boxes[j].clone();
                b.copy = true;
                if let Some(it) = &mut b.interact {
                    it.boxes = (it.boxes.0 + i * sb, it.boxes.1 + i * sb);
                    it.texts = (it.texts.0 + i * st, it.texts.1 + i * st);
                }
                self.boxes.push(b);
            }
            for j in t0..t1 {
                let mut t = self.texts[j].clone();
                t.copy = true;
                t.clip_box = t
                    .clip_box
                    .map(|c| if (b0..b1).contains(&c) { c + i * sb } else { c });
                self.texts.push(t);
            }
        }
        Ok(Node {
            kind: NodeKind::List(ListNode {
                list,
                row: flow.row,
                gap: flow.gap,
                align: flow.align,
                item: Box::new(item),
                slot_boxes: (b0, b1),
                slot_texts: (t0, t1),
                window,
            }),
            margin: Edges::default(),
            width: Width::Auto,
            height: Height::Auto,
            min_width: 0.0,
            max_width: None,
            min_height: 0.0,
            show: None,
            hidden: false,
            alts: Vec::new(),
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
        })
    }
    fn interact(&self, node: XNode, clickable: bool) -> Result<Interact, Error> {
        type Pair = Option<([f32; 4], [f32; 4])>;
        let pair = |key: &str| -> Result<Pair, Error> {
            self.attr(node, key)
                .map(|v| self.fill(node, &v).map(fill_pair))
                .transpose()
        };
        let ripple = match self.attr(node, "ripple").as_deref() {
            Some("none" | "false") => None,
            Some("true") => Some(DEFAULT_RIPPLE),
            Some(v) => Some(self.color(node, v)?),
            None if clickable => Some(DEFAULT_RIPPLE),
            None => None,
        };
        Ok(Interact {
            hover_bg: pair("hover-bg")?,
            press_bg: pair("press-bg")?,
            hover_shadow: self
                .attr(node, "hover-shadow")
                .map(|v| self.shadow(node, &v))
                .transpose()?,
            hover_border: self
                .attr(node, "hover-border")
                .map(|v| self.color(node, &v))
                .transpose()?,
            hover_scale: self.attr_number(node, "hover-scale")?.unwrap_or(1.0),
            press_scale: self
                .attr_number(node, "press-scale")?
                .unwrap_or(if clickable { DEFAULT_PRESS_SCALE } else { 1.0 }),
            hover_lift: self.signed_attr(node, "hover-lift")?.unwrap_or(0.0),
            ripple,
            boxes: (0, 0),
            texts: (0, 0),
        })
    }

    fn text(&mut self, node: XNode, clip: Option<usize>) -> Result<usize, Error> {
        let icon = node.has_tag_name("icon");
        let mut allowed = ELEMENT_ATTRS.to_vec();
        allowed.extend_from_slice(TEXT_STYLE_ATTRS);
        allowed.push("key");
        if icon {
            allowed.push("name");
        }
        self.check_attrs(node, &allowed)?;
        let mut style = TEXT_STYLE_ATTRS.to_vec();
        style.push("hidden");
        self.check_class(node, &style)?;
        if let Some(c) = node.children().find(XNode::is_element) {
            return Err(self.err(c, "<text> can only hold text"));
        }
        if icon
            && node
                .children()
                .any(|c| c.is_text() && !c.text().unwrap_or("").trim().is_empty())
        {
            return Err(self.err(
                node,
                "<icon> takes its icon from name=\"...\", not from text",
            ));
        }
        let id = self.id(node)?;
        let size = self.attr_number(node, "size")?.unwrap_or(DEFAULT_TEXT_SIZE);
        if size <= 0.0 {
            return Err(self.err(node, "size must be greater than 0"));
        }
        let weight = match self.attr(node, "weight").as_deref() {
            None | Some("normal") => 400,
            Some("medium") => 500,
            Some("semibold") => 600,
            Some("bold") => 700,
            Some(v) => match v.parse::<u16>() {
                Ok(w) if (100..=900).contains(&w) => w,
                _ => {
                    return Err(self.err(
                        node,
                        format!(
                            "weight must be normal, medium, semibold, bold or 100-900, not '{v}'"
                        ),
                    ))
                }
            },
        };
        let (color, bind_color) = match self.attr(node, "color") {
            Some(v) => match binding(&v) {
                Some(_) => (
                    [0.0; 4],
                    Some(self.expr_of(node, "color", &v, VarType::Color)?),
                ),
                None => match self.fill(node, &v)? {
                    Fill::Solid(c) => (c, None),
                    Fill::Gradient(..) => {
                        return Err(self.err(node, "text color cannot be a gradient"))
                    }
                },
            },
            None => (DEFAULT_TEXT_COLOR, None),
        };
        let wrap = !icon && self.attr(node, "wrap").as_deref() != Some("false");
        let (template, weight) = if icon {
            (self.icon_template(node)?, 0)
        } else {
            (self.template(node)?, weight)
        };
        self.texts.push(GenText {
            id,
            size,
            weight,
            color,
            clip_box: clip,
            wrap,
            template,
            bind_color,
            in_list: false,
            copy: false,
        });
        Ok(self.texts.len() - 1)
    }

    /// Splits text into literals and `{{ expr }}` interpolations.
    fn template(&self, node: XNode) -> Result<Vec<Segment>, Error> {
        let raw: String = node.children().filter_map(|c| c.text()).collect();
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = Vec::new();
        let mut lit = String::new();
        let mut rest = text.as_str();
        let push_lit = |out: &mut Vec<Segment>, lit: &mut String| {
            if !lit.is_empty() {
                match out.last_mut() {
                    Some(Segment::Lit(l)) => l.push_str(lit),
                    _ => out.push(Segment::Lit(lit.clone())),
                }
                lit.clear();
            }
        };
        while let Some(start) = rest.find("{{") {
            lit.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let Some(end) = close_of(after) else {
                return Err(self.err(node, "unclosed '{{' in text: end it with '}}'"));
            };
            let src = self.sub(&after[..end]);
            rest = &after[end + 2..];
            let (e, ty) = self.parse_expr(node, "text", &src)?;
            if ty == VarType::Color {
                return Err(self.err(
                    node,
                    format!("'{}' is a color and cannot be shown as text", src.trim()),
                ));
            }
            if let Some(t) = e.fold().and_then(|v| v.text()) {
                lit.push_str(&t);
                continue;
            }
            push_lit(&mut out, &mut lit);
            out.push(match e {
                // A number with fixed decimals: format it in place.
                Expr::Call(expr::Func::Fixed(p), mut args) => Segment::Expr {
                    expr: args.remove(0),
                    ty: VarType::F32,
                    precision: Some(p),
                },
                expr => Segment::Expr {
                    expr,
                    ty,
                    precision: None,
                },
            });
        }
        lit.push_str(rest);
        if let Some(i) = lit.find('{') {
            let after = &lit[i + 1..];
            if after
                .trim_start()
                .starts_with(|c: char| c.is_ascii_alphabetic() || c == '@')
                && after.contains('}')
            {
                return Err(self.err(node, "to show a value write {{ expr }} (two braces)"));
            }
        }
        push_lit(&mut out, &mut lit);
        Ok(out)
    }

    /// Parses an expression whose props are already filled in.
    fn parse_expr(&self, node: XNode, key: &str, src: &str) -> Result<(Expr, VarType), Error> {
        let scope = Scope { cx: self };
        expr::parse(src, &scope).map_err(|m| self.err(node, format!("{key}: {m}")))
    }

    /// Parses an expression and checks its type.
    fn expr_src(&self, node: XNode, key: &str, src: &str, ty: VarType) -> Result<Expr, Error> {
        let (e, have) = self.parse_expr(node, key, src)?;
        if have != ty {
            return Err(self.err(
                node,
                format!(
                    "{key}: '{}' is a {} but this needs a {}",
                    src.trim(),
                    have.name(),
                    ty.name()
                ),
            ));
        }
        Ok(e)
    }

    /// An attribute value from `attr`: `{expr}` when bound.
    fn expr_of(&self, node: XNode, key: &str, value: &str, ty: VarType) -> Result<Expr, Error> {
        let Some(src) = binding(value) else {
            return Err(self.err(
                node,
                format!("{key} must be bound, like :{key}=\"...\", not '{value}'"),
            ));
        };
        self.expr_src(node, key, src, ty)
    }

    // ------------------------------------------------------------ attributes

    /// The node's attributes, with names as written (`@click`, `:bg`), plus
    /// the use site's fallthrough attributes when it is a component's root.
    fn attrs(&self, node: XNode) -> Vec<Attr> {
        let mut out = self.plain_attrs(node);
        if let Ok(extra) = self.dynamic_classes(node) {
            for e in extra {
                out.retain(|a| a.name.trim_start_matches(':') != e.name.trim_start_matches(':'));
                out.push(e);
            }
        }
        out
    }

    /// `:class="{ 'bg-accent': on }"` and `focus:bg-surface`, as bound
    /// attributes: `:bg="on ? $accent : <the static bg>"`. Only what can be
    /// bound (`bg`, text `color`) can change this way.
    fn dynamic_classes(&self, node: XNode) -> Result<Vec<Attr>, String> {
        let plain = self.plain_attrs(node);
        // (utilities, condition), in order: later ones win.
        let mut entries: Vec<(String, String)> = Vec::new();
        for n in self.class_names(node) {
            if let Some(u) = n.strip_prefix("focus:") {
                entries.push((u.to_string(), "focused".into()));
            }
        }
        if let Some(a) = plain.iter().find(|a| a.name == ":class") {
            let src = if a.outer {
                a.value.clone()
            } else {
                self.sub(&a.value)
            };
            entries.extend(
                class_object(&src)?
                    .into_iter()
                    .filter(|(_, c)| self.const_cond(c).is_none()),
            );
        }
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        // Each attribute: its static value, then (condition, value) pairs.
        let mut by_key: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let t = self.tokens_ref();
        for (utils, cond) in &entries {
            let mut ex = utility::Expanded::default();
            for u in utils.split_whitespace() {
                if self.classes.contains_key(u) {
                    return Err(format!(
                        "'{u}' is a <class>; :class switches utilities like 'bg-accent'"
                    ));
                }
                if !utility::add(&mut ex, u, &t)? {
                    return Err(format!("unknown utility '{u}' in :class"));
                }
            }
            for (k, v) in ex.finish(&HashMap::new()) {
                let key = match (node.tag_name().name(), k.as_str()) {
                    ("text", "color") => "color",
                    (_, "bg") => "bg",
                    _ => {
                        return Err(format!(
                            "'{utils}' sets {k}, which can't change with state; only bg and text color can (use v-if for the rest)"
                        ))
                    }
                };
                match by_key.iter_mut().find(|(k2, _)| k2 == key) {
                    Some((_, v2)) => v2.push((cond.clone(), v)),
                    None => by_key.push((key.to_string(), vec![(cond.clone(), v)])),
                }
            }
        }
        let classes = self
            .expand_classes(
                &self
                    .class_names(node)
                    .into_iter()
                    .filter(|n| !n.starts_with("focus:"))
                    .collect::<Vec<_>>(),
            )?
            .0;
        let mut out = Vec::new();
        for (key, cases) in by_key {
            if plain.iter().any(|a| a.name == format!(":{key}")) {
                return Err(format!(":{key} and :class both set {key}; use one"));
            }
            let base = plain
                .iter()
                .find(|a| a.name == key)
                .map(|a| a.value.clone())
                .or_else(|| classes.get(&key).cloned())
                .unwrap_or_else(|| match key.as_str() {
                    "color" => utility::hex_of(DEFAULT_TEXT_COLOR),
                    _ => "transparent".into(),
                });
            if base.starts_with('$') && self.grads.contains_key(&base[1..]) {
                return Err(format!(
                    "{key} is a gradient, which can't change with state"
                ));
            }
            let mut e = base;
            for (cond, v) in cases {
                e = format!("({cond}) ? {v} : {e}");
            }
            out.push(Attr {
                name: format!(":{key}"),
                value: e,
                outer: true,
                action: None,
            });
        }
        Ok(out)
    }

    /// The attributes as written (and fallen through), before `:class`.
    fn plain_attrs(&self, node: XNode) -> Vec<Attr> {
        let mut out: Vec<Attr> = node
            .attributes()
            .map(|a| Attr {
                name: decode(a.name()),
                value: a.value().to_string(),
                outer: false,
                action: None,
            })
            .collect();
        if let Some(f) = self.frames.last() {
            if f.root == node {
                for fa in &f.fallthrough {
                    let base = fa.name.trim_start_matches(':');
                    if base == "class" {
                        // Classes add up, as in Vue.
                        out.push(fa.clone());
                        continue;
                    }
                    out.retain(|a| a.name.trim_start_matches(':') != base);
                    out.push(fa.clone());
                }
            }
        }
        out
    }

    /// Whether the node has the attribute, under any spelling.
    fn has(&self, node: XNode, key: &str) -> bool {
        self.attrs(node)
            .iter()
            .any(|a| a.name == key || a.name.strip_prefix(':') == Some(key))
    }

    /// Fills in the current component's props in an expression: a prop's
    /// name becomes its value.
    fn sub(&self, s: &str) -> String {
        match self.frames.last() {
            Some(f) if !f.props.is_empty() => subst_props(s, &f.props),
            _ => s.to_string(),
        }
    }

    /// The node's own (or fallthrough) attribute. A bound one (`:key`)
    /// comes back as `{expr}`, or as plain text when its value is known at
    /// build time; events and directives come back with props filled in.
    fn raw(&self, node: XNode, key: &str) -> Option<String> {
        let attrs = self.attrs(node);
        let a = attrs
            .iter()
            .rev()
            .find(|a| a.name == key || a.name.strip_prefix(':') == Some(key))?;
        let dynamic = a.name.starts_with([':', '@']) || a.name.starts_with("v-");
        if !dynamic {
            return Some(a.value.clone());
        }
        // `:bg="tone"` with `tone="$card-grad"` given as text: that text.
        if a.name.starts_with(':') && !a.outer {
            if let Some(p) = self.frames.last().and_then(|f| f.props.get(a.value.trim())) {
                if let Some(t) = &p.text {
                    return Some(t.clone());
                }
            }
        }
        let src = if a.outer {
            a.value.clone()
        } else {
            self.sub(&a.value)
        };
        if !a.name.starts_with(':') {
            return Some(src);
        }
        let scope = Scope { cx: self };
        match expr::parse(&src, &scope) {
            Ok((e, _)) => match e.fold().and_then(|v| v.text()) {
                Some(t) => Some(t),
                None => Some(format!("{{{src}}}")),
            },
            // `:border="1 color"` in a component: not an expression, but the
            // props filled in give a fixed value.
            Err(_) if TEXT_BOUND.contains(&key) => Some(src),
            Err(_) => Some(format!("{{{src}}}")),
        }
    }

    /// The names of the node's classes, its own and fallen through.
    fn class_names(&self, node: XNode) -> Vec<String> {
        let mut out: Vec<String> = self
            .plain_attrs(node)
            .iter()
            .filter(|a| a.name == "class")
            .flat_map(|a| {
                a.value
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect();
        // `:class` entries whose condition is known at build time (a fixed
        // prop, like `flat` on <btn flat>) are plain classes: any utility works.
        // Each is a tier of its own (marked `~k~`), over the plain classes.
        for (k, (utils, cond)) in self.class_entries(node).into_iter().enumerate() {
            if self.const_cond(&cond) == Some(true) {
                out.extend(utils.split_whitespace().map(|u| format!("~{k}~{u}")));
            }
        }
        out
    }

    /// The `:class="{ ... }"` entries, with props filled in.
    fn class_entries(&self, node: XNode) -> Vec<(String, String)> {
        let plain = self.plain_attrs(node);
        let Some(a) = plain.iter().find(|a| a.name == ":class") else {
            return Vec::new();
        };
        let src = if a.outer {
            a.value.clone()
        } else {
            self.sub(&a.value)
        };
        class_object(&src).unwrap_or_default()
    }

    /// A condition's value when it is fixed at build time.
    fn const_cond(&self, cond: &str) -> Option<bool> {
        match expr::parse(cond, &Scope { cx: self }).ok()?.0.fold()? {
            Expr::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The node's own attribute, else what its classes set.
    fn attr(&self, node: XNode, key: &str) -> Option<String> {
        self.raw(node, key)
            .or_else(|| self.class_attrs(node).ok()?.0.remove(key))
    }

    fn tokens_ref(&self) -> utility::Tokens<'_> {
        utility::Tokens {
            colors: &self.colors,
            grads: &self.grads,
            shadows: &self.shadows,
        }
    }

    /// What `names` set: named `<class>`es in order, then utilities
    /// (`p-4`, `bg-surface`, ...) on top. Also, for each attribute, the
    /// class or utility that set it.
    fn expand_classes(&self, names: &[String]) -> Result<ClassAttrs, String> {
        let mut base = HashMap::new();
        let mut from = HashMap::new();
        for n in names {
            if let Some(m) = self.classes.get(n) {
                for (k, v) in m {
                    base.insert(k.clone(), v.clone());
                    from.insert(k.clone(), format!("class '{n}'"));
                }
            }
        }
        // Tiers of utilities: unprefixed first, then each breakpoint up to
        // the one being laid out (`self.bp`), each overriding the last.
        let bp = self.bp.get();
        let mut tiers: Vec<(f32, Vec<&str>)> = vec![(0.0, Vec::new())];
        for n in names
            .iter()
            .filter(|n| !self.classes.contains_key(*n) && !n.starts_with("focus:"))
        {
            // A fixed `:class` entry: after the plain utilities of its breakpoint.
            let (extra, n) = match unmark(n) {
                (Some(k), u) => ((k + 1) as f32 * 0.001, u),
                (None, u) => (0.0, u),
            };
            if self.classes.contains_key(n) {
                return Err(format!(
                    "'{n}' is a <class>; :class switches utilities like 'bg-accent'"
                ));
            }
            let (w, u) = match utility::breakpoint(n) {
                Some((w, u)) => {
                    if self.classes.contains_key(u) {
                        return Err(format!(
                            "'{n}': breakpoints work with utilities, not the class '{u}'"
                        ));
                    }
                    (w, u)
                }
                None => (0.0, n),
            };
            if w > bp {
                continue;
            }
            let w = w + extra;
            match tiers.iter_mut().find(|(t, _)| *t == w) {
                Some((_, v)) => v.push(u),
                None => tiers.push((w, vec![u])),
            }
        }
        tiers.sort_by(|a, b| a.0.total_cmp(&b.0));
        let t = self.tokens_ref();
        for (_, tier) in tiers {
            let mut ex = utility::Expanded::default();
            for n in tier {
                let hint = || {
                    let options = utility::suggestions(&t);
                    let named = self.classes.keys().map(String::as_str);
                    utility::closest(n, named.chain(options.iter().map(String::as_str)))
                        .filter(|c| *c != n)
                        .map(|c| format!("; did you mean '{c}'?"))
                        .unwrap_or_default()
                };
                match utility::add(&mut ex, n, &t) {
                    Ok(true) => {}
                    Ok(false) => {
                        return Err(format!(
                            "unknown class '{n}': not a <class> or a utility{}",
                            hint()
                        ))
                    }
                    Err(m) => return Err(format!("{m}{}", hint())),
                }
            }
            for (k, v) in ex.finish(&base) {
                from.insert(k.clone(), "its utilities".into());
                base.insert(k, v);
            }
        }
        Ok((base, from))
    }

    /// The breakpoints the node's classes use (`md:` -> 768), ascending.
    fn breakpoints(&self, node: XNode) -> Vec<f32> {
        let mut v: Vec<f32> = self
            .class_names(node)
            .iter()
            .filter_map(|n| utility::breakpoint(unmark(n).1).map(|(w, _)| w))
            .collect();
        v.sort_by(f32::total_cmp);
        v.dedup();
        v
    }

    fn class_attrs(&self, node: XNode) -> Result<ClassAttrs, String> {
        self.expand_classes(&self.class_names(node))
    }

    fn check_class(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        self.dynamic_classes(node).map_err(|m| self.err(node, m))?;
        for bp in self.breakpoints(node) {
            self.bp.set(bp);
            let r = self.check_class_at(node, allowed);
            self.bp.set(0.0);
            r?;
        }
        self.check_class_at(node, allowed)
    }

    fn check_class_at(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        let (attrs, from) = self.class_attrs(node).map_err(|m| self.err(node, m))?;
        let mut keys: Vec<&String> = attrs.keys().collect();
        keys.sort();
        if let Some(bad) = keys.into_iter().find(|k| !allowed.contains(&k.as_str())) {
            return Err(self.err(
                node,
                format!(
                    "{} sets '{bad}', which <{}> does not take",
                    from[bad],
                    node.tag_name().name()
                ),
            ));
        }
        Ok(())
    }

    /// A static attribute must not look like a binding.
    fn check_static(&self, node: XNode, a: &Attr) -> Result<(), Error> {
        let v = a.value.trim();
        if v.starts_with('{') && v.ends_with('}') || v.contains("{{") {
            let inner = v.trim_start_matches('{').trim_end_matches('}').trim();
            return Err(self.err(
                node,
                format!("to bind {0} to state write :{0}=\"{inner}\"", a.name),
            ));
        }
        Ok(())
    }

    fn check_attrs(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        let tag = node.tag_name().name();
        for a in self.attrs(node) {
            let name = a.name.as_str();
            let base = name.strip_prefix(':').unwrap_or(name);
            let known = allowed.contains(&base);
            if !known {
                let old = match base {
                    "on-click" => Some("write @click=\"store.action\""),
                    "on-submit" => Some("write @submit=\"store.action\""),
                    "on-change" => Some("write @change=\"store.action\""),
                    "show" => Some("write v-if=\"...\""),
                    "input" => Some("write v-model=\"store.field\""),
                    "max-chars" => Some("write maxlength=\"...\""),
                    _ => None,
                };
                let hint = match old {
                    Some(h) => format!("that's the old syntax; {h}"),
                    None if allowed.is_empty() => format!("<{tag}> takes no attributes"),
                    None => format!("expected one of: {}", allowed.join(", ")),
                };
                return Err(self.err(
                    node,
                    format!("unknown attribute '{name}' on <{tag}>; {hint}"),
                ));
            }
            if name.starts_with(':') {
                if base.starts_with("v-") || base == "id" {
                    return Err(
                        self.err(node, format!("{base} can't be bound; write {base}=\"...\""))
                    );
                }
            } else if !name.starts_with('@') && !name.starts_with("v-") && !a.outer {
                self.check_static(node, &a)?;
            }
        }
        Ok(())
    }
    fn check_stray_text(&self, node: XNode) -> Result<(), Error> {
        for c in node.children().filter(|c| c.is_text()) {
            if c.text().is_some_and(|t| !t.trim().is_empty()) {
                let tag = node.tag_name().name();
                return Err(self.err(
                    node,
                    format!("<{tag}> cannot hold text directly; wrap it in <text>"),
                ));
            }
        }
        Ok(())
    }

    fn required(&self, node: XNode, key: &str) -> Result<String, Error> {
        self.raw(node, key).ok_or_else(|| {
            self.err(
                node,
                format!("<{}> needs a '{key}' attribute", node.tag_name().name()),
            )
        })
    }

    fn id(&mut self, node: XNode) -> Result<Option<String>, Error> {
        let Some(id) = self.raw(node, "id") else {
            return Ok(None);
        };
        self.check_rust_name(node, &id, "id")?;
        if !self.ids.insert(id.clone()) {
            return Err(self.err(node, format!("id '{id}' is used twice")));
        }
        Ok(Some(id))
    }

    fn check_rust_name(&self, node: XNode, name: &str, what: &str) -> Result<(), Error> {
        let mut chars = name.chars();
        let ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && name != "_";
        if !ok {
            return Err(self.err(
                node,
                format!("{what} '{name}' must be snake_case: a-z, 0-9 and _"),
            ));
        }
        if RESERVED.contains(&name) || name.starts_with("rui_") {
            return Err(self.err(
                node,
                format!("{what} '{name}' is reserved; pick another name"),
            ));
        }
        Ok(())
    }

    fn number(&self, node: XNode, key: &str, s: &str) -> Result<f32, Error> {
        match s.trim().parse::<f32>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => Err(self.err(node, format!("{key} must be a number, not '{s}'"))),
        }
    }

    /// A number from the node itself (not its class).
    fn number_attr(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        self.raw(node, key)
            .map(|s| self.number(node, key, &s))
            .transpose()
    }

    /// A number from the node or its class, which may be negative.
    fn signed_attr(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        let Some(s) = self.attr(node, key) else {
            return Ok(None);
        };
        if binding(&s).is_some() {
            return Err(self.err(
                node,
                format!(
                    "{key} can't follow state; only width, height, bg, color, v-if and text can"
                ),
            ));
        }
        self.number(node, key, &s).map(Some)
    }

    /// A non-negative number from the node or its class.
    fn attr_number(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        let v = self.signed_attr(node, key)?;
        if v.is_some_and(|v| v < 0.0) {
            return Err(self.err(node, format!("{key} cannot be negative")));
        }
        Ok(v)
    }

    fn width(&self, node: XNode) -> Result<Width, Error> {
        let Some(s) = self.attr(node, "width") else {
            return Ok(Width::Auto);
        };
        let t = s.trim();
        if t == "fill" || t == "auto" {
            return Ok(Width::Auto);
        }
        if t == "fit" {
            return Ok(Width::Fit);
        }
        // `:width="pct + '%'"`: a percentage that follows state.
        if let Some(pct) = binding(t)
            .and_then(|src| src.trim_end().strip_suffix("'%'"))
            .and_then(|src| src.trim_end().strip_suffix('+'))
        {
            return Ok(Width::ExprPercent(self.expr_src(
                node,
                "width",
                pct,
                VarType::F32,
            )?));
        }
        if binding(t).is_some() {
            return Ok(Width::Expr(self.expr_of(node, "width", t, VarType::F32)?));
        }
        if let Some(p) = t.strip_suffix('%') {
            let v = self.number(node, "width", p)?;
            if v < 0.0 {
                return Err(self.err(node, "width cannot be negative"));
            }
            return Ok(Width::Percent(v));
        }
        Ok(Width::Px(
            self.attr_number(node, "width")?.expect("present"),
        ))
    }

    fn height(&self, node: XNode) -> Result<Height, Error> {
        let Some(s) = self.attr(node, "height") else {
            return Ok(Height::Auto);
        };
        let t = s.trim();
        if t == "fill" {
            return Ok(Height::Fill);
        }
        if t == "auto" {
            return Ok(Height::Auto);
        }
        if binding(t).is_some() {
            return Ok(Height::Expr(self.expr_of(
                node,
                "height",
                t,
                VarType::F32,
            )?));
        }
        Ok(Height::Px(
            self.attr_number(node, "height")?.expect("present"),
        ))
    }

    fn edges(&self, node: XNode, key: &str) -> Result<Edges, Error> {
        let Some(s) = self.attr(node, key) else {
            return Ok(Edges::default());
        };
        let vals = s
            .split_whitespace()
            .map(|v| self.number(node, key, v))
            .collect::<Result<Vec<_>, _>>()?;
        if vals.iter().any(|v| *v < 0.0) {
            return Err(self.err(node, format!("{key} cannot be negative")));
        }
        Ok(match vals.as_slice() {
            [a] => Edges {
                top: *a,
                right: *a,
                bottom: *a,
                left: *a,
            },
            [v, h] => Edges {
                top: *v,
                right: *h,
                bottom: *v,
                left: *h,
            },
            [t, h, b] => Edges {
                top: *t,
                right: *h,
                bottom: *b,
                left: *h,
            },
            [t, r, b, l] => Edges {
                top: *t,
                right: *r,
                bottom: *b,
                left: *l,
            },
            _ => {
                return Err(self.err(
                    node,
                    format!("{key} takes 1 to 4 numbers, like CSS, not '{s}'"),
                ))
            }
        })
    }

    fn hex(&self, node: XNode, s: &str) -> Result<[f32; 4], Error> {
        parse_hex(s).ok_or_else(|| {
            self.err(
                node,
                format!("invalid color '{s}'; use #rgb, #rgba, #rrggbb or #rrggbbaa"),
            )
        })
    }

    /// A hex color or a `$color` token.
    fn color(&self, node: XNode, s: &str) -> Result<[f32; 4], Error> {
        match s.trim().strip_prefix('$') {
            Some(name) => self
                .colors
                .get(name)
                .copied()
                .ok_or_else(|| self.err(node, format!("undefined color token '${name}'"))),
            None => self.hex(node, s),
        }
    }

    fn fill(&self, node: XNode, s: &str) -> Result<Fill, Error> {
        let v = s.trim();
        if v == "transparent" || v == "none" {
            return Ok(Fill::Solid([0.0; 4]));
        }
        if let Some(name) = v.strip_prefix('$') {
            if let Some(c) = self.colors.get(name) {
                return Ok(Fill::Solid(*c));
            }
            if let Some((a, b)) = self.grads.get(name) {
                return Ok(Fill::Gradient(*a, *b));
            }
            return Err(self.err(node, format!("undefined color or gradient token '${name}'")));
        }
        if let Some(inner) = v.strip_prefix("linear(").and_then(|r| r.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').collect();
            if let [a, b] = parts.as_slice() {
                return Ok(Fill::Gradient(self.color(node, a)?, self.color(node, b)?));
            }
            return Err(self.err(
                node,
                format!("linear() takes two colors, like linear(#4f46e5, #7c3aed), not '{v}'"),
            ));
        }
        Ok(Fill::Solid(self.hex(node, v)?))
    }

    fn shadow(&self, node: XNode, s: &str) -> Result<Shadow, Error> {
        let v = s.trim();
        if v == "none" {
            return Ok(Shadow::default());
        }
        if let Some(name) = v.strip_prefix('$') {
            return self
                .shadows
                .get(name)
                .copied()
                .ok_or_else(|| self.err(node, format!("undefined shadow token '${name}'")));
        }
        match v.split_whitespace().collect::<Vec<_>>().as_slice() {
            [x, y, blur, color] => Ok(Shadow {
                x: self.number(node, "shadow", x)?,
                y: self.number(node, "shadow", y)?,
                blur: self.number(node, "shadow", blur)?,
                color: self.color(node, color)?,
            }),
            _ => Err(self.err(
                node,
                format!("shadow must be 'none', a $token or 'x y blur color', not '{v}'"),
            )),
        }
    }

    fn border(&self, node: XNode, s: &str) -> Result<(f32, [f32; 4]), Error> {
        let v = s.trim();
        if v == "none" {
            return Ok((0.0, [0.0; 4]));
        }
        match v.split_whitespace().collect::<Vec<_>>().as_slice() {
            [w, color] => {
                let w = self.number(node, "border", w)?;
                if w < 0.0 {
                    return Err(self.err(node, "border width cannot be negative"));
                }
                Ok((w, self.color(node, color)?))
            }
            _ => Err(self.err(
                node,
                format!("border must be 'none' or 'width color', like '1 #334155', not '{v}'"),
            )),
        }
    }
}

/// `!e`.
fn not(e: Expr) -> Expr {
    Expr::Not(Box::new(e))
}

/// `a && b`.
fn and(a: Expr, b: Expr) -> Expr {
    Expr::Bin(expr::BinOp::And, Box::new(a), Box::new(b))
}

/// An attribute name as written: `@click`, `:bg`.
fn decode(name: &str) -> String {
    let mut c = name.chars();
    match c.next() {
        Some(EVENT) => format!("@{}", c.as_str()),
        Some(BIND) => format!(":{}", c.as_str()),
        Some(SLOT) => format!("#{}", c.as_str()),
        _ => name.to_string(),
    }
}

/// Whether a layout element takes this attribute (so it can fall through).
fn is_element_attr(name: &str) -> bool {
    STYLE_ATTRS.contains(&name)
        || TEXT_STYLE_ATTRS.contains(&name)
        || ELEMENT_ATTRS.contains(&name)
        || INPUT_ATTRS.contains(&name)
        || INTERACTION_ATTRS.contains(&name)
}

/// snake_case: a-z, 0-9 and _.
fn valid_name(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && n != "_"
}

/// A prop given as text: a literal expression for it.
fn literal_prop(t: &str) -> Prop {
    let s = t.trim();
    let literal = s.strip_prefix('$').is_some_and(is_token_name)
        || parse_hex(s).is_some()
        || (!s.starts_with('+') && s.parse::<f32>().is_ok_and(f32::is_finite))
        || s == "true"
        || s == "false";
    let expr = if literal {
        s.to_string()
    } else {
        format!("'{}'", t.replace('\\', "\\\\").replace('\'', "\\'"))
    };
    Prop {
        expr,
        text: Some(t.to_string()),
    }
}

/// Where `}}` closes `{{`, in `s` (just after the `{{`): outside strings
/// and braces of its own.
fn close_of(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let (mut depth, mut quoted, mut i) = (0i32, false, 0);
    while i < b.len() {
        match b[i] {
            b'\\' if quoted => i += 1,
            b'\'' => quoted = !quoted,
            b'{' if !quoted => depth += 1,
            b'}' if !quoted && depth > 0 => depth -= 1,
            b'}' if !quoted && b.get(i + 1) == Some(&b'}') => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Replaces the props named in an expression with their values: a name on
/// its own (not after `.`, `$` or `#`, not called) becomes the value, in
/// parentheses unless it is a plain path.
fn subst_props(s: &str, props: &HashMap<String, Prop>) -> String {
    subst_words(s, props, false)
}

/// Like `subst_props`; with `calls`, a word followed by `(` is replaced too
/// (a component's own methods).
fn subst_words(s: &str, props: &HashMap<String, Prop>, calls: bool) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'\'' {
            let start = i;
            i += 1;
            while i < b.len() && b[i] != b'\'' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            out.push_str(&s[start..i]);
            continue;
        }
        if c == b'$' || c == b'#' {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-' || b[i] == b'_') {
                i += 1;
            }
            out.push_str(&s[start..i]);
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                i += 1;
            }
            out.push_str(&s[start..i]);
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &s[start..i];
            let after_dot = s[..start].trim_end().ends_with('.');
            let called = s[i..].trim_start().starts_with('(');
            match props.get(word) {
                Some(p) if !after_dot && (calls || !called) => {
                    let path = !p.expr.is_empty()
                        && p.expr
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.');
                    if path {
                        out.push_str(&p.expr);
                    } else {
                        out.push('(');
                        out.push_str(&p.expr);
                        out.push(')');
                    }
                }
                _ => out.push_str(word),
            }
            continue;
        }
        let ch = s[i..].chars().next().expect("in bounds");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// What `v-for` items offer: `pub` fields and `pub fn x(&self) -> T`.
/// An item's `pub` `Vec` fields: name, item type and max.
fn item_lists(it: &rust::Struct) -> Vec<(String, String, Option<usize>)> {
    it.fields
        .iter()
        .filter(|f| f.public)
        .filter_map(|f| match &f.ty {
            RustTy::List(t) => Some((f.name.clone(), t.clone(), f.max)),
            _ => None,
        })
        .collect()
}

fn item_members(it: &rust::Struct) -> Vec<Member> {
    let mut out = Vec::new();
    for f in it.fields.iter().filter(|f| f.public) {
        if let Some((ty, access)) = var_type(&f.ty) {
            out.push(Member {
                name: f.name.clone(),
                ty,
                access,
                call: false,
            });
        }
    }
    for m in &it.methods {
        if m.public && m.mutable == Some(false) && m.args.is_empty() {
            if let Some((ty, access)) = m.ret.as_ref().and_then(var_type) {
                if !out.iter().any(|x| x.name == m.name) {
                    out.push(Member {
                        name: m.name.clone(),
                        ty,
                        access,
                        call: true,
                    });
                }
            }
        }
    }
    out
}

fn fill_pair(f: Fill) -> ([f32; 4], [f32; 4]) {
    match f {
        Fill::Solid(c) => (c, c),
        Fill::Gradient(a, b) => (a, b),
    }
}

/// `{expr}` -> `expr`: how `raw` hands back a bound attribute.
/// Width and height of a PNG or JPEG, from its header.
fn picture_size(b: &[u8]) -> Option<(f32, f32)> {
    let be16 = |i: usize| Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as f32);
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        let be32 = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as f32);
        return Some((be32(16)?, be32(20)?));
    }
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marker = b[i + 1];
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            return Some((be16(i + 7)?, be16(i + 5)?));
        }
        i += 2 + be16(i + 2)? as usize;
    }
    None
}

/// An `<img>` with a file and no size takes the picture's; given one side,
/// the other keeps its shape.
fn size_image(n: &mut Node, natural: Option<(f32, f32)>) {
    let Some((w, h)) = natural else { return };
    match (&n.width, &n.height) {
        (Width::Auto, Height::Auto) => {
            n.width = Width::Px(w);
            n.height = Height::Px(h);
        }
        (Width::Px(pw), Height::Auto) => n.height = Height::Px(pw * h / w.max(1.0)),
        (Width::Auto, Height::Px(ph)) => n.width = Width::Px(ph * w / h.max(1.0)),
        (_, Height::Auto) => n.height = Height::Px(h),
        _ => {}
    }
}

/// Whether `e` reads state variable `var`.
fn mentions(e: &Expr, var: usize) -> bool {
    match e {
        Expr::Ref(Sym::Var(v)) => *v == var,
        Expr::Not(a) | Expr::Neg(a) => mentions(a, var),
        Expr::Bin(_, a, b) => mentions(a, var) || mentions(b, var),
        Expr::If(c, a, b) => mentions(c, var) || mentions(a, var) || mentions(b, var),
        Expr::Call(_, args) => args.iter().any(|a| mentions(a, var)),
        Expr::Match(x, arms, other) => {
            mentions(x, var)
                || mentions(other, var)
                || arms
                    .iter()
                    .any(|(p, v)| mentions(v, var) || p.iter().any(|p| mentions(p, var)))
        }
        _ => false,
    }
}

fn binding(s: &str) -> Option<&str> {
    s.trim().strip_prefix('{').and_then(|r| r.strip_suffix('}'))
}

fn is_token_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// `surface-2` -> `SURFACE_2`.
pub fn const_name(s: &str) -> String {
    s.to_ascii_uppercase().replace('-', "_")
}

/// Parses `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` into sRGB floats.
pub fn parse_hex(s: &str) -> Option<[f32; 4]> {
    let h = s.trim().strip_prefix('#')?;
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let nib = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|v| v * 17);
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let rgba = match h.len() {
        3 => [nib(0)?, nib(1)?, nib(2)?, 255],
        4 => [nib(0)?, nib(1)?, nib(2)?, nib(3)?],
        6 => [byte(0)?, byte(2)?, byte(4)?, 255],
        8 => [byte(0)?, byte(2)?, byte(4)?, byte(6)?],
        _ => return None,
    };
    Some(rgba.map(|v| v as f32 / 255.0))
}
