//! The validated UI tree that codegen turns into Rust.

pub use crate::expr::{Access, Expr, Sym};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarType {
    F32,
    Color,
    String,
    Bool,
}

impl VarType {
    pub fn name(self) -> &'static str {
        match self {
            VarType::F32 => "f32",
            VarType::Color => "color",
            VarType::String => "string",
            VarType::Bool => "bool",
        }
    }
}

/// A store field the UI can read: a `pub` field of a store struct.
#[derive(Clone, Debug)]
pub struct Var {
    pub name: String,
    pub ty: VarType,
    /// Index into `Ui::stores`.
    pub store: usize,
    pub access: Access,
    /// A `String` field, which `v-model` can edit.
    pub editable: bool,
}

/// What an assignment or a text box changes: a store's field, or a field of
/// the item of a `v-for` row.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// `Sym::Var` or `Sym::Item`.
    pub sym: Sym,
    pub ty: VarType,
    pub access: Access,
    /// A `String` field (not a `&str`).
    pub editable: bool,
}

/// What an event carries, or a method takes.
#[derive(Clone, Debug, PartialEq)]
pub enum ValTy {
    Is(VarType),
    /// An item of a list, by its struct's name.
    Item(String),
    /// The same for a method that takes a `&Row`.
    ItemRef(String),
    /// In a `v-watch`, a whole list of a store, for a method that takes a
    /// `&[Row]`.
    List(Expr),
    /// In a `v-watch`, Rust that reads nothing: what reads an item's fields.
    Code(String),
}

impl ValTy {
    pub fn name(&self) -> &str {
        match self {
            ValTy::Is(t) => t.name(),
            ValTy::Item(name) | ValTy::ItemRef(name) => name,
            ValTy::List(_) => "list",
            ValTy::Code(_) => "function",
        }
    }
}

/// Where a list item that is passed on comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemFrom {
    /// The `v-for` row of this list.
    Row(usize),
    /// `$event` number `n`.
    Payload(usize),
}

/// A getter: a `pub fn name(&self) -> T` method of a store.
#[derive(Clone, Debug)]
pub struct Getter {
    pub name: String,
    pub store: usize,
    pub ty: VarType,
    pub access: Access,
    /// Change slots (see `Ui::slot_count`) the value depends on.
    pub deps: Vec<Dep>,
}

/// What a getter reads; a change slot once every store is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dep {
    Var(usize),
    List(usize),
    /// The store as a whole (it reads private fields).
    Whole(usize),
}

/// A store: a struct with `#[derive(ruvi::Store)]`, a field of `UiState`.
#[derive(Clone, Debug)]
pub struct Store {
    /// The name `.rui` files and `UiState` use. For one that is a field of
    /// another store, a path: `app.player`.
    pub name: String,
    /// The Rust struct.
    pub ty: String,
    /// Whether a getter reads more than its `pub` fields, so the store as a
    /// whole gets a change slot.
    pub whole: bool,
    /// Its `pub fn init(&mut self)`, run by `UiState::new`.
    pub init: Option<Call>,
    /// `pub fn ruvi_refresh(&mut self)`: run before what changed is looked
    /// for. A script with `ref`s has one for its watchers and computed lists.
    pub refresh: Option<Call>,
    /// `pub fn on_background(&mut self)`: run when background work is done.
    pub background: Option<Call>,
    /// A component's store inside `v-for`: one per row slot of this list,
    /// in a `Vec` of this many.
    pub rows: Option<(usize, usize)>,
    /// `:key` on that `v-for`: its state goes where the item goes.
    pub key: Option<RowKey>,
}

/// What an item is known by when its list changes: a member of the item, as
/// code (`.id`), for each list it is in, outermost first. Without one, a row
/// is known by its place.
#[derive(Clone, Debug, Default)]
pub struct RowKey(pub Vec<Option<String>>);

/// Rust from a `<rscript>`: inline code (with the file it is written to) or a
/// linked `.rs` file.
#[derive(Clone, Debug)]
pub enum Script {
    Inline {
        /// File name under `$OUT_DIR/ruvi/`.
        name: String,
        /// The code, padded so its lines match the `.rui` file's.
        code: String,
    },
    Linked(std::path::PathBuf),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub const NONE: Edges = Edges {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };
}

#[derive(Clone, Debug, PartialEq)]
pub enum Width {
    /// Fills the available width; flexible in a row.
    Auto,
    /// As wide as the content.
    Fit,
    /// `:width="w || fill"`: as many pixels, or for 0 like `Auto`.
    OrFill(Expr),
    Px(f32),
    Percent(f32),
    Expr(Expr),
    ExprPercent(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Height {
    /// From the content.
    Auto,
    Px(f32),
    Expr(Expr),
    /// A share of the height the parent has left.
    Fill,
    /// The window's.
    Screen,
    /// The width divided by this.
    Aspect(f32),
}

/// Where an element placed by itself goes on one axis: so far from the start
/// (`left`, `top`) or the end (`right`, `bottom`) of what it is in.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    Start(Expr),
    End(Expr),
}

impl Spot {
    pub fn expr(&self) -> &Expr {
        match self {
            Spot::Start(e) | Spot::End(e) => e,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
    Around,
    Evenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    /// Their first lines of text on one line, in a row.
    Baseline,
}

/// A column of a grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Px(f32),
    Percent(f32),
    /// `1fr`: so many shares of what the others leave.
    Share(f32),
    /// As wide as the widest thing in it.
    Auto,
}

/// Where a child goes among the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    /// `col-span-2`: the cells of a grid it takes.
    pub span: usize,
    /// `col-start-3`: the column it starts in; 0 is the next free one.
    pub start: usize,
    /// `col-offset-2`: the cells left free before it.
    pub offset: usize,
    /// `row-span-2`: the lines of a grid it takes.
    pub rows: usize,
    /// `order-2`: after those with less, whatever comes first in the file.
    pub order: i32,
    /// `mt-auto`, `mr-auto`, `mb-auto` and `ml-auto`: it takes the room that
    /// is left on that side.
    pub auto: [bool; 4],
    /// `shrink` and `shrink-0`: whether it gives way in a full row.
    pub shrink: Option<bool>,
}

/// What an element holds on to while the page scrolls.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stay {
    /// It scrolls with the rest.
    #[default]
    No,
    /// `fixed`: its place in what the `<scroll>` around it, or the window,
    /// shows.
    Fixed,
    /// `sticky`: it stops so far from the top or the bottom of that, or from
    /// the left of one that goes sideways, as long as the box `within` around
    /// it is in view. With `asks`, `moves` has how much further.
    Sticky {
        left: Option<f32>,
        top: Option<f32>,
        bottom: Option<f32>,
        within: Option<usize>,
        asks: bool,
    },
}

