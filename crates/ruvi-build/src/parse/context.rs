//! [`Ctx`]: everything known while a document is read, which every module of
//! the parser adds to, and errors at the right line.

use super::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

pub(super) enum Fill {
    Solid([f32; 4]),
    Gradient([f32; 4], [f32; 4]),
}

/// A `<component>`: one root element, and props with optional defaults.
pub(super) struct ComponentDef<'a, 'input> {
    pub(super) root: XNode<'a, 'input>,
    pub(super) props: Vec<(String, Option<String>)>,
    /// The Rust type of each prop declared with `#[derive(ruvi::Props)]`,
    /// to check values written at the use site.
    pub(super) types: HashMap<String, RustTy>,
    /// Events it sends with `$emit('name')`, handled at the use site.
    pub(super) emits: Vec<rust::Event>,
    /// The props it changes itself, with `@click="open = !open"` or by
    /// giving them to another component's `v-model`.
    pub(super) sets: HashSet<String>,
    /// The names of its `<slot>`s.
    pub(super) slots: Vec<String>,
    /// `#[ruvi(from = "table")]`: the components around whose prop of the
    /// same name each of these takes when it isn't given.
    pub(super) from: HashMap<String, Vec<String>>,
    /// `#[ruvi(each = "carousel-slide.name")]`: the element, and which of
    /// its attributes.
    pub(super) each: HashMap<String, (String, String)>,
    /// The props with `#[ruvi(start)]`.
    pub(super) starts: HashSet<String>,
}

/// A component's `#[derive(ruvi::Props)]` fields and `#[derive(ruvi::Emits)]`
/// events, from its `<rscript>`, like Vue's `defineProps` and `defineEmits`.
#[derive(Clone, Default)]
pub(super) struct Declared {
    pub(super) props: Option<Vec<rust::Field>>,
    pub(super) emits: Option<Vec<rust::Event>>,
}

/// A prop's value: expression source, and its text when given statically.
#[derive(Clone)]
pub(super) struct Prop {
    pub(super) expr: String,
    pub(super) text: Option<String>,
    /// What the component changes when it sets the prop. `None`: it can't.
    pub(super) writer: Option<Writer>,
    /// For an `Option`: whether it wasn't given, which `label.is_some()`
    /// tells.
    pub(super) missing: Option<bool>,
}

impl Prop {
    /// Given with `:name="expr"`.
    pub(super) fn bound(expr: String) -> Prop {
        Prop {
            expr,
            text: None,
            writer: None,
            missing: None,
        }
    }
}

/// What a change of a prop goes to: what `v-model` binds, and the use
/// site's `@update:name` handlers.
#[derive(Clone, Default)]
pub(super) struct Writer {
    pub(super) target: Option<Target>,
    pub(super) updates: Vec<Handler>,
    /// `v-model.trim`.
    pub(super) trim: bool,
}

/// An attribute: its name as written (`bg`, `:bg`, `@click`, `v-if`), its
/// value, and whether it fell through from a component's use site (then any
/// props in it were already filled in).
#[derive(Clone)]
pub(super) struct Attr {
    pub(super) name: String,
    pub(super) value: String,
    pub(super) outer: bool,
    /// `v-model.trim`: the name is without the `.trim`.
    pub(super) trim: bool,
    /// An event handler from a use site, parsed there (its names and
    /// `$emit`s mean what they mean where it was written).
    pub(super) action: Option<Action>,
}

/// A component being expanded.
pub(super) struct Frame<'a, 'input> {
    pub(super) props: HashMap<String, Prop>,
    /// The use site; its children fill `<slot/>`.
    pub(super) site: XNode<'a, 'input>,
    /// The component's root element, which gets `fallthrough`.
    pub(super) root: XNode<'a, 'input>,
    /// Use-site attributes that are not props, as in Vue.
    pub(super) fallthrough: Vec<Attr>,
    /// The store holding this use's own state, if the component has one.
    pub(super) local: Option<usize>,
    /// Its events, and the handlers the use site gave (parsed there).
    pub(super) emits: Vec<rust::Event>,
    pub(super) events: HashMap<String, Handler>,
    /// What the use site gives for each slot: the element whose children
    /// they are. A slot that isn't here shows its fallback.
    pub(super) slots: HashMap<String, XNode<'a, 'input>>,
    /// Its `rules` and `lazy-rules`, for the field in it with
    /// `rules="$rules"`.
    pub(super) rules: Option<(String, String)>,
    /// Unlike every other component's, also one used before.
    pub(super) id: usize,
}

