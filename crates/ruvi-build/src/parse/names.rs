//! The words of the `.rui` language: which attributes and tags there are,
//! names that are taken, defaults and limits. Keep the editor's `schema.js`
//! in step.

pub(super) const STYLE_ATTRS: &[&str] = &[
    "left",
    "top",
    "right",
    "bottom",
    "position",
    "align-self",
    "grow",
    "span",
    "aspect",
    "cols",
    "border-top",
    "border-right",
    "border-bottom",
    "border-left",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "overflow",
    "child-radius",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "margin",
    "gap",
    "gap-x",
    "gap-y",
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
    "hover-text",
    "hover-opacity",
    "hover-scale",
    "press-scale",
    "hover-lift",
    "ripple",
    "opacity",
    "animate",
    "arc",
];
pub(super) const TEXT_STYLE_ATTRS: &[&str] = &[
    "size",
    "color",
    "weight",
    "wrap",
    "text-align",
    "font",
    "underline",
    "strike",
    "italic",
    "case",
    "lines",
    "leading",
    "align-self",
    "span",
];
/// Attributes every layout element takes besides its style.
pub(super) const ELEMENT_ATTRS: &[&str] = &[
    "id",
    "class",
    "v-if",
    "v-else-if",
    "v-else",
    "v-show",
    "v-for",
    "virtual",
    "no-ripple",
    "no-animation",
];
/// What a screen reader is told about an element.
pub(super) const ARIA_ATTRS: &[&str] = &[
    "role",
    "aria-label",
    "aria-checked",
    "aria-selected",
    "aria-expanded",
    "aria-hidden",
    "aria-valuenow",
    "aria-valuemin",
    "aria-valuemax",
    "aria-description",
    "aria-invalid",
    "aria-readonly",
];
/// `role="..."`, and its `ruvi::Role`.
pub(super) const ROLES: &[(&str, &str)] = &[
    ("button", "Button"),
    ("link", "Link"),
    ("checkbox", "Checkbox"),
    ("switch", "Switch"),
    ("radio", "Radio"),
    ("radiogroup", "RadioGroup"),
    ("tab", "Tab"),
    ("tablist", "TabList"),
    ("tabpanel", "TabPanel"),
    ("menu", "Menu"),
    ("menuitem", "MenuItem"),
    ("combobox", "Combobox"),
    ("listbox", "Listbox"),
    ("option", "Option"),
    ("slider", "Slider"),
    ("progressbar", "Progressbar"),
    ("dialog", "Dialog"),
    ("alertdialog", "AlertDialog"),
    ("alert", "Alert"),
    ("status", "Status"),
    ("tooltip", "Tooltip"),
    ("heading", "Heading"),
    ("img", "Img"),
    ("list", "List"),
    ("listitem", "ListItem"),
    ("tree", "Tree"),
    ("treeitem", "TreeItem"),
    ("table", "Table"),
    ("row", "Row"),
    ("cell", "Cell"),
    ("columnheader", "ColumnHeader"),
    ("group", "Group"),
    ("toolbar", "Toolbar"),
    ("navigation", "Navigation"),
    ("search", "Search"),
];
/// What a box with `v-model` also takes.
pub(super) const INPUT_ATTRS: &[&str] = &[
    "v-model",
    "@submit",
    "@change",
    "@focus",
    "@blur",
    "maxlength",
    "autofocus",
    "multiline",
    "caret",
    "readonly",
    "accept",
    "debounce",
];
pub(super) const UI_ATTRS: &[&str] = &[
    "title",
    "app-id",
    "icon",
    "width",
    "height",
    "min-width",
    "min-height",
    "bg",
    "resizable",
    "focus-color",
    "no-ripple",
    "no-animation",
];
pub(super) const BUILTIN_TAGS: &[&str] = &[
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
    "line",
    "scroll",
    "row",
    "col",
    "box",
    "text",
];
/// Declarations allowed directly in `<ui>` and `<module>`.
pub(super) const DECL_TAGS: &[&str] = &["import", "rscript", "style", "component", "template"];
/// Upper bound on a list's `max`, to keep the box arrays sane.
pub(super) const MAX_LIST: usize = 10_000;
/// How deep `v-for`s go in one another; `ruvi::layout::Cx::at` has this many.
pub(super) const MAX_LISTS: usize = 8;
/// The most row slots a list inside a list may have in all (outer max
/// times inner max).
pub(super) const MAX_NESTED: usize = 4000;
/// The same for a list in a virtual list's rows: the cells of a table.
pub(super) const MAX_CELLS: usize = 8000;
/// Rows a virtual list keeps: enough to fill a tall window with short rows.
pub(super) const VIRTUAL_SLOTS: usize = 64;
/// Elements in one another, those of components included.
pub(super) const MAX_NESTING: usize = 200;
/// Elements in all: more means components that use each other over and over.
pub(super) const MAX_ELEMENTS: usize = 100_000;
/// Components nested deeper than this are taken to be recursive.
pub(super) const MAX_DEPTH: usize = 32;
pub(super) const INTERACTION_ATTRS: &[&str] = &[
    "hover-bg",
    "press-bg",
    "hover-shadow",
    "hover-border",
    "hover-text",
    "hover-opacity",
    "hover-scale",
    "press-scale",
    "hover-lift",
    "ripple",
    "@click",
    "@drag",
    "@drag.parent",
    "@contextmenu",
];
/// The keys of `@keydown.<key>`, besides letters and digits.
pub(super) const KEYS: &[&str] = &[
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "page-up",
    "page-down",
    "enter",
    "space",
    "esc",
    "delete",
    "backspace",
    "insert",
    "tab",
];

/// Before a key's name for the runtime: its handler comes before typing.
pub(super) const CAPTURE: &str = "capture:";
/// What the runtime adds to a weight for the monospace font (`ruvi::MONO`).
pub(super) const MONO: u16 = 1000;
/// And for slanted text (`ruvi::ITALIC`).
pub(super) const ITALIC: u16 = 2000;

pub(super) const DEFAULT_TEXT_SIZE: f32 = 16.0;
pub(super) const DEFAULT_TEXT_COLOR: [f32; 4] = [0.973, 0.980, 0.988, 1.0];
/// The color of a plain `ripple`.
pub(super) const DEFAULT_RIPPLE: [f32; 4] = [1.0, 1.0, 1.0, 0.22];

/// Names the generated `UiState` already uses, plus keywords.
/// How deep stores and items can be in each other.
pub(super) const MAX_PARTS: usize = 8;

pub(super) const RESERVED: &[&str] = &[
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
pub(super) const EVENT: char = '\u{C0}';
pub(super) const BIND: char = '\u{C1}';
/// `#name` on a `<template>` filling a named slot.
pub(super) const SLOT: char = '\u{C2}';

/// `v-slot:name`, the long way to write `#name`.
pub(super) const V_SLOT: &str = "v-slot";

/// Attributes that can't follow state, so `:key="1 color"` just fills in props.
pub(super) const TEXT_BOUND: &[&str] = &[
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
pub(super) const COLOR_PROPS: &[&str] = &["color", "text_color", "tone", "fg", "bg", "track"];

/// Every file is a list of sections (`<import>`, `<rscript>`, `<style>`,
/// `<component>`, `<template>`), as in a Vue single-file component. XML
/// wants one root, so the text is wrapped in this before parsing.
pub(super) const WRAP: &str = "<ruvi-file>";