/// The number of the value that `@drop-files` carries. Those of a component's
/// events count from 1.
pub const DROPPED: usize = 0;

/// `@scroll`, `@resize`, `@visible` and the like: what `ruvi::Watches` calls it, an id
/// of its own, and the handler.
pub type Watch = (String, String, Action);

impl Cell {
    pub const ONE: Cell = Cell {
        span: 1,
        start: 0,
        offset: 0,
        rows: 1,
        order: 0,
        auto: [false; 4],
        shrink: None,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaxHeight {
    Px(f32),
    /// The window's height, less a margin.
    Screen,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub margin: Edges,
    pub width: Width,
    pub height: Height,
    pub min_width: f32,
    pub max_width: Option<f32>,
    pub min_height: f32,
    /// How tall a `<scroll>` without a height gets.
    pub max_height: Option<MaxHeight>,
    /// `v-if`: when false the element takes no space and draws nothing.
    pub show: Option<Expr>,
    /// The `hidden` utility: never shown (unless a variant shows it).
    pub hidden: bool,
    /// `md:...` variants: from this window width on, the element is laid
    /// out like this node instead (children not repeated; ascending).
    pub alts: Vec<(f32, Node)>,
    /// `left`, `top`, `right` and `bottom`: out of the flow.
    pub free: Option<(Spot, Spot)>,
    /// `fixed`: `free` is a place in what the `<scroll>` around it shows.
    pub fixed: bool,
    /// `translate-x`, `translate-y` and `scale`.
    pub moves: Option<Box<[Expr; 3]>>,
    /// `flex-1`: takes what is left over, in a row or a column.
    pub grow: bool,
    /// A label with `text-center` or `text-right` in a column: it takes all
    /// the width, and is placed in it.
    pub wide: bool,
    /// `self-center`: its place across what it is in.
    pub align_self: Option<Align>,
    pub cell: Cell,
    /// Box and label index ranges of this subtree.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    Container(Container),
    Text(usize),
    List(ListNode),
}

impl Node {
    /// How [`Node::EMPTY`] lays out what is in it.
    pub fn stack(self) -> Container {
        match self.kind {
            NodeKind::Container(c) => c,
            _ => Node::EMPTY.stack(),
        }
    }

    /// Holds nothing, and is as wide as what it is in.
    pub const EMPTY: Node = Node {
        kind: NodeKind::Container(Container {
            row: false,
            wrap: false,
            gap: 0.0,
            line_gap: 0.0,
            cols: 0,
            tracks: Vec::new(),
            least: 0.0,
            reverse: false,
            justify: Justify::Start,
            align: Align::Start,
            padding: Edges::NONE,
            bind_gap: None,
            bind_places: None,
            bind_padding: None,
            box_index: None,
            children: Vec::new(),
        }),
        margin: Edges::NONE,
        width: Width::Auto,
        height: Height::Auto,
        min_width: 0.0,
        max_width: None,
        min_height: 0.0,
        max_height: None,
        show: None,
        hidden: false,
        alts: Vec::new(),
        free: None,
        fixed: false,
        moves: None,
        grow: false,
        wide: false,
        align_self: None,
        cell: Cell::ONE,
        boxes: (0, 0),
        texts: (0, 0),
    };

    /// It and its `md:...` variants, without what is in them.
    pub fn alone(&self) -> Vec<(f32, Node)> {
        let more = self.alts.iter().map(|(from, n)| (*from, n.bare()));
        std::iter::once((0.0, self.bare())).chain(more).collect()
    }

    fn bare(&self) -> Node {
        let kind = match &self.kind {
            NodeKind::Container(c) => NodeKind::Container(Container {
                children: Vec::new(),
                bind_gap: c.bind_gap.clone(),
                bind_places: c.bind_places.clone(),
                bind_padding: c.bind_padding.clone(),
                tracks: c.tracks.clone(),
                ..*c
            }),
            NodeKind::Text(t) => NodeKind::Text(*t),
            NodeKind::List(l) => return l.item.bare(),
        };
        Node {
            kind,
            width: self.width.clone(),
            height: self.height.clone(),
            show: None,
            alts: Vec::new(),
            free: self.free.clone(),
            fixed: self.fixed,
            moves: self.moves.clone(),
            ..*self
        }
    }
}

impl Container {
    /// The same for a `min-height`, by which `bottom-0` goes too.
    pub fn uses_least(&self) -> bool {
        self.uses_height() || self.children.iter().any(|c| c.free.is_some())
    }

    /// Whether a height more than its content's changes where children go.
    pub fn uses_height(&self) -> bool {
        self.cols == 0 && self.children.iter().any(|c| c.height == Height::Fill)
            || self.cols == 0
                && !self.children.is_empty()
                && if self.bind_places.is_some() {
                    true
                } else if self.row {
                    self.align != Align::Start
                } else {
                    self.justify != Justify::Start
                }
    }
}

/// A `<list for="...">` element: `row` is the template for slot 0, repeated
/// `max` times in the box and label arrays.
#[derive(Clone, Debug)]
pub struct ListNode {
    /// Index into `Ui::lists`.
    pub list: usize,
    /// Items side by side (`dir="row"`).
    pub row: bool,
    /// Side by side, in as many lines as it takes.
    pub wrap: bool,
    /// In the cells of a grid.
    pub grid: bool,
    /// From the right to the left, or from the bottom up.
    pub reverse: bool,
    pub gap: f32,
    pub line_gap: f32,
    pub align: Align,
    pub item: Box<Node>,
    /// Box and label ranges of slot 0.
    pub slot_boxes: (usize, usize),
    pub slot_texts: (usize, usize),
    /// `virtual`: its number among the virtual lists, and the distance from
    /// one row to the next, or 0 if they differ. Its slots show whichever
    /// rows are on screen.
    pub window: Option<(usize, f32)>,
}

/// A `Vec<Item>` field of a store: what `v-for` repeats over.
#[derive(Clone, Debug)]
pub struct ListDef {
    pub name: String,
    /// The struct its items are.
    pub item: String,
    /// Worked out from other state after every change, with `computed`.
    pub computed: bool,
    /// `#[ruvi(max = N)]`: how many items the UI has room for.
    pub max: usize,
    pub store: usize,
    /// What an item offers: `pub` fields and `&self` methods.
    pub members: Vec<Member>,
    /// The item's own `Vec` fields, for a nested `v-for`: field name, item
    /// type and `#[ruvi(max)]`.
    pub subs: Vec<(String, String, Option<usize>)>,
    /// A list inside another list's items (`v-for="t in g.tasks"`): the
    /// outer list. Its `name` is the field in the outer item.
    pub parent: Option<usize>,
    /// The list whose rows it is repeated in: often `parent`, but a list of
    /// a store can be repeated in the rows of any other.
    pub within: Option<usize>,
    /// The same list of the same store, repeated elsewhere: the first one.
    pub same: Option<usize>,
    /// `v-by="v in shown"`: the list whose entries say which item is in each
    /// row, itself with `twin`.
    pub by: Option<usize>,
    /// The list of that `v-for`, whose rows are the ones of this.
    pub twin: Option<usize>,
}

impl Store {
    /// The store it is in, or itself: a field of `UiState`.
    pub fn root(&self) -> &str {
        self.name.split('.').next().unwrap_or_default()
    }

    /// Whether it is a field of another store: `app.player`.
    pub fn is_part(&self) -> bool {
        self.name.contains('.')
    }
}

/// Store `name` as a place in code, where there is one per row: `row` goes
/// after the component's store, `date_1[row].range` for a store in it.
pub fn in_row(name: &str, row: &str) -> String {
    match name.split_once('.') {
        None => format!("{name}[{row}]"),
        Some((root, part)) => format!("{root}[{row}].{part}"),
    }
}

/// The lists that `l` is repeated in the rows of, outermost first, and `l`.
pub fn chain_of(lists: &[ListDef], l: usize) -> Vec<usize> {
    let mut out = vec![l];
    while let Some(w) = lists[out[0]].within {
        out.insert(0, w);
    }
    out
}

#[derive(Clone, Debug)]
pub struct Member {
    pub name: String,
    pub ty: VarType,
    pub access: Access,
    pub call: bool,
    /// A `String` field, which `v-model` can edit.
    pub editable: bool,
}

#[derive(Clone, Debug)]
pub struct Container {
    pub row: bool,
    pub wrap: bool,
    pub gap: f32,
    /// Between lines, in a wrapping row or a grid.
    pub line_gap: f32,
    /// A grid's columns; 0 when it isn't one.
    pub cols: usize,
    /// How wide each is, if they aren't all as wide.
    pub tracks: Vec<Track>,
    /// `grid-fit-60`: as many columns as fit when each is at least so wide.
    pub least: f32,
    /// From the right to the left, or from the bottom up.
    pub reverse: bool,
    pub justify: Justify,
    pub align: Align,
    pub padding: Edges,
    /// Those that follow state, instead: the gap and that between lines, and
    /// the padding at the top, right, bottom and left.
    pub bind_gap: Option<Box<[Expr; 2]>>,
    pub bind_padding: Option<Box<[Expr; 4]>>,
    /// `justify` and `align`, if they follow state: which one it is.
    pub bind_places: Option<Box<[Expr; 2]>>,
    /// The box this container draws, if any.
    pub box_index: Option<usize>,
    pub children: Vec<Node>,
}

#[derive(Clone, Debug)]
pub struct Interact {
    pub hover_bg: Option<([f32; 4], [f32; 4])>,
    pub press_bg: Option<([f32; 4], [f32; 4])>,
    pub hover_shadow: Option<Shadow>,
    pub hover_border: Option<[f32; 4]>,
    pub hover_text: Option<[f32; 4]>,
    pub hover_opacity: f32,
    pub hover_scale: f32,
    pub press_scale: f32,
    pub hover_lift: f32,
    pub ripple: Option<[f32; 4]>,
    /// Subtree ranges, filled in once the children are known.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

/// Where an `<overlay>` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Center,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// Under its parent element (a menu), or above it.
    Anchor,
    AnchorTop,
    /// Beside it.
    AnchorLeft,
    AnchorRight,
    /// Where the right click was that opened it (a context menu).
    Pointer,
    /// Under the caret of the text box being typed in (suggestions).
    Caret,
}

impl Place {
    /// Placed against its parent element.
    pub fn anchored(self) -> bool {
        matches!(
            self,
            Place::Anchor | Place::AnchorTop | Place::AnchorLeft | Place::AnchorRight
        )
    }
}

/// `<overlay v-if="..." position="center" @close="...">`: drawn above the
/// page, laid out against the window, with a backdrop that runs `close`.
#[derive(Clone, Debug)]
pub struct Overlay {
    /// The content: one element.
    pub node: Node,
    /// The backdrop box (first of `boxes`).
    pub backdrop: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    pub show: Option<Expr>,
    pub close: Option<Action>,
    /// `@open` and `@closed`: what runs once it is open, and once it isn't.
    pub turned: [Option<Action>; 2],
    /// In the rows of a list: it shows one of them, the first that has it
    /// open.
    pub list: Option<usize>,
    pub place: Place,
    /// The box it is placed against, for `Anchor` places.
    pub anchor: Option<usize>,
    /// Which of its sides is in line with that box's.
    pub align: Align,
    /// The number of the `Align`, if it follows state.
    pub align_by: Option<Expr>,
    /// Pixels between the two.
    pub gap: f32,
    /// At least as wide as that box.
    pub fit: bool,
    /// The box in it with `autofocus`, which gets the keyboard when it opens.
    pub focus: Option<usize>,
    /// A tooltip: shown while the pointer is over `anchor`; takes no clicks.
    pub hover: bool,
    /// How many milliseconds one waits before it shows, and before it goes.
    pub delay: (u32, u32),
    /// And whether it shows without that.
    pub pinned: Option<Expr>,
    /// A toast: takes only the clicks on it, so the page stays usable.
    pub passive: bool,
    /// Any click inside also closes it.
    pub auto_close: bool,
    /// The menu of an item, `anchor`, in the menu around it.
    pub submenu: bool,
    /// Closes by itself after this many seconds; 0 stays open.
    pub timeout: f32,
    /// The same if it follows state, and what makes the time start again.
    pub timeout_by: Option<(Expr, Expr)>,
    /// `swipe`: a finger can move it out of the window while this holds.
    pub swipe: Option<Expr>,
    /// `swipe-open`: and in from the edge.
    pub pull: Option<Pull>,
}

/// What opens a drawer by a swipe.
#[derive(Clone, Debug)]
pub struct Pull {
    /// The variable that says whether it is open.
    pub open: Expr,
    /// Whether it can be, besides that.
    pub allowed: Expr,
    /// Sets the variable.
    pub action: Action,
}

/// What an event runs: `@click="todos.add"`, `@click="count += 1"`,
/// `@click="on = !on; todos.save()"`. Steps run in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// The id clicks report when the element has none of its own:
    /// `store.method` for a single call, else a made-up `@<n>`.
    pub id: String,
    pub steps: Vec<Step>,
    /// Inside `v-for`: the (innermost) list it repeats, for the index.
    pub list: Option<usize>,
    /// It reads or writes a component's state that has a copy per row, so
    /// it needs the clicked row.
    pub row: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Call(Call),
    /// `field = value`, `field += value`, ...: `op` is `=`, `+=`, `-=`, `*=`, `/=`.
    Set {
        target: Target,
        op: String,
        value: Expr,
    },
    /// `$emit('picked', value)`: the value, for the handler's `$event`.
    Let(usize, VarType, Expr),
    /// The same for a list item.
    LetItem(usize, ItemFrom),
    /// `:disabled="..."`: runs nothing after it while this holds.
    StopIf(Expr),
    /// `open && page.close`: while this doesn't hold, the next so many steps
    /// are left out.
    When(Expr, usize),
    /// In a `@keydown`: nothing here has a use for the key while this holds.
    PassIf(Expr),
    /// In a `@timer`: when to run what is after it. The seconds, a space, and
    /// what makes them start over.
    Wait(Expr),
    /// `type="submit"`, and Enter in a form's text box.
    Form(FormStep),
    /// `href`: opens the link.
    Follow(Expr),
}

/// Submits or resets form `form`, which is in the rows of `list`, if it is.
#[derive(Clone, Debug, PartialEq)]
pub struct FormStep {
    pub form: usize,
    pub list: Option<usize>,
    /// The name of the `ruvi::FormAsk`.
    pub ask: &'static str,
}

/// A `<form>`.
#[derive(Clone, Debug)]
pub struct Form {
    /// Its `id`, for `ruvi::submit("signup")`.
    pub id: Option<String>,
    pub list: Option<usize>,
    /// Shows everything that is wrong, not only the first.
    pub greedy: bool,
    /// Whether the keyboard goes to the first field that is wrong.
    pub focus_error: bool,
    /// The text box that gets the keyboard after a reset.
    pub focus: Option<usize>,
    pub submit: Option<Action>,
    pub reset: Option<Action>,
    pub success: Option<Action>,
    /// `@validation-error`: what is wrong is `$event` number `n`.
    pub error: Option<(usize, Action)>,
}

/// The `rules` of a field.
#[derive(Clone, Debug)]
pub struct Check {
    /// Its state, a `RuviCheck`.
    pub store: usize,
    pub ty: VarType,
    pub value: Expr,
    pub rules: Vec<Rule>,
    /// `lazy-rules="ondemand"`: once it is right it is only looked at again
    /// when it is asked for.
    pub on_demand: bool,
    pub disable: Expr,
    pub list: Option<usize>,
    pub form: Option<usize>,
}

/// One of them.
#[derive(Clone, Debug)]
pub enum Rule {
    /// `min_length(3, 'Too short')`: a function of `ruvi::rules`. Without a
    /// message of its own, it says the word of its name, with as many of
    /// `args` as that has room for.
    Ready {
        name: &'static str,
        args: Vec<Expr>,
        said: usize,
        message: Option<Expr>,
    },
    /// A Rust function that is given the value.
    Function(String),
    /// A method of a store that is given the value, and whether it takes a
    /// `String`.
    Method {
        store: usize,
        name: String,
        owned: bool,
    },
    /// What is wrong, or empty.
    Text(Expr),
}

impl Step {
    /// The expression it works out, if any.
    pub fn expr(&self) -> Option<&Expr> {
        match self {
            Step::Set { value, .. } => Some(value),
            Step::StopIf(e)
            | Step::Let(_, _, e)
            | Step::When(e, _)
            | Step::PassIf(e)
            | Step::Follow(e)
            | Step::Wait(e) => Some(e),
            Step::Call(_) | Step::LetItem(..) | Step::Form(_) => None,
        }
    }