/// A use site's handler of a component's event.
#[derive(Clone)]
pub(super) struct Handler {
    pub(super) action: Action,
    /// The event's values, which the action may read as `$event`.
    pub(super) values: Vec<Payload>,
}

/// `$event` in the handler of an event with a value: the local `ev<n>`.
#[derive(Clone)]
pub(super) struct Payload {
    pub(super) n: usize,
    pub(super) ty: ValTy,
}

/// `v-for="(item, i) in store.list"` being expanded.
#[derive(Clone)]
pub(super) struct Alias {
    pub(super) item: String,
    pub(super) index: Option<String>,
    pub(super) list: usize,
    /// `:key="t.id"`, as code: `.id`.
    pub(super) key: Option<String>,
    /// The component it is written in (`Frame::id`), or 0 for the page:
    /// names in others can be the same.
    pub(super) frame: usize,
    /// Unlike every other `v-for`'s; see `row_mark`.
    pub(super) id: usize,
    /// `v-by="v in shown"`: `v`, which is in the same row.
    pub(super) by: Option<Box<Alias>>,
}

/// How the parent lays out its children, which a `v-for` list follows.
#[derive(Clone, Copy)]
pub(super) struct Flow {
    pub(super) row: bool,
    pub(super) gap: f32,
    pub(super) align: Align,
    pub(super) wrap: bool,
    pub(super) line_gap: f32,
    /// A grid, which has cells for them.
    pub(super) grid: bool,
    /// They take the height of their line.
    pub(super) stretch: bool,
    /// From the right to the left, or from the bottom up.
    pub(super) reverse: bool,
}

impl Flow {
    /// One under the other, without a gap.
    pub(super) const PLAIN: Flow = Flow {
        row: false,
        gap: 0.0,
        align: Align::Start,
        wrap: false,
        line_gap: 0.0,
        grid: false,
        stretch: false,
        reverse: false,
    };

    /// What `flex-1` and `items-stretch` mean for a child in this parent.
    pub(super) fn fit(&self, n: &mut Node, aligned: bool) {
        let own = matches!(n.kind, NodeKind::Container(_));
        let lines = self.row || self.grid;
        let fills = n.grow && !lines || self.stretch && lines;
        if n.free.is_none() && own && n.height == Height::Auto && fills {
            n.height = Height::Fill;
        }
        if n.grow && self.row && n.width == Width::Fit {
            n.width = Width::Auto;
        }
        n.wide = aligned && !self.row;
        for (_, a) in &mut n.alts {
            self.fit(a, aligned);
        }
    }
}

/// `divide-x` and `divide-y`.
#[derive(Clone)]
pub(super) struct Divide {
    /// Its lines left and above: their width and color.
    pub(super) lines: [Option<(f32, [f32; 4])>; 2],
    /// Whether one before it shows.
    pub(super) after: Expr,
}

/// An event of the runtime's that says what happened.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Told {
    Drag,
    Scroll,
    Resize,
    Visible,
    /// `@drag-files`.
    Held,
    Wheel,
    Pan,
    Swipe,
    Timer,
}

impl Told {
    pub(super) fn by(key: &str) -> Option<Told> {
        match key {
            "@drag" | "@drag.parent" => Some(Told::Drag),
            "@scroll" => Some(Told::Scroll),
            "@resize" => Some(Told::Resize),
            "@visible" => Some(Told::Visible),
            "@drag-files" => Some(Told::Held),
            "@wheel" => Some(Told::Wheel),
            "@timer" => Some(Told::Timer),
            _ => match key.split('.').next() {
                Some("@pan") => Some(Told::Pan),
                Some("@swipe") => Some(Told::Swipe),
                _ => None,
            },
        }
    }

