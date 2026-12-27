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
    "col-start",
    "col-offset",
    "row-span",
    "order",
    "margin-auto",
    "shrink",
    "z",
    "translate-x",
    "translate-y",
    "scale",
    "cursor",
    "border-style",
    "ring",
    "ring-offset",
    "divide-x",
    "divide-y",
    "aspect",
    "cols",
    "min-col",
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
    "animate-delay",
    "arc",
    "arc-from",
    "arc-back",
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
    "col-start",
    "col-offset",
    "row-span",
    "order",
    "margin-auto",
    "shrink",
    "tracking",
];
/// Those that can differ from one window width to another: where a label is.
pub(super) const PLACE_ATTRS: [&str; 9] = [
    "align-self",
    "span",
    "col-start",
    "col-offset",
    "row-span",
    "order",
    "margin-auto",
    "shrink",
    "hidden",
];
/// And how a box is laid out.
pub(super) const LAYOUT_ATTRS: [&str; 36] = [
    "align-self",
    "span",
    "col-start",
    "col-offset",
    "row-span",
    "order",
    "margin-auto",
    "shrink",
    "hidden",
    "dir",
    "grow",
    "aspect",
    "cols",
    "min-col",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "margin",
    "gap",
    "gap-x",
    "gap-y",
    "align",
    "justify",
    "wrap",
    "left",
    "top",
    "right",
    "bottom",
];
/// The most columns with widths of their own; `ruvi::layout` has room for
/// this many.
pub(super) const MAX_COLS: usize = 24;
/// And the most that are all as wide.
pub(super) const MAX_ALIKE: usize = 64;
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
    "v-by",
    "v-watch",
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
/// What `justify` and `align` can switch between.
pub(super) const JUSTIFY: &[&str] = &["start", "center", "end", "between", "around", "evenly"];
pub(super) const ALIGN: &[&str] = &["start", "center", "end", "baseline"];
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
    ("form", "Form"),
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
    "mask",
    "fill-mask",
    "reverse-fill-mask",
    "unmasked-value",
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
    "frameless",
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
/// Columns of a `<data-table>`, if the list doesn't say: rows times columns
/// have to stay below those.
pub(super) const MAX_COLUMNS: usize = 16;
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
    "href",
    "to",
    "@click",
    "@drag",
    "@drag.parent",
    "@contextmenu",
];
/// What an `href` may begin with, as `ruvi::open_url` has it.
pub(super) const LINKS: [&str; 4] = ["https://", "http://", "mailto:", "tel:"];
/// Events that tell where an element is, not what is done to it.
pub(super) const WATCH_ATTRS: &[&str] = &[
    "@scroll",
    "@resize",
    "@visible",
    "@mouseenter",
    "@mouseleave",
    "@drop-files",
    "@drag-files",
    "@wheel",
    "@focus",
    "@blur",
    "@timer",
    "@loading",
];
/// What goes with `@timer`: the seconds, and what makes it start over.
pub(super) const TIMER_ATTRS: &[&str] = &["timer", "timer-key"];
/// Events for what a finger or the mouse does with an element. `@pan` and
/// `@swipe` may say which ways, `@hold` how long.
pub(super) const GESTURE_ATTRS: &[&str] =
    &["@pan", "@swipe", "@hold", "@dblclick", "@click.repeat"];
/// The ways of a gesture, as `ruvi::Watches` has them.
const WAYS: &[(&str, u8)] = &[
    ("left", 1),
    ("right", 2),
    ("up", 4),
    ("down", 8),
    ("horizontal", 3),
    ("vertical", 12),
];