    /// Whether it reads `$event` number `n`.
    pub fn uses_payload(&self, n: usize) -> bool {
        match self {
            Step::Call(c) => c.values.iter().any(|(k, _)| *k == n),
            Step::LetItem(_, from) => *from == ItemFrom::Payload(n),
            s => s.uses(
                |s| matches!(s, Sym::Payload(k, _) | Sym::PayloadField { n: k, .. } if *k == n),
            ),
        }
    }

    /// Whether it reads the clicked row's item.
    pub fn reads_item(&self) -> bool {
        matches!(self, Step::LetItem(_, ItemFrom::Row(_)))
            || self.uses(|s| matches!(s, Sym::Item { .. } | Sym::Row(_)))
    }

    /// Whether it changes the clicked row's item.
    fn sets_item(&self) -> bool {
        matches!(self, Step::Set { target, .. } if matches!(target.sym, Sym::Item { .. }))
    }

    /// Whether its expression uses a name that `f` picks.
    fn uses(&self, f: impl Fn(&Sym) -> bool) -> bool {
        let mut any = false;
        if let Some(e) = self.expr() {
            e.each_sym(&mut |s| any |= f(s));
        }
        any
    }
}

impl Action {
    pub fn path(&self) -> String {
        self.id.clone()
    }

    /// Whether it needs the clicked item's index.
    pub fn uses_index(&self) -> bool {
        self.row
            || self.steps.iter().any(|s| match s {
                Step::Call(c) => !c.index.is_empty() || c.row.is_some(),
                Step::Form(f) => f.list.is_some(),
                s => s.reads_item() || s.sets_item() || s.uses(|s| matches!(s, Sym::Index(_))),
            })
    }