    /// The fields of its `$event`, and whether each is true or false instead
    /// of a number. `direction` is a text.
    pub(super) fn fields(self) -> &'static [(&'static str, bool)] {
        match self {
            Told::Drag => &[
                ("x", false),
                ("y", false),
                ("start", true),
                ("dx", false),
                ("dy", false),
                ("end", true),
                ("set", true),
            ],
            Told::Scroll => &[
                ("x", false),
                ("y", false),
                ("dx", false),
                ("dy", false),
                ("down", true),
                ("turn", false),
                ("size", false),
                ("max", false),
                ("at", false),
            ],
            Told::Resize => &[("w", false), ("h", false)],
            Told::Visible | Told::Held => &[("", true)],
            Told::Wheel => &[("x", false), ("y", false), ("focus", true)],
            Told::Pan => &[
                ("x", false),
                ("y", false),
                ("dx", false),
                ("dy", false),
                ("start", true),
                ("end", true),
                ("direction", false),
            ],
            Told::Swipe => &[("x", false), ("y", false), ("direction", false)],
            Told::Timer => &[("passed", false), ("still", true)],
        }
    }

    fn says(self) -> &'static str {
        match self {
            Told::Drag => "a drag has $event.x and $event.y (0 to 1 across the box), $event.dx and $event.dy (pixels since the last one), $event.start and $event.end (true when it begins and ends) and $event.set (a screen reader sets it: x and y are both how far from the smallest to the largest)",
            Told::Scroll => "@scroll has $event.x and $event.y (how far it is scrolled), $event.dx and $event.dy (since the last one), $event.down (true on the way to the end), $event.turn (where it last turned round), $event.size (how much shows), $event.max (how far it can go) and $event.at (how far this element is below the top of what shows)",
            Told::Resize => "@resize has $event.w and $event.h",
            Told::Visible => "@visible has only $event, which is true when it came into view",
            Told::Held => "@drag-files has only $event, which is true while files are held over the window",
            Told::Wheel => "@wheel has $event.x and $event.y (how far it turned, in pixels) and $event.focus (true while the element has the keyboard)",
            Told::Pan => "@pan has $event.x and $event.y (how far from where it began, in pixels), $event.dx and $event.dy (since the last time), $event.direction ('left', 'right', 'up' or 'down'), $event.start and $event.end (true when it begins and ends)",
            Told::Timer => "@timer has $event.passed (the seconds since it began or last ran) and $event.still (true when nothing should move: people can ask for that)",
            Told::Swipe => "@swipe has $event.direction ('left', 'right', 'up' or 'down'), $event.x and $event.y (how far it went, in pixels)",
        }
    }

    /// What `$event.y` is.
    pub(super) fn field(self, name: &str) -> Result<(Sym, VarType), String> {
        let short = name.strip_prefix('.').unwrap_or(name);
        let found = self.fields().iter().find(|(f, _)| *f == short);
        let Some(&(field, flag)) = found else {
            return Err(format!("$event{name}: {}", self.says()));
        };
        let field = if matches!(self, Told::Visible | Told::Held) || short == "focus" {
            "visible"
        } else {
            field
        };
        if field == "direction" {
            return Ok((Sym::Event("way"), VarType::String));
        }
        let ty = if flag { VarType::Bool } else { VarType::F32 };
        Ok((Sym::Event(field), ty))
    }
}

/// What an element's classes set, and which class or utility set each.
pub(super) type ClassAttrs = (HashMap<String, String>, HashMap<String, String>);

/// A container's layout, at one breakpoint.
pub(super) struct Layout {
    pub(super) row: bool,
    pub(super) wrap: bool,
    pub(super) gap: f32,
    pub(super) line_gap: f32,
    pub(super) cols: usize,
    pub(super) tracks: Vec<Track>,
    pub(super) least: f32,
    pub(super) reverse: bool,
    pub(super) stretch: bool,
    pub(super) grow: bool,
    pub(super) align_self: Option<Align>,
    pub(super) cell: Cell,
    pub(super) justify: Justify,
    pub(super) align: Align,
    pub(super) padding: Edges,
    pub(super) bind_gap: Option<Box<[Expr; 2]>>,
    pub(super) bind_padding: Option<Box<[Expr; 4]>>,
    pub(super) bind_places: Option<Box<[Expr; 2]>>,
    pub(super) margin: Edges,
    pub(super) width: Width,
    pub(super) height: Height,
    pub(super) min_width: f32,
    pub(super) max_width: Option<f32>,
    pub(super) min_height: f32,
    pub(super) max_height: Option<MaxHeight>,
    pub(super) hidden: bool,
    pub(super) free: Option<(Spot, Spot)>,
    pub(super) stay: Stay,
    pub(super) moves: Option<Box<[Expr; 3]>>,
}

