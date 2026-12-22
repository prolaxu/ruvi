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
//!
//! The modules, in the order a file is read:
//!
//! - `prepare`: source text to XML, and imports
//! - `document`: the top-level sections
//! - `stores`: stores from `<rscript>` structs
//! - `component`: components and their use sites
//! - `element`: the layout tree
//! - `list`: `v-for`
//! - `overlay`: `<overlay>`
//! - `input`: `v-model` text fields
//! - `action`: `@click` and other handlers
//! - `resolve`: names in expressions
//! - `attrs`: attributes, classes and values

use crate::expr::{self, Access, Resolve};
use crate::model::*;
use crate::rust::{self, Read, RustTy};
use crate::utility;
use crate::Error;
use roxmltree::{Document, Node as XNode};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

mod action;
mod attrs;
mod component;
mod document;
mod element;
mod input;
mod list;
mod overlay;
mod prepare;
mod resolve;
mod stores;

pub use attrs::{const_name, parse_hex};
// Helpers the modules share.
use attrs::*;
use component::*;
use prepare::*;
use resolve::*;
use stores::*;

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
    /// The Rust type of each prop declared with `#[derive(rui::Props)]`,
    /// to check values written at the use site.
    types: HashMap<String, RustTy>,
    /// Events it sends with `$emit('name')`, handled at the use site.
    emits: Vec<String>,
}

/// A component's `#[derive(rui::Props)]` fields and `#[derive(rui::Emits)]`
/// events, from its `<rscript>`, like Vue's `defineProps` and `defineEmits`.
#[derive(Clone, Default)]
struct Declared {
    props: Option<Vec<rust::Field>>,
    emits: Option<Vec<String>>,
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
    /// What components declare in their `<rscript>`: `Props` and `Emits`.
    declared: HashMap<String, Declared>,
    /// Checking one file on its own, and it is a component (its template
    /// has props or emits, or its <rscript> declares them), not an app.
    main_component: bool,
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
        declared: HashMap::new(),
        main_component: false,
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

/// Every file is a list of sections (`<import>`, `<rscript>`, `<style>`,
/// `<component>`, `<template>`), as in a Vue single-file component. XML
/// wants one root, so the text is wrapped in this before parsing.
const WRAP: &str = "<rui-file>";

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
}