    /// Whether a step reads the clicked item's fields.
    pub fn uses_item(&self) -> bool {
        self.steps.iter().any(Step::reads_item)
    }
}

/// `store.name`: a `&mut self` method of a store. Inside `v-for` it may
/// take the item's index.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub store: String,
    pub name: String,
    /// The lists of the same store that the method takes the clicked row's
    /// index of, outermost first.
    pub index: Vec<usize>,
    /// What it is given after the indexes, each worked out by a `Step::Let`
    /// before it: its number and type.
    pub values: Vec<(usize, ValTy)>,
    /// On a store with one copy per row: the list with those rows.
    pub row: Option<usize>,
    /// In a `@keydown`, a method that returns a `bool`: whether it used the
    /// key.
    pub answers: bool,
    /// It returns a `Result`; errors go to `on_error`.
    pub fallible: bool,
    /// The store has `pub fn on_error(&mut self, error: String)`.
    pub on_error: bool,
}

impl Call {
    pub fn path(&self) -> String {
        match self.row {
            None => format!("{}.{}", self.store, self.name),
            Some(_) => format!("{}.{}", in_row(&self.store, "i"), self.name),
        }
    }
}

/// A box with `v-model="store.field"`: an editable, focusable text field.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    /// The `String` it edits. `None`: it shows `value`, and `updates` are
    /// told what was typed.
    pub target: Option<Target>,
    pub value: Expr,
    /// `@update:model` handlers: each is given the text, as `$event` number
    /// `n`, after an edit.
    pub updates: Vec<(usize, Action)>,
    /// `v-model.trim`: no spaces around it once the keyboard leaves it.
    pub trim: bool,
    /// The (innermost) list whose rows it is in.
    pub list: Option<usize>,
    /// Its path, for `UiState::focus`: `notes.title`, or in a row
    /// `todos.items[].text`.
    pub path: String,
    /// The id its clicks report.
    pub id: String,
    /// Most characters it takes; 0 for no limit.
    pub max: usize,
    /// `@submit`: run on Enter.
    pub submit: Option<Action>,
    /// `@change`: run after each edit that changes the text.
    pub change: Option<Action>,
    /// `@focus` and `@blur`: run when it gets the keyboard, and when it
    /// loses it.
    pub focus: Option<Action>,
    pub blur: Option<Action>,
    /// `readonly`: it can be selected and copied, not changed.
    pub readonly: Expr,
    /// `accept="number"`: only what can be in a number.
    pub digits: bool,
    /// `mask="##/##"`, unless it is known to be empty.
    pub mask: Option<Mask>,
    /// `debounce="300"`: the milliseconds without typing before `@change`; 0
    /// is right away.
    pub debounce: f32,
    /// `multiline`: Enter adds a line (Ctrl+Enter submits).
    pub multiline: bool,
    /// `caret`: the `ruvi::Sel` field that follows the caret, as written.
    pub caret: Option<String>,
    /// The text label inside that shows the value, for the caret.
    pub label: Option<usize>,
}