impl Layout {
    pub(super) fn node(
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
                line_gap: self.line_gap,
                cols: self.cols,
                tracks: self.tracks,
                least: self.least,
                reverse: self.reverse,
                justify: self.justify,
                align: self.align,
                padding: self.padding,
                bind_gap: self.bind_gap,
                bind_padding: self.bind_padding,
                bind_places: self.bind_places,
                box_index,
                children,
            }),
            margin: self.margin,
            width: self.width,
            height: self.height,
            min_width: self.min_width,
            max_width: self.max_width,
            min_height: self.min_height,
            max_height: self.max_height,
            show: None,
            hidden: self.hidden,
            fixed: self.stay == Stay::Fixed,
            moves: self.moves,
            free: self.free,
            grow: self.grow,
            wide: false,
            align_self: self.align_self,
            cell: self.cell,
            alts: Vec::new(),
            boxes,
            texts,
        }
    }
}

/// A `<rscript>` body, cut out before the XML is parsed.
#[derive(Clone)]
pub(super) struct RawScript {
    /// Without its `import`s, which leave blanks.
    pub(super) code: String,
    pub(super) line: usize,
    pub(super) col: usize,
    pub(super) imports: Vec<Import>,
}

/// `import { btn, input } from "ruvi:kit";` at the top of an `<rscript>`, or
/// an `<import src="..."/>`.
#[derive(Clone)]
pub(super) struct Import {
    /// Where it is in the file.
    pub(super) line: u32,
    pub(super) col: u32,
    pub(super) what: Result<Wanted, String>,
}

/// What an import takes, and from where.
#[derive(Clone)]
pub(super) struct Wanted {
    pub(super) src: String,
    /// The components: none for all there are.
    pub(super) names: Vec<String>,
    /// Written in braces: `src` can be a folder.
    pub(super) braces: bool,
}

/// What `no-ripple` and `no-animation` around an element leave it.
#[derive(Clone, Copy)]
pub(super) struct Effects {
    pub(super) ripple: bool,
    pub(super) animation: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            ripple: true,
            animation: true,
        }
    }
}

/// The document and the node, and the window width laid out for.
pub(super) type KnownKey = (usize, usize, u32);

/// What was worked out about elements from their attributes.
#[derive(Default)]
pub(super) struct Known {
    pub(super) scope: KnownScope,
    pub(super) attrs: HashMap<KnownKey, Rc<Vec<Attr>>>,
    pub(super) names: HashMap<KnownKey, Rc<Vec<String>>>,
    pub(super) classes: HashMap<KnownKey, Rc<Result<ClassAttrs, String>>>,
}

/// Where it holds: as long as names mean the same.
#[derive(Default, PartialEq)]
pub(super) struct KnownScope {
    pub(super) frame: usize,
    pub(super) row: usize,
    pub(super) props: usize,
    pub(super) stores: usize,
    pub(super) input: Option<usize>,
}

/// An overlay that can be closed, while what is in it is parsed.
pub(super) struct Closing {
    /// `auto-close`: what every click inside does too.
    pub(super) inside: Option<Action>,
    /// What a click beside it does.
    pub(super) beside: Action,
    /// The menu of an item in the one before.
    pub(super) submenu: bool,
}

