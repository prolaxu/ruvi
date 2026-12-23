//! Turns a [`Ui`] tree into Rust source.
//!
//! Every element becomes a pair of functions with its attributes baked in as
//! literals: `n<k>` lays it out at the origin for a given available size and
//! returns its outer size, `w<k>` reports the width it wants inside a row.
//!
//! The modules, in the order of the generated file:
//!
//! - `consts`: `WINDOW`, color tokens, ids and the `<rscript>` code
//! - `arrays`: the boxes and labels the app starts with, and `Meta`
//! - `layout`: the layout functions
//! - `state`: `UiState`, change tracking and filling list rows
//! - `events`: the keyboard, `@click` and `@drag`
//! - `view`: the rest of `rui::View`
//! - `expr`: Rust for expressions
//! - `dev`: what the dev tools read, in debug builds

use crate::model::*;
use crate::parse::const_name;
use std::fmt::Write;

mod arrays;
mod consts;
mod dev;
mod events;
mod expr;
mod layout;
mod state;
mod view;

pub fn generate(ui: &Ui) -> String {
    let mut spans = Vec::new();
    collect_lists(&ui.root, &mut spans, None);
    for o in &ui.overlays {
        collect_lists(std::slice::from_ref(&o.node), &mut spans, None);
    }
    let mut g = Gen {
        out: String::new(),
        next: 0,
        lists: ui.lists.clone(),
        vars: ui.vars.clone(),
        getters: ui.getters.clone(),
        stores: ui.stores.iter().map(|s| s.name.clone()).collect(),
        store_rows: ui.stores.iter().map(|s| s.rows).collect(),
        inputs: ui.inputs.iter().map(|i| i.list).collect(),
        spans,
        cur_list: std::cell::Cell::new(None),
        laid_out: std::cell::RefCell::new(Vec::new()),
        text_wrap: ui.texts.iter().map(|t| t.wrap).collect(),
        scroll_of: ui.scrolls.iter().map(|a| (a.index, a.sideways)).collect(),
    };
    g.header(ui);
    g.tokens(ui);
    g.indices(ui);
    g.scripts(ui);
    g.initial(ui);
    g.meta(ui);
    g.origins(ui);
    g.layout(ui);
    g.state(ui);
    g.out
}

/// Where generated code runs, which decides how state is reached.
#[derive(Clone, Copy, PartialEq)]
enum At {
    /// A layout function: state is `v`, the list item is `v.list[cx.slot]`.
    Layout,
    /// A `UiState` method: state is `self`, the list item is `it`.
    Method,
}

struct Gen {
    out: String,
    next: usize,
    /// Every expression layout code reads: a change to one needs a layout.
    laid_out: std::cell::RefCell<Vec<Expr>>,
    lists: Vec<ListDef>,
    vars: Vec<Var>,
    getters: Vec<Getter>,
    stores: Vec<String>,
    /// Stores with one copy per list row: the list and the number of copies.
    store_rows: Vec<Option<(usize, usize)>>,
    /// The list whose rows each text box is in.
    inputs: Vec<Option<usize>>,
    /// Every `<list>` element in the tree.
    spans: Vec<Span>,
    /// The list whose item template is being generated.
    cur_list: std::cell::Cell<Option<usize>>,
    /// Whether each text label wraps.
    text_wrap: Vec<bool>,
    /// The boxes that are a `<scroll>`, and whether it is `sideways`.
    scroll_of: std::collections::HashMap<usize, bool>,
}

/// Where a `<list>` element's slots are: slot 0's ranges and the list's capacity.
#[derive(Clone, Copy)]
struct Span {
    list: usize,
    boxes: (usize, usize),
    texts: (usize, usize),
    max: usize,
    /// A virtual list: its window number and row pitch.
    window: Option<(usize, f32)>,
    /// A list in another list's rows: that list's span.
    parent: Option<usize>,
    /// Every slot's boxes and labels (the whole list element).
    all_boxes: (usize, usize),
    all_texts: (usize, usize),
}