/// The mask of a text box. All of it can follow state.
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub mask: Expr,
    /// `fill-mask`: what stands in the places that are empty; `''` for none.
    pub fill: Expr,
    /// `reverse-fill-mask`: filled from the right.
    pub reverse: Expr,
    /// `unmasked-value`: the store has only what was typed.
    pub unmasked: Expr,
}

impl Mask {
    /// `text` as the box shows it.
    pub fn show(&self, text: Expr) -> Expr {
        let of = [&self.mask, &self.fill, &self.reverse, &self.unmasked];
        let args = std::iter::once(text).chain(of.into_iter().cloned());
        Expr::Call(crate::expr::Func::Masked, args.collect())
    }
}

impl Input {
    /// The `@change` that waits until the typing stops.
    pub fn late(&self) -> Option<&Action> {
        self.change.as_ref().filter(|_| self.debounce > 0.0)
    }
}

/// A `<scroll>` box and what scrolls inside it.
#[derive(Clone, Debug)]
pub struct ScrollArea {
    pub index: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// No height of its own: as tall as its content, up to its max-height.
    pub hugs: bool,
    /// `sideways`: scrolls left and right.
    pub sideways: bool,
}

/// Where an element was written, for the dev tools: one per element and per
/// use of a component, whether it draws or not.
#[derive(Clone, Debug)]
pub struct Origin {
    pub tag: String,
    pub file: String,
    pub line: u32,
    pub col: u32,
    /// The element around it, by its place in `Ui::origins`.
    pub parent: Option<usize>,
    /// How it lays out what is in it, from each window width on: for the box
    /// model in the dev tools. Without its children.
    pub layout: Vec<(f32, Node)>,
}