pub(super) struct Ctx<'a, 'input> {
    pub(super) docs: &'a [Document<'input>],
    pub(super) names: &'a [String],
    pub(super) paths: &'a [PathBuf],
    pub(super) raw_scripts: &'a [Vec<RawScript>],
    pub(super) load: Loader<'a>,
    pub(super) colors: HashMap<String, [f32; 4]>,
    /// What those are in each mode, and colors made of them.
    pub(super) palette: Palette,
    /// `<theme mode="auto">`.
    pub(super) mode: Option<String>,
    /// `<font>`s: the name, and the file.
    pub(super) fonts: Vec<(String, PathBuf)>,
    /// The names of those, each once, without `sans` and `mono`.
    pub(super) font_names: Vec<String>,
    /// Those of them that a text has, in the order of their numbers.
    pub(super) fonts_used: Vec<String>,
    /// The built-in icons that `<icon>`s show or can change to.
    pub(super) icons: RefCell<BTreeSet<char>>,
    /// The `path` of every `<route>`, and what each fixed `to` opens, with an
    /// error for when there is no such page.
    pub(super) routes: Vec<String>,
    pub(super) opened: RefCell<Vec<(String, Error)>>,
    /// `<icons>`: every icon of the app's own by name, and its file.
    pub(super) own_icons: BTreeMap<String, PathBuf>,
    /// Those of them that are shown: the name, and what was read.
    pub(super) own_used: RefCell<Vec<(String, crate::svg::Glyph)>>,
    /// `<defaults for="notify" position="top">`, by component and prop.
    pub(super) defaults: HashMap<String, HashMap<String, String>>,
    /// `<defaults for="words">`.
    pub(super) words: Vec<(String, String)>,
    pub(super) forms: Vec<Form>,
    pub(super) checks: Vec<Check>,
    pub(super) watches: Vec<Action>,
    /// The form around what is parsed now.
    pub(super) form: Option<InForm>,
    pub(super) color_order: Vec<String>,
    pub(super) grads: HashMap<String, ([f32; 4], [f32; 4])>,
    pub(super) shadows: HashMap<String, Shadow>,
    pub(super) classes: HashMap<String, HashMap<String, String>>,
    pub(super) components: HashMap<String, ComponentDef<'a, 'input>>,
    pub(super) frames: Vec<Frame<'a, 'input>>,
    /// The components around what is parsed now, outermost first, with their
    /// props: also those in whose slots it is, whose frames are away.
    pub(super) around: Vec<(String, HashMap<String, Prop>)>,
    /// What the slot being filled gives to the page, `#row="{ item }"`.
    pub(super) slot_props: HashMap<String, Prop>,
    /// How often the names that `sub` fills in were replaced.
    pub(super) props_set: usize,
    /// See `Ctx::known`.
    pub(super) known: std::cell::RefCell<Known>,
    /// Components and `v-for`s so far, for their ids.
    pub(super) used: usize,
    pub(super) stores: Vec<Store>,
    /// Each store's methods, for checking actions.
    pub(super) methods: Vec<Vec<rust::Method>>,
    pub(super) vars: Vec<Var>,
    pub(super) lists: Vec<ListDef>,
    pub(super) getters: Vec<Getter>,
    pub(super) scripts: Vec<Script>,
    pub(super) linked: Vec<PathBuf>,
    /// Pictures that state can show by `embedded:0` and so on.
    pub(super) embeds: Vec<PathBuf>,
    /// The `v-for` whose template is being parsed.
    pub(super) alias: Option<Alias>,
    /// In a nested `v-for`: the names of those around it, outermost first.
    pub(super) outer: Vec<Alias>,
    /// How many copies of what is parsed now the lists around it make.
    pub(super) room: usize,
    /// The element with that `v-for`, while it is parsed as the template.
    pub(super) for_node: Option<XNode<'a, 'input>>,
    /// The element being parsed once for each number of its `v-for`.
    pub(super) counting: Option<XNode<'a, 'input>>,
    /// In a virtual list's rows, at any depth.
    pub(super) in_virtual: bool,
    /// Tokens, classes and components the app declares itself: the built-in
    /// kit's ones with these names are skipped, so the app's win.
    pub(super) overrides: HashSet<(&'static str, String)>,
    /// The app file's own `ref` state, which its template reads by bare name.
    pub(super) root_local: Option<usize>,
    /// Every struct in the scripts.
    pub(super) structs: Vec<rust::Struct>,
    /// A component file's own store, by document: made once per use.
    pub(super) local_stores: HashMap<String, rust::Struct>,
    /// What components declare in their `<rscript>`: `Props` and `Emits`.
    pub(super) declared: HashMap<String, Declared>,
    /// Checking one file on its own, and it is a component (its template
    /// has props or emits, or its <rscript> declares them), not an app.
    pub(super) main_component: bool,
    /// State for the props a component changes when the use site doesn't
    /// give them, by component: made once per use.
    pub(super) owned: HashMap<String, rust::Struct>,
    /// How many instances of each component's state there are, for names.
    pub(super) instances: HashMap<String, usize>,
    /// Those there were when what is in a slot was first shown, by where it
    /// is: a file, a place in it, and the use of the component that has it.
    pub(super) filled: HashMap<(usize, (usize, usize)), HashMap<String, usize>>,
    /// Not 0 inside what a slot shows for the second time.
    pub(super) again: usize,
    /// `<overlay>`s found so far.
    pub(super) overlays: Vec<Overlay>,
    /// Those in the rows of the list being parsed.
    pub(super) apart: Vec<Apart>,
    /// How many `v-for`s are around the overlay being parsed, whose boxes
    /// aren't copied for their rows.
    pub(super) base: usize,
    /// The overlays being parsed that can be closed.
    pub(super) closing: Vec<Closing>,
    /// Virtual lists so far.
    pub(super) windows: usize,
    /// `<scroll>` areas so far.
    pub(super) scrolls: Vec<ScrollArea>,
    /// `overflow-hidden` boxes: each one's index and where its subtree ends.
    pub(super) clips: Vec<(usize, usize)>,
    /// The corner radius the element being parsed has from its parent's `*:rounded-…`.
    pub(super) child_radius: Option<f32>,
    /// The lines between it and the one before from its parent's `divide-y`.
    pub(super) divide: Option<Divide>,
    /// The effects the element being parsed may have.
    pub(super) effects: Effects,
    /// The first box of the `v-for` row being parsed.
    pub(super) row_box: usize,
    /// The event whose handler is being parsed, if it is one of the runtime's
    /// with an `$event`: `@drag`, `@scroll`.
    pub(super) told: std::cell::Cell<Option<Told>>,
    /// Parsing the handler of an event with values: what `$event` is.
    pub(super) payload: std::cell::RefCell<Vec<Payload>>,
    /// Handlers made so far, for their ids.
    pub(super) handlers: std::cell::Cell<usize>,
    /// The window width being laid out, for `md:` utilities (0: the base).
    pub(super) bp: std::cell::Cell<f32>,
    /// The `v-model` box being parsed, for `focused`.
    pub(super) cur_input: Option<usize>,
    pub(super) inputs: Vec<Input>,
    pub(super) autofocus: Option<usize>,
    pub(super) ids: HashSet<String>,
    pub(super) boxes: Vec<GenBox>,
    pub(super) texts: Vec<GenText>,
    /// Where each element was written, and which one is being parsed.
    pub(super) origins: Vec<Origin>,
    pub(super) origin: Option<usize>,
    /// How many elements what is parsed now is in.
    pub(super) nesting: usize,
}

