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
//! - `view`: the rest of `ruvi::View`
//! - `form`: forms and the `rules` of fields
//! - `expr`: Rust for expressions
//! - `popups`: overlays in the rows of lists
//! - `rows`: names, numbers and places of list rows
//! - `dev`: what the dev tools read, in debug builds

use crate::model::*;
use crate::parse::const_name;
use std::fmt::Write;

mod arrays;
mod consts;
mod dev;
mod events;
mod expr;
mod form;
mod layout;
mod popups;
mod rows;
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
        popups: ui
            .overlays
            .iter()
            .map(|o| Popup {
                list: o.list,
                boxes: o.boxes,
                texts: o.texts,
            })
            .collect(),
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
    /// Every overlay.
    popups: Vec<Popup>,
    /// The list whose item template is being generated.
    cur_list: std::cell::Cell<Option<usize>>,
    /// Whether each text label wraps.
    text_wrap: Vec<bool>,
    /// The boxes that are a `<scroll>`, and whether it is `sideways`.
    scroll_of: std::collections::HashMap<usize, bool>,
}

/// An `<overlay>`'s boxes and labels, and the list whose rows it is in.
struct Popup {
    list: Option<usize>,
    boxes: (usize, usize),
    texts: (usize, usize),
}

/// Where a `<list>` element's slots are: slot 0's ranges and the list's capacity.
#[derive(Clone, Copy)]
struct Span {
    list: usize,
    boxes: (usize, usize),
    texts: (usize, usize),
    max: usize,
    /// A virtual list: its window number and row pitch, 0 if rows differ.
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
            Some((w, _)) => format!("self.ruvi_win[{w}]"),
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
    fn line(&mut self, s: impl AsRef<str>) {
        self.out.push_str(s.as_ref());
        self.out.push('\n');
    }
}

fn arr(a: [f32; 4]) -> String {
    format!("[{:?}, {:?}, {:?}, {:?}]", a[0], a[1], a[2], a[3])
}