/// An `<img>`'s picture.
#[derive(Clone, Debug)]
pub enum ImgSrc {
    /// `src="logo.png"`: embedded in the app; absolute path.
    File(std::path::PathBuf),
    /// `:src="user.photo"`: a path read when shown.
    Expr(Expr),
}

#[derive(Clone, Debug)]
pub struct Img {
    pub src: ImgSrc,
    /// 0 cover, 1 contain, 2 fill.
    pub fit: u8,
    /// `preload`: read before it is shown.
    pub preload: bool,
}

/// As `ruvi::Look`.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub align: u8,
    pub leading: f32,
    pub lines: u8,
    pub underline: bool,
    pub strike: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GenBox {
    pub id: Option<String>,
    pub bg: ([f32; 4], [f32; 4]),
    /// Which way a gradient goes: 0 down, 6 right, 7 and 8 to the bottom
    /// right and left.
    pub way: f32,
    pub radius: f32,
    pub shadow: Shadow,
    pub border: (f32, [f32; 4]),
    /// Seconds.
    pub transition: f32,
    pub bind_bg: Option<Expr>,
    /// A border that follows state: its width and color.
    pub bind_border: Option<(Expr, Expr)>,
    pub bind_radius: Option<Expr>,
    /// A shadow that follows state: its x, y, blur and color.
    pub bind_shadow: Option<[Expr; 4]>,
    pub interact: Option<Interact>,
    pub action: Option<Action>,
    /// `@drag`: runs while the pointer is pressed on it, with `$event.x/y`.
    pub drag: Option<Action>,
    /// `@drag.parent`: how many boxes before it its parent is.
    pub drag_back: usize,
    /// An `<img>`: what it shows.
    pub image: Option<Img>,
    /// For an `input` box: its index into `Ui::inputs`, and its click id.
    pub input: Option<(usize, String)>,
    /// Inside a list item (any slot): no `BOX_` constant.
    pub in_list: bool,
    /// A list slot other than the first: built at run time by copying slot 0.
    pub copy: bool,
    /// How solid it and all in it are drawn, 0 to 1.
    pub opacity: Option<Expr>,
    /// `animate="spin"`, `"pulse"` and the like: the name of the `ruvi::Animate`.
    pub animate: Option<&'static str>,
    /// `animate-delay`, in seconds.
    pub late: f32,
    /// Its subtree's boxes and texts.
    pub subtree: ((usize, usize), (usize, usize)),
    /// The part of its border that is drawn, in turns.
    pub arc: Option<Expr>,
    /// Where it starts, in turns from the top, and whether it goes back from
    /// there.
    pub arc_from: f32,
    pub arc_back: bool,
    /// A `<line>`, drawn across the box: 2 from its top left, 3 from its
    /// bottom left, and 2 more for a curved one.
    pub line: Option<Expr>,
    /// Placed by `left` and `top`, so it can cover what comes before it.
    pub raised: bool,
    /// The corners that are round, from the top left clockwise, a bit for
    /// each. `None`: all.
    pub corners: Option<u8>,
    /// `border-dashed` is 1, `border-dotted` 2.
    pub dash: u8,
    pub stay: Stay,
    /// `z-10`: over what has less.
    pub z: u16,
    /// `translate-x`, `translate-y` and `scale`: drawn away from where it is
    /// laid out.
    pub moves: Option<Box<[Expr; 3]>>,
    /// `cursor-grab`: a `winit::window::CursorIcon`.
    pub cursor: Option<&'static str>,
    pub watches: Vec<Watch>,
    /// `:disabled`: takes no input while this holds.
    pub off: Option<Expr>,
    /// `@keydown.left="..."`: an id of their own, and each key's handler.
    pub keys: Option<(String, Vec<(String, Action)>)>,
    /// `@contextmenu`.
    pub context: Option<(String, Action)>,
    /// `role` and `aria-*`.
    pub aria: Option<Aria>,
    /// The control of the field with these `rules`, in `Ui::checks`.
    pub check: Option<usize>,
    /// The element it draws, in `Ui::origins`.
    pub origin: Option<usize>,
}