impl<'a, 'input> Ctx<'a, 'input> {
    pub(super) fn new(
        docs: &'a [Document<'input>],
        names: &'a [String],
        paths: &'a [PathBuf],
        raw_scripts: &'a [Vec<RawScript>],
        load: Loader<'a>,
    ) -> Self {
        Self {
            docs,
            names,
            paths,
            raw_scripts,
            load,
            colors: HashMap::new(),
            palette: Palette::default(),
            mode: None,
            fonts: Vec::new(),
            font_names: Vec::new(),
            fonts_used: Vec::new(),
            icons: RefCell::default(),
            routes: Vec::new(),
            opened: RefCell::default(),
            own_icons: BTreeMap::new(),
            own_used: RefCell::default(),
            defaults: HashMap::new(),
            words: Vec::new(),
            forms: Vec::new(),
            checks: Vec::new(),
            watches: Vec::new(),
            form: None,
            color_order: Vec::new(),
            grads: HashMap::new(),
            shadows: HashMap::new(),
            classes: HashMap::new(),
            components: HashMap::new(),
            frames: Vec::new(),
            around: Vec::new(),
            slot_props: HashMap::new(),
            used: 0,
            props_set: 0,
            known: Default::default(),
            stores: Vec::new(),
            methods: Vec::new(),
            vars: Vec::new(),
            lists: Vec::new(),
            getters: Vec::new(),
            scripts: Vec::new(),
            linked: Vec::new(),
            embeds: Vec::new(),
            alias: None,
            outer: Vec::new(),
            room: 1,
            for_node: None,
            counting: None,
            in_virtual: false,
            overrides: HashSet::new(),
            bp: std::cell::Cell::new(0.0),
            handlers: std::cell::Cell::new(0),
            told: std::cell::Cell::new(None),
            row_box: 0,
            payload: std::cell::RefCell::new(Vec::new()),
            owned: HashMap::new(),
            windows: 0,
            scrolls: Vec::new(),
            clips: Vec::new(),
            child_radius: None,
            divide: None,
            effects: Effects::default(),
            overlays: Vec::new(),
            apart: Vec::new(),
            base: 0,
            closing: Vec::new(),
            structs: Vec::new(),
            root_local: None,
            local_stores: HashMap::new(),
            declared: HashMap::new(),
            main_component: false,
            instances: HashMap::new(),
            filled: HashMap::new(),
            again: 0,
            cur_input: None,
            inputs: Vec::new(),
            autofocus: None,
            ids: HashSet::new(),
            boxes: Vec::new(),
            texts: Vec::new(),
            origins: Vec::new(),
            origin: None,
            nesting: 0,
        }
    }

    /// Why store `s` has no usable `name`, with what it does have.
    pub(super) fn no_member(&self, s: usize, name: &str, ty: &str) -> String {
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

    pub(super) fn doc_of(&self, node: XNode) -> usize {
        self.docs
            .iter()
            .position(|d| std::ptr::eq(d, node.document()))
            .unwrap_or(0)
    }

    /// True for a declaration of the built-in kit that the app replaces.
    pub(super) fn overridden(&self, node: XNode, kind: &'static str, name: &str) -> bool {
        self.names[self.doc_of(node)].starts_with("ruvi:")
            && self.overrides.contains(&(kind, name.to_string()))
    }

    /// Notes where `node` was written, for the dev tools, and makes it the
    /// element being parsed. Returns the one around it, to go back to.
    pub(super) fn enter(&mut self, node: XNode) -> Option<usize> {
        let i = self.doc_of(node);
        let pos = self.docs[i].text_pos_at(node.range().start);
        let (line, col) = place(pos.row, pos.col);
        self.origins.push(Origin {
            tag: node.tag_name().name().to_string(),
            file: self.names[i].clone(),
            line,
            col,
            parent: self.origin,
            layout: Vec::new(),
        });
        self.origin.replace(self.origins.len() - 1)
    }

    pub(super) fn err(&self, node: XNode, message: impl Into<String>) -> Error {
        let message = as_written(&message.into());
        let i = self.doc_of(node);
        // Inside a built-in component: point at where the app used it.
        if self.names[i].starts_with("ruvi:") {
            if let Some(f) = self
                .frames
                .iter()
                .rev()
                .find(|f| !self.names[self.doc_of(f.site)].starts_with("ruvi:"))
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

    pub(super) fn rust_err(file: &str, line: usize, message: impl Into<String>) -> Error {
        Error::Schema {
            file: file.to_string(),
            line: line as u32,
            col: 1,
            message: message.into(),
        }
    }
}

/// Source with the parser's own marks in it, as it was written, for messages.
pub(super) fn as_written(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match c {
            expr::LT => out.push('<'),
            expr::AMP => out.push('&'),
            expr::PROP | expr::ROW => {
                let name = rest.trim_start_matches(|c: char| c.is_ascii_digit());
                rest = name.strip_prefix('_').unwrap_or(name);
            }
            c => out.push(c),
        }
    }
    out
}