impl Span {
    /// Code for the item index shown in slot 0: the window's first row.
    fn first(&self) -> String {
        match self.window {
            Some((w, _)) => format!("self.rui_win[{w}]"),
            None => "0".into(),
        }
    }
}

impl Span {
    fn stride(&self) -> (usize, usize) {
        (self.boxes.1 - self.boxes.0, self.texts.1 - self.texts.0)
    }
}

fn collect_lists(nodes: &[Node], out: &mut Vec<Span>, parent: Option<usize>) {
    for n in nodes {
        match &n.kind {
            NodeKind::List(l) => {
                out.push(Span {
                    list: l.list,
                    boxes: l.slot_boxes,
                    texts: l.slot_texts,
                    max: if l.slot_boxes.1 > l.slot_boxes.0 {
                        (n.boxes.1 - n.boxes.0) / (l.slot_boxes.1 - l.slot_boxes.0)
                    } else {
                        (n.texts.1 - n.texts.0) / (l.slot_texts.1 - l.slot_texts.0).max(1)
                    },
                    window: l.window,
                    parent,
                    all_boxes: n.boxes,
                    all_texts: n.texts,
                });
                let me = out.len() - 1;
                collect_lists(std::slice::from_ref(&l.item), out, Some(me));
            }
            NodeKind::Container(c) => collect_lists(&c.children, out, parent),
            NodeKind::Text(_) => {}
        }
    }
}

const ALLOW: &str = "#[allow(dead_code)]";

impl Gen {
    /// Whether an item of list `l` named in code is the current row's: true
    /// when there is no current list or it is that list (not the outer one).
    fn is_own(&self, l: usize) -> bool {
        self.cur_list.get().is_none_or(|c| c == l)
    }

    /// Store `s` as a place in code: `notes`, or for a component's state in
    /// a list row, that row's copy (`toggle_1[cx.slot]`).
    fn store_at(&self, s: usize, at: At) -> String {
        let name = &self.stores[s];
        let Some((l, _)) = self.store_rows[s] else {
            return name.clone();
        };
        format!("{name}[{}]", self.row_of(l, at))
    }

    /// The number of list `l`'s current row in code: in a nested list,
    /// counted over all the outer rows.
    fn row_of(&self, l: usize, at: At) -> String {
        let def = &self.lists[l];
        match (self.cur_list.get() == Some(l), at, def.parent) {
            (true, At::Layout, None) => "cx.slot".to_string(),
            (true, At::Layout, Some(_)) => format!("cx.outer * {} + cx.slot", def.max),
            (true, _, None) => "i".into(),
            (true, _, Some(_)) => format!("i0 * {} + i", def.max),
            (false, At::Layout, _) => "cx.outer".into(),
            (false, _, _) => "i0".into(),
        }
    }

    /// Code for the current row's item of list `l`, to change it: an
    /// `Option`, since an earlier step may have removed it.
    fn item_mut(&self, l: usize) -> String {
        let def = &self.lists[l];
        let store = &self.stores[def.store];
        match def.parent {
            Some(p) => format!(
                "self.{store}.{}.get_mut(i0).and_then(|o| o.{}.get_mut(i))",
                self.lists[p].name, def.name
            ),
            None => {
                let row = if self.is_own(l) { "i" } else { "i0" };
                format!("self.{store}.{}.get_mut({row})", def.name)
            }
        }
    }

    /// The innermost list span whose first row holds box (or label) `i`.
    fn innermost(&self, i: usize, texts: bool) -> Option<usize> {
        let mut found = None;
        for (k, sp) in self.spans.iter().enumerate() {
            let r = if texts { sp.texts } else { sp.boxes };
            if (r.0..r.1).contains(&i) && (found.is_none() || sp.parent.is_some()) {
                found = Some(k);
            }
        }
        found
    }

    fn line(&mut self, s: impl AsRef<str>) {
        self.out.push_str(s.as_ref());
        self.out.push('\n');
    }
}

fn arr(a: [f32; 4]) -> String {
    format!("[{:?}, {:?}, {:?}, {:?}]", a[0], a[1], a[2], a[3])
}