/// `@pan.left`, `@hold.800`: what `ruvi::Watches` calls it. `None`: it is no
/// gesture.
pub(super) fn gesture(name: &str) -> Option<Result<String, String>> {
    let (base, how) = match name.split_once('.') {
        Some((base, how)) => (base, Some(how)),
        None => (name, None),
    };
    let what = match base {
        "@pan" => "Pan",
        "@swipe" => "Swipe",
        "@hold" => {
            let ms = how.map_or(Ok(600), |how| match how.parse::<u32>() {
                Ok(ms) if (100..=10_000).contains(&ms) => Ok(ms),
                _ => Err(format!(
                    "{base} may say how many milliseconds, from 100 to 10000, like @hold.800, not '{how}'"
                )),
            });
            return Some(ms.map(|ms| format!("Hold({ms})")));
        }
        "@dblclick" => {
            let fits = how.is_none();
            let wrong = || "@dblclick has nothing after it".into();
            return Some(fits.then(|| "Double".into()).ok_or_else(wrong));
        }
        "@click" => {
            let how = how?;
            let fits = how == "repeat";
            let wrong = || format!("@click has .repeat, not '.{how}'");
            return Some(fits.then(|| "Repeat".into()).ok_or_else(wrong));
        }
        _ => return None,
    };
    let Some(how) = how else {
        return Some(Ok(format!("{what}(15)")));
    };
    // `ruvi::Watches::EDGE`.
    let (how, edge) = match how.strip_suffix(".edge") {
        Some(way) if base == "@pan" => (way, 16),
        _ => (how, 0),
    };
    let way = WAYS.iter().find(|(w, _)| *w == how);
    let wrong = || {
        let all: Vec<_> = WAYS.iter().map(|(w, _)| format!("{base}.{w}")).collect();
        format!(
            "'{name}' is not a way it goes; there are {}",
            all.join(", ")
        )
    };
    Some(
        way.map(|(_, w)| format!("{what}({})", w + edge))
            .ok_or_else(wrong),
    )
}
/// The pointer's shapes, as `winit::window::CursorIcon` has them.
pub(super) const CURSORS: &[(&str, &str)] = &[
    ("default", "Default"),
    ("pointer", "Pointer"),
    ("text", "Text"),
    ("wait", "Wait"),
    ("progress", "Progress"),
    ("help", "Help"),
    ("move", "Move"),
    ("grab", "Grab"),
    ("grabbing", "Grabbing"),
    ("crosshair", "Crosshair"),
    ("not-allowed", "NotAllowed"),
    ("no-drop", "NoDrop"),
    ("copy", "Copy"),
    ("cell", "Cell"),
    ("context-menu", "ContextMenu"),
    ("vertical-text", "VerticalText"),
    ("all-scroll", "AllScroll"),
    ("col-resize", "ColResize"),
    ("row-resize", "RowResize"),
    ("ew-resize", "EwResize"),
    ("ns-resize", "NsResize"),
    ("nesw-resize", "NeswResize"),
    ("nwse-resize", "NwseResize"),
    ("zoom-in", "ZoomIn"),
    ("zoom-out", "ZoomOut"),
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
pub(super) const MONO: u32 = 1000;
/// And for slanted text (`ruvi::ITALIC`).
pub(super) const ITALIC: u32 = 2000;
/// And so many times for the entries of `ruvi::TRACKING`.
pub(super) const SPACED: u32 = 4000;
/// And so many times for the app's own fonts (`ruvi::NAMED`).
pub(super) const NAMED: u32 = 32_000;
/// The characters of the app's own icons: before those of the built-in ones,
/// and as many as Unicode leaves to anyone.
pub(super) const OWN_ICONS: std::ops::Range<u32> = 0xe000..0xf000;

pub(super) const DEFAULT_TEXT_SIZE: f32 = 16.0;
/// The same in light mode.
pub(super) const DEFAULT_TEXT_LIGHT: [f32; 4] = [0.059, 0.090, 0.165, 1.0];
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
/// The values of `tracking`, as in Tailwind: 0.05 and 0.025 of the letters'
/// size closer together, and 0.025, 0.05 and 0.1 further apart.
pub(crate) const TRACKING: [&str; 6] = ["tighter", "tight", "normal", "wide", "wider", "widest"];