/// What a screen reader is told about a box.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aria {
    /// The name of its `ruvi::Role`.
    pub role: Option<&'static str>,
    /// Fields of `ruvi::Aria`, and what they are.
    pub fields: Vec<(&'static str, VarType, Expr)>,
}

impl GenBox {
    /// Whether it fades or moves with what is in it.
    pub fn has_effect(&self) -> bool {
        self.opacity.is_some() || self.animate.is_some() || self.arc_from != 0.0 || self.arc_back
    }

    /// The id clicks report: its own, else its action's path.
    pub fn click_id(&self) -> Option<String> {
        self.id
            .clone()
            .or_else(|| self.action.as_ref().map(Action::path))
            .or_else(|| self.drag.as_ref().map(Action::path))
            .or_else(|| self.input.as_ref().map(|(_, id)| id.clone()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Lit(String),
    Expr {
        expr: Expr,
        ty: VarType,
        precision: Option<usize>,
    },
}

#[derive(Clone, Debug)]
pub struct GenText {
    pub id: Option<String>,
    pub size: f32,
    pub weight: u32,
    pub color: [f32; 4],
    /// Index of the nearest enclosing box that is drawn; the text is clipped to it.
    pub clip_box: Option<usize>,
    /// Wraps at the width it gets (the default); `whitespace-nowrap` turns it off.
    pub wrap: bool,
    /// Alignment, line height, and lines drawn over it.
    pub look: Look,
    /// `truncate`: one line, ending in "…" where it does not fit.
    pub cut: bool,
    /// The Rust function that colors parts of it.
    pub highlight: Option<String>,
    pub template: Vec<Segment>,
    pub bind_color: Option<Expr>,
    /// Inside a list row (any slot).
    pub in_list: bool,
    /// A list slot other than the first.
    pub copy: bool,
    /// The element it is, in `Ui::origins`.
    pub origin: Option<usize>,
}

impl GenBox {
    /// Everything that follows state in how the box is drawn.
    pub fn bound(&self) -> impl Iterator<Item = &Expr> {
        self.bind_bg
            .iter()
            .chain(self.bind_border.iter().flat_map(|(w, c)| [w, c]))
            .chain(&self.bind_radius)
            .chain(self.bind_shadow.iter().flatten())
            .chain(&self.opacity)
            .chain(&self.arc)
            .chain(&self.line)
            .chain(&self.off)
    }
}

impl GenText {
    /// The expressions in the content.
    pub fn reads(&self) -> impl Iterator<Item = &Expr> {
        self.template.iter().filter_map(|s| match s {
            Segment::Expr { expr, .. } => Some(expr),
            Segment::Lit(_) => None,
        })
    }

    /// Whether the content has any `{...}`.
    pub fn is_bound(&self) -> bool {
        self.template
            .iter()
            .any(|s| matches!(s, Segment::Expr { .. }))
    }

    /// The content when nothing in it is bound.
    pub fn literal(&self) -> String {
        self.template
            .iter()
            .map(|s| match s {
                Segment::Lit(l) => l.as_str(),
                Segment::Expr { .. } => "",
            })
            .collect()
    }
}

/// `<font name="title" src="fonts/title.ttf" />`.
#[derive(Clone, Debug)]
pub struct Font {
    pub name: String,
    /// What the weight of a text in it has more: `ruvi::theme::Font::adds`.
    pub adds: u32,
    pub file: std::path::PathBuf,
}

#[derive(Clone, Debug)]
pub struct Ui {
    pub source_name: String,
    /// Every file read, for `cargo:rerun-if-changed`.
    pub files: Vec<std::path::PathBuf>,
    /// Pictures in the app that state can show, as `embedded:0` and so on.
    pub embeds: Vec<std::path::PathBuf>,
    pub title: String,
    /// `app-id`; the crate's name if not given.
    pub app_id: Option<String>,
    /// `icon="icon.png"`: embedded in the app; absolute path.
    pub icon: Option<std::path::PathBuf>,
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub min_height: f32,
    pub background: [f32; 4],
    pub resizable: bool,
    pub frameless: bool,
    pub focus_color: [f32; 4],
    /// The window's `no-ripple` and `no-animation`.
    pub no_effects: [Expr; 2],
    /// Every color token, those that classes and expressions made too.
    pub tokens: Vec<crate::theme::Token>,
    /// `dark`, `light` or `auto`, if a `<style>` says.
    pub mode: Option<String>,
    /// The app's own fonts that it uses.
    pub fonts: Vec<Font>,
    /// The built-in icons it shows, in order.
    pub icons: Vec<char>,
    /// And those it drew itself, in the order of the characters they have.
    pub own_icons: Vec<(char, crate::svg::Glyph)>,
    /// The file with a font of just those; without it, the app gets all.
    pub icon_font: Option<std::path::PathBuf>,
    /// `<defaults for="words">`.
    pub words: Vec<(String, String)>,
    pub forms: Vec<Form>,
    pub checks: Vec<Check>,
    /// Every `v-watch`.
    pub watches: Vec<Action>,
    /// Color tokens in declaration order, exported as `colors::NAME`.
    pub colors: Vec<(String, [f32; 4])>,
    pub stores: Vec<Store>,
    /// The `<rscript>`s, in the order they are read.
    pub scripts: Vec<Script>,
    /// The input with `autofocus`.
    pub autofocus: Option<usize>,
    pub vars: Vec<Var>,
    pub lists: Vec<ListDef>,
    pub getters: Vec<Getter>,
    /// Text fields, in document order (Tab order).
    pub inputs: Vec<Input>,
    pub boxes: Vec<GenBox>,
    pub texts: Vec<GenText>,
    /// Top-level elements, stacked as a column filling the window.
    pub root: Vec<Node>,
    /// `<overlay>`s: laid out after the page, drawn above it.
    pub overlays: Vec<Overlay>,
    /// `<scroll>` areas.
    pub scrolls: Vec<ScrollArea>,
    /// `overflow-hidden` boxes: index, and where the subtree ends.
    pub clips: Vec<(usize, usize)>,
    /// Where every element was written, parents first.
    pub origins: Vec<Origin>,
}

impl Ui {
    /// The innermost overlay that overlay `o` is written in, like the dialog
    /// around a menu.
    pub fn overlay_around(&self, o: &Overlay) -> Option<&Overlay> {
        self.overlays
            .iter()
            .rev()
            .find(|p| p.backdrop < o.backdrop && o.backdrop < p.boxes.1)
    }

    /// Whether any overlay is placed against its parent.
    pub fn anchors(&self) -> bool {
        let mut all = self.overlays.iter();
        all.any(|o| o.place.anchored())
    }

    /// Whether a text box has a `@change` that waits.
    pub fn debounces(&self) -> bool {
        self.inputs.iter().any(|i| i.late().is_some())
    }

    /// Whether a text box has a `@focus` or `@blur`.
    pub fn tells(&self) -> bool {
        let mut all = self.inputs.iter();
        all.any(|i| i.focus.is_some() || i.blur.is_some())
    }

    /// Whether an overlay opens where the right click was.
    pub fn at_caret(&self) -> bool {
        self.overlays.iter().any(|o| o.place == Place::Caret)
    }

    pub fn at_pointer(&self) -> bool {
        self.overlays.iter().any(|o| o.place == Place::Pointer)
    }

    /// Whether anything can be disabled.
    pub fn any_off(&self) -> bool {
        self.boxes.iter().any(|b| b.off.is_some())
    }

    /// The boxes that move after the layout, or what is in them does, with the
    /// labels in them: `<scroll>`s, and what is `sticky`, `fixed` or moved.
    pub fn moving(&self) -> impl Iterator<Item = (usize, (usize, usize))> + '_ {
        let stay = |b: &GenBox| b.stay != Stay::No || b.moves.is_some();
        let boxes = self.boxes.iter().enumerate();
        let stays = boxes.filter(move |(_, b)| stay(b));
        let stays = stays.map(|(i, b)| (i, b.subtree.1));
        self.scrolls.iter().map(|s| (s.index, s.texts)).chain(stays)
    }

    /// Whether label `text` moves in box `clip`, which is around it.
    pub fn moves_between(&self, clip: usize, text: usize) -> bool {
        self.moving()
            .any(|(b, t)| clip < b && (t.0..t.1).contains(&text))
    }

    /// Whether overlay `o` stays put when the page scrolls: it is placed
    /// against the window, or against something in an overlay that is.
    pub fn overlay_fixed(&self, o: &Overlay) -> bool {
        !o.place.anchored()
            || self
                .overlay_around(o)
                .is_some_and(|p| self.overlay_fixed(p))
    }

    /// Change detection works on slots: one per var, one per list, one per
    /// store with `whole`, and one for which input has focus (if any).
    /// Lists with a change slot of their own: those in stores. A nested
    /// list changes with its outer list.
    pub fn roots(&self) -> Vec<usize> {
        (0..self.lists.len())
            .filter(|&l| self.lists[l].parent.is_none() && self.lists[l].same.is_none())
            .collect()
    }

    /// The change slot of list `l` (for a nested list, its outer list's).
    pub fn list_slot(&self, l: usize) -> usize {
        let mut root = l;
        while let Some(p) = self.lists[root].parent.or(self.lists[root].same) {
            root = p;
        }
        self.vars.len()
            + self
                .roots()
                .iter()
                .position(|&r| r == root)
                .expect("a root list")
    }

    pub fn slot_count(&self) -> usize {
        self.focus_slot() + usize::from(!self.inputs.is_empty())
    }

    /// The stores with a slot of their own, in slot order.
    pub fn wholes(&self) -> Vec<usize> {
        (0..self.stores.len())
            .filter(|&s| self.stores[s].whole)
            .collect()
    }

    /// The change slot of what a getter reads.
    pub fn dep_slot(&self, d: Dep) -> usize {
        match d {
            Dep::Var(v) => v,
            Dep::List(l) => self.list_slot(l),
            Dep::Whole(s) => {
                let k = self
                    .wholes()
                    .iter()
                    .position(|&w| w == s)
                    .expect("a whole store");
                self.vars.len() + self.roots().len() + k
            }
        }
    }

    /// The change slot of the input focus.
    pub fn focus_slot(&self) -> usize {
        self.vars.len() + self.roots().len() + self.wholes().len()
    }

    /// The change slots an expression depends on (a list item: its list).
    pub fn deps(&self, e: &Expr) -> Vec<usize> {
        let mut out = Vec::new();
        e.each_sym(&mut |s| match s {
            Sym::Var(i) => out.push(*i),
            Sym::ListLen(l) | Sym::List(l) => out.push(self.list_slot(*l)),
            Sym::Getter(g) => out.extend(self.getters[*g].deps.iter().map(|d| self.dep_slot(*d))),
            Sym::Item { list, .. } | Sym::Row(list) | Sym::Index(list) => {
                out.push(self.list_slot(*list));
                out.extend(self.lists[*list].by.map(|by| self.list_slot(by)));
            }
            Sym::Focused(_) => out.push(self.focus_slot()),
            Sym::Event(_) | Sym::Payload(..) | Sym::PayloadField { .. } | Sym::Space(_) => {}
        });
        out.sort_unstable();
        out.dedup();
        out
    }
}
