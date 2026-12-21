//! Turns a [`Ui`] tree into Rust source.
//!
//! Every element becomes a pair of functions with its attributes baked in as
//! literals: `n<k>` lays it out at the origin for a given available size and
//! returns its outer size, `w<k>` reports the width it wants inside a row.

use crate::model::*;
use crate::parse::const_name;
use std::fmt::Write;

pub fn generate(ui: &Ui) -> String {
    let mut spans = Vec::new();
    collect_lists(&ui.root, &mut spans, None);
    let mut g = Gen {
        out: String::new(),
        next: 0,
        lists: ui.lists.clone(),
        vars: ui.vars.clone(),
        getters: ui.getters.clone(),
        stores: ui.stores.iter().map(|s| s.name.clone()).collect(),
        store_rows: ui.stores.iter().map(|s| s.rows).collect(),
        spans,
        cur_list: std::cell::Cell::new(None),
        text_wrap: ui.texts.iter().map(|t| t.wrap).collect(),
        scroll_of: ui
            .scrolls
            .iter()
            .enumerate()
            .map(|(k, a)| (a.index, k))
            .collect(),
    };
    g.header(ui);
    g.tokens(ui);
    g.indices(ui);
    g.scripts(ui);
    g.initial(ui);
    g.meta(ui);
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
    lists: Vec<ListDef>,
    vars: Vec<Var>,
    getters: Vec<Getter>,
    stores: Vec<String>,
    /// Stores with one copy per list row: the list and the number of copies.
    store_rows: Vec<Option<(usize, usize)>>,
    /// Every `<list>` element in the tree.
    spans: Vec<Span>,
    /// The list whose item template is being generated.
    cur_list: std::cell::Cell<Option<usize>>,
    /// Whether each text label wraps.
    text_wrap: Vec<bool>,
    /// `<scroll>` box index -> area number.
    scroll_of: std::collections::HashMap<usize, usize>,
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
        self.cur_list.get().map_or(true, |c| c == l)
    }

    /// Store `s` as a place in code: `notes`, or for a component's state in
    /// a list row, that row's copy (`toggle_1[cx.slot]`).
    fn store_at(&self, s: usize, at: At) -> String {
        let name = &self.stores[s];
        let Some((l, _)) = self.store_rows[s] else {
            return name.clone();
        };
        let def = &self.lists[l];
        let row = match (self.cur_list.get() == Some(l), at, def.parent) {
            (true, At::Layout, None) => "cx.slot".to_string(),
            (true, At::Layout, Some(_)) => format!("cx.outer * {} + cx.slot", def.max),
            (true, _, None) => "i".into(),
            (true, _, Some(_)) => format!("i0 * {} + i", def.max),
            (false, At::Layout, _) => "cx.outer".into(),
            (false, _, _) => "i0".into(),
        };
        format!("{name}[{row}]")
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

    fn header(&mut self, ui: &Ui) {
        self.line(format!(
            "// @generated by rui-build from {}. Do not edit.",
            ui.source_name
        ));
        self.line("");
        self.line(ALLOW);
        self.line("pub const WINDOW: ::rui::WindowConfig = ::rui::WindowConfig {");
        self.line(format!("    title: {:?},", ui.title));
        self.line(format!("    width: {},", ui.width.round() as u32));
        self.line(format!("    height: {},", ui.height.round() as u32));
        self.line(format!("    min_width: {},", ui.min_width.round() as u32));
        self.line(format!("    min_height: {},", ui.min_height.round() as u32));
        self.line(format!("    background: {},", arr(ui.background)));
        self.line(format!("    resizable: {},", ui.resizable));
        self.line("};");
        self.line("");
    }

    fn tokens(&mut self, ui: &Ui) {
        self.line("/// The color tokens from the .rui file, for passing to color setters.");
        self.line(ALLOW);
        self.line("pub mod colors {");
        for (name, c) in &ui.colors {
            self.line(format!(
                "    pub const {}: [f32; 4] = {};",
                const_name(name),
                arr(*c)
            ));
        }
        self.line("}");
        self.line("");
    }

    fn indices(&mut self, ui: &Ui) {
        for (i, b) in ui.boxes.iter().enumerate() {
            if let (Some(id), false) = (&b.id, b.in_list) {
                self.line(ALLOW);
                self.line(format!("pub const BOX_{}: usize = {i};", const_name(id)));
            }
        }
        for (i, t) in ui.texts.iter().enumerate() {
            if let (Some(id), false) = (&t.id, t.in_list) {
                self.line(ALLOW);
                self.line(format!("pub const TEXT_{}: usize = {i};", const_name(id)));
            }
        }
        self.line("");
    }

    /// The `<rscript>` code, each in a module of its own (so their `use`s
    /// can't clash) whose items are re-exported here.
    fn scripts(&mut self, ui: &Ui) {
        for (k, sc) in ui.scripts.iter().enumerate() {
            match sc {
                // A file of its own: a real module, so `//!` docs and `use`s work.
                Script::Linked(p) => {
                    self.line(format!("#[path = {:?}]", p.display().to_string()));
                    self.line(format!("mod rui_script_{k};"));
                }
                Script::Inline { name, .. } => {
                    self.line(format!("mod rui_script_{k} {{"));
                    self.line("    #![allow(unused_imports)]");
                    self.line("    use super::*;");
                    self.line(format!(
                        "    include!(concat!(env!(\"OUT_DIR\"), \"/rui/scripts/{name}\"));"
                    ));
                    self.line("}");
                }
            }
            self.line(format!(
                "#[allow(unused_imports)]\npub use rui_script_{k}::*;"
            ));
        }
        if !ui.scripts.is_empty() {
            self.line("");
        }
    }

    /// After element `i` of a box (or label) array, the code that copies
    /// slot 0 of any list that ends there into the other slots.
    fn copy_slots(&mut self, i: usize, texts: bool, vec: &str) {
        // Inner lists first: an outer row is copied with its inner rows.
        for sp in self.spans.clone().into_iter().rev() {
            let (a, b) = if texts { sp.texts } else { sp.boxes };
            if b == i + 1 && b > a && sp.max > 1 {
                self.line(format!(
                    "    for _ in 1..{} {{ {vec}.extend_from_within({a}..{b}); }}",
                    sp.max
                ));
            }
        }
    }

    fn initial(&mut self, ui: &Ui) {
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("fn initial_boxes() -> ::std::vec::Vec<::rui::BoxInstance> {");
        self.line(format!(
            "    let mut b = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        for (i, bx) in ui.boxes.iter().enumerate() {
            if bx.copy {
                // Made by a copy loop; an outer list's last row may end here.
                self.copy_slots(i, false, "b");
                continue;
            }
            self.line(format!(
                "    b.push(::rui::BoxInstance {{ rect: [0.0; 4], bg_color_start: {}, bg_color_end: {}, shadow_color: {}, style: {}, border_color: {}, clip: [0.0; 4], extra: [{:?}, 0.0, 0.0, 0.0] }});",
                arr(bx.bg.0),
                arr(bx.bg.1),
                arr(bx.shadow.color),
                arr([bx.radius, bx.shadow.blur, bx.shadow.x, bx.shadow.y]),
                arr(bx.border.1),
                bx.border.0,
            ));
            self.copy_slots(i, false, "b");
        }
        self.line("    b");
        self.line("}");
        self.line("");
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("fn initial_texts() -> ::std::vec::Vec<::rui::TextLabel> {");
        self.line(format!(
            "    let mut t = ::std::vec::Vec::with_capacity({});",
            ui.texts.len()
        ));
        for (i, tx) in ui.texts.iter().enumerate() {
            if tx.copy {
                self.copy_slots(i, true, "t");
                continue;
            }
            let content = if tx.is_bound() {
                String::new()
            } else {
                tx.literal()
            };
            self.line(format!(
                "    t.push(::rui::TextLabel {{ text: ::std::borrow::Cow::Borrowed({content:?}), x: 0.0, y: 0.0, size: {:?}, weight: {}, color: {}, clip: None, scale: 1.0, wrap: 0.0 }});",
                tx.size,
                tx.weight,
                arr(tx.color)
            ));
            self.copy_slots(i, true, "t");
        }
        self.line("    t");
        self.line("}");
        self.line("");
    }

    fn meta(&mut self, ui: &Ui) {
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line(
            "static META: ::std::sync::LazyLock<::rui::Meta> = ::std::sync::LazyLock::new(|| {",
        );
        self.line(format!(
            "    let mut ids: ::std::vec::Vec<::std::option::Option<&'static str>> = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        self.line(format!(
            "    let mut transitions: ::std::vec::Vec<f32> = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        self.line("    #[allow(unused_mut)]");
        self.line("    let mut interactive: ::std::vec::Vec<::rui::Interactive> = ::std::vec::Vec::new();");
        // Interactive entries of slot 0 of each list, to copy into the other slots.
        let mut started = std::collections::HashSet::new();
        for (i, b) in ui.boxes.iter().enumerate() {
            for (k, sp) in self.spans.clone().iter().enumerate() {
                let interactive_slot = sp.boxes.0 == i
                    && ui.boxes[sp.boxes.0..sp.boxes.1]
                        .iter()
                        .any(|b| b.interact.is_some());
                if interactive_slot && !b.copy {
                    self.line(format!("    let slot0_{k} = interactive.len();"));
                    started.insert(k);
                }
            }
            if !b.copy {
                self.line(format!(
                    "    ids.push({:?}); transitions.push({:?});",
                    b.click_id().as_deref(),
                    b.transition
                ));
                if let Some(it) = &b.interact {
                    let opt_pair = |p: Option<([f32; 4], [f32; 4])>| match p {
                        Some((a, z)) => format!("Some(({}, {}))", arr(a), arr(z)),
                        None => "None".into(),
                    };
                    let opt = |c: Option<[f32; 4]>| {
                        c.map_or("None".into(), |c| format!("Some({})", arr(c)))
                    };
                    let shadow = it.hover_shadow.map_or("None".into(), |s| {
                        format!(
                            "Some(::rui::Shadow {{ x: {:?}, y: {:?}, blur: {:?}, color: {} }})",
                            s.x,
                            s.y,
                            s.blur,
                            arr(s.color)
                        )
                    });
                    self.line("    interactive.push(::rui::Interactive {");
                    self.line(format!("        id: {:?},", b.click_id().as_deref()));
                    self.line(format!("        index: {i},"));
                    self.line(format!("        boxes: {:?},", it.boxes));
                    self.line(format!("        texts: {:?},", it.texts));
                    self.line(format!("        hover_bg: {},", opt_pair(it.hover_bg)));
                    self.line(format!("        press_bg: {},", opt_pair(it.press_bg)));
                    self.line(format!("        hover_shadow: {shadow},"));
                    self.line(format!("        hover_border: {},", opt(it.hover_border)));
                    self.line(format!("        hover_scale: {:?},", it.hover_scale));
                    self.line(format!("        press_scale: {:?},", it.press_scale));
                    self.line(format!("        hover_lift: {:?},", it.hover_lift));
                    self.line(format!("        ripple: {},", opt(it.ripple)));
                    self.line(format!("        transition: {:?},", b.transition));
                    self.line(format!("        drag: {},", b.drag.is_some()));
                    self.line(format!("        edit: {},", b.input.is_some()));
                    self.line("    });");
                }
            }
            for (k, sp) in self.spans.clone().into_iter().enumerate().rev() {
                if sp.boxes.1 == i + 1 && sp.max > 1 {
                    let (sb, st) = sp.stride();
                    self.line(format!("    for _ in 1..{} {{", sp.max));
                    self.line(format!(
                        "        ids.extend_from_within({}..{});",
                        sp.boxes.0, sp.boxes.1
                    ));
                    self.line(format!(
                        "        transitions.extend_from_within({}..{});",
                        sp.boxes.0, sp.boxes.1
                    ));
                    self.line("    }");
                    if started.remove(&k) {
                        self.line(format!("    let slot1_{k} = interactive.len();"));
                        self.line(format!("    for i in 1..{} {{", sp.max));
                        self.line(format!("        for j in slot0_{k}..slot1_{k} {{"));
                        self.line("            let mut it = interactive[j].clone();");
                        self.line(format!("            it.index += i * {sb};"));
                        self.line(format!("            it.boxes = (it.boxes.0 + i * {sb}, it.boxes.1 + i * {sb});"));
                        self.line(format!("            it.texts = (it.texts.0 + i * {st}, it.texts.1 + i * {st});"));
                        self.line("            interactive.push(it);");
                        self.line("        }");
                        self.line("    }");
                    }
                }
            }
        }
        let lists: Vec<String> = self
            .spans
            .iter()
            .map(|sp| {
                format!(
                    "::rui::ListMeta {{ first_box: {}, stride: {}, max: {}, pitch: {:?}, parent: {:?} }}",
                    sp.boxes.0,
                    sp.stride().0,
                    sp.max,
                    sp.window.map_or(0.0, |w| w.1),
                    sp.parent
                )
            })
            .collect();
        self.line("    ::rui::Meta {");
        self.line("        box_ids: ids.leak(),");
        self.line("        transitions: transitions.leak(),");
        self.line("        interactive: interactive.leak(),");
        self.line(format!("        focus_color: {},", arr(ui.focus_color)));
        self.line(format!("        lists: &[{}],", lists.join(", ")));
        let layers: Vec<String> = ui
            .overlays
            .iter()
            .map(|o| {
                format!(
                    "::rui::Layer {{ boxes: {:?}, texts: {:?}, fixed: {}, hover: {:?} }}",
                    o.boxes,
                    o.texts,
                    !matches!(o.place, Place::Anchor | Place::AnchorTop),
                    o.anchor.filter(|_| o.hover)
                )
            })
            .collect();
        self.line(format!("        layers: &[{}],", layers.join(", ")));
        let images: Vec<String> = ui
            .boxes
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let img = b.image.as_ref()?;
                let list = self.innermost(i, false);
                Some(format!(
                    "::rui::ImageMeta {{ index: {i}, list: {list:?}, fit: {} }}",
                    img.fit
                ))
            })
            .collect();
        self.line(format!("        images: &[{}],", images.join(", ")));
        let scrolls: Vec<String> = ui
            .scrolls
            .iter()
            .map(|a| {
                format!(
                    "::rui::ScrollArea {{ index: {}, boxes: {:?}, texts: {:?} }}",
                    a.index, a.boxes, a.texts
                )
            })
            .collect();
        self.line(format!("        scrolls: &[{}],", scrolls.join(", ")));
        self.line("    }");
        self.line("});");
        self.line("");
    }

    fn layout(&mut self, ui: &Ui) {
        let kids = self.children(&ui.root);
        let overlay_fns: Vec<usize> = ui.overlays.iter().map(|o| self.node(&o.node)).collect();
        self.line(format!(
            "const ROOT_KIDS: &[::rui::layout::Child<UiState>] = &[{kids}];"
        ));
        self.line("");
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("fn layout_all(s: &mut UiState, width: f32, height: f32, measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2]) -> f32 {");
        self.line("    let mut boxes = ::std::mem::take(&mut s.rui_boxes);");
        self.line("    let mut texts = ::std::mem::take(&mut s.rui_texts);");
        self.line("    let v: &UiState = s;");
        self.line("    let mut cx = ::rui::layout::Cx::new(&mut boxes, &mut texts, measure);");
        self.line("    cx.window = width;");
        self.line("    let root = ::rui::layout::Stack { row: false, wrap: false, gap: 0.0, justify: ::rui::layout::Justify::Start, align: ::rui::layout::Align::Start };");
        self.line(
            "    let size = ::rui::layout::stack(v, &mut cx, &root, ROOT_KIDS, width, Some(height));",
        );
        // Overlays, against the window, after the page.
        for (o, k) in ui.overlays.iter().zip(overlay_fns) {
            let show = match &o.show {
                Some(e) => self.code(e, At::Layout),
                None => "true".into(),
            };
            let anchored = matches!(o.place, Place::Anchor | Place::AnchorTop);
            let side = matches!(o.place, Place::Left | Place::Right);
            let default_w = match o.place {
                Place::Left | Place::Right => "300.0_f32.min(width)",
                Place::Anchor | Place::AnchorTop => "220.0_f32.min(width - 16.0)",
                Place::TopRight | Place::BottomRight => "360.0_f32.min(width - 32.0)",
                _ => "560.0_f32.min(width - 32.0)",
            };
            self.line(format!("    if {show} {{"));
            if !o.hover {
                self.line(format!(
                    "        cx.boxes[{}].rect = [0.0, 0.0, width, {}];",
                    o.backdrop,
                    if anchored {
                        "height.max(size[1])"
                    } else {
                        "height"
                    }
                ));
            }
            self.line(format!(
                "        let anchor = {};",
                match o.anchor {
                    Some(a) => format!("cx.boxes[{a}].rect"),
                    None => "[0.0_f32; 4]".into(),
                }
            ));
            self.line(format!(
                "        let ow = w{k}(v, &mut cx, width).unwrap_or({default_w});"
            ));
            self.line(format!(
                "        let osz = n{k}(v, &mut cx, ow, {});",
                if side { "Some(height)" } else { "None" }
            ));
            self.line(format!(
                "        let (ox, oy) = ::rui::layout::place(::rui::layout::Place::{:?}, osz, [width, height], anchor);",
                o.place
            ));
            self.line(format!(
                "        cx.shift({:?}, {:?}, ox, oy);",
                o.node.boxes, o.node.texts
            ));
            self.line("    } else {");
            self.line(format!("        cx.hide({:?}, {:?});", o.boxes, o.texts));
            self.line("    }");
        }
        for (i, t) in ui.texts.iter().enumerate() {
            let Some(b) = t.clip_box else { continue };
            if t.copy {
                continue;
            }
            match self.innermost(i, true).map(|k| self.spans[k]) {
                Some(sp) => {
                    let (sb, st) = sp.stride();
                    let mut bx = if (sp.boxes.0..sp.boxes.1).contains(&b) {
                        format!("{b} + i * {sb}")
                    } else {
                        b.to_string()
                    };
                    match sp.parent.map(|p| self.spans[p]) {
                        None => self.line(format!(
                            "    for i in 0..{} {{ cx.clip_text({i} + i * {st}, {bx}); }}",
                            sp.max
                        )),
                        Some(o) => {
                            let (osb, ost) = o.stride();
                            if (o.boxes.0..o.boxes.1).contains(&b) {
                                bx = format!("{bx} + o * {osb}");
                            }
                            self.line(format!(
                                "    for o in 0..{} {{ for i in 0..{} {{ cx.clip_text({i} + o * {ost} + i * {st}, {bx}); }} }}",
                                o.max, sp.max
                            ));
                        }
                    }
                }
                None => self.line(format!("    cx.clip_text({i}, {b});")),
            }
        }
        if !ui.scrolls.is_empty() {
            self.line("    let extents = ::std::mem::take(&mut cx.extents);");
        }
        self.line("    drop(cx);");
        if !ui.scrolls.is_empty() {
            self.line("    s.rui_extents = extents;");
        }
        self.line("    s.rui_boxes = boxes;");
        self.line("    s.rui_texts = texts;");
        self.line("    size[1]");
        self.line("}");
        self.line("");
    }

    /// Emits the functions for `nodes` and returns their `Child` descriptors.
    fn children(&mut self, nodes: &[Node]) -> String {
        let mut items = Vec::new();
        for n in nodes {
            let k = self.node(n);
            items.push(format!(
                "::rui::layout::Child {{ layout: n{k}, width: w{k}, fill: {}, min_width: {:?}, boxes: {:?}, texts: {:?} }}",
                n.height == Height::Fill,
                n.min_width + n.margin.left + n.margin.right,
                n.boxes,
                n.texts,
            ));
        }
        items.join(", ")
    }

    fn node(&mut self, n: &Node) -> usize {
        let k = self.next;
        self.next += 1;
        match &n.kind {
            NodeKind::Text(t) => {
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                self.hidden_check(n, false);
                let wrap = self.text_wrap[*t];
                self.line(format!("    let size = cx.text_size({t}, aw, {wrap});"));
                self.line(format!("    let t = &mut cx.texts[{t} + cx.ot];"));
                self.line("    t.x = 0.0;");
                self.line("    t.y = 0.0;");
                self.line("    size");
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.hidden_check(n, true);
                if self.text_wrap[*t] {
                    // Too long for the line: take what is left, and wrap.
                    self.line(format!("    let w = cx.measure_text({t});"));
                    self.line("    if w > aw + 0.5 { None } else { Some(w) }");
                } else {
                    self.line(format!("    Some(cx.measure_text({t}))"));
                }
                self.line("}");
            }
            NodeKind::List(l) => {
                let outer_list = self.cur_list.replace(Some(l.list));
                let item = self.node(&l.item);
                self.cur_list.set(outer_list);
                let def = self.lists[l.list].clone();
                let name = match def.parent {
                    None => format!("{}.{}", self.stores[def.store], def.name),
                    // This outer row's own list: the outer row is cx.slot here.
                    Some(p) => format!(
                        "{}.{}[cx.slot].{}",
                        self.stores[def.store], self.lists[p].name, def.name
                    ),
                };
                let max = self
                    .spans
                    .iter()
                    .find(|sp| sp.boxes == l.slot_boxes && sp.texts == l.slot_texts)
                    .map_or(def.max, |sp| sp.max);
                self.line(format!(
                    "const LIST{k}: ::rui::layout::List<UiState> = ::rui::layout::List {{ item: n{item}, width: w{item}, row: {}, gap: {:?}, align: ::rui::layout::Align::{:?}, max: {max}, boxes: {:?}, texts: {:?} }};",
                    l.row, l.gap, l.align, l.slot_boxes, l.slot_texts
                ));
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                match l.window {
                    Some((w, pitch)) => self.line(format!(
                        "    ::rui::layout::window(v, cx, &LIST{k}, v.{name}.len(), v.rui_win[{w}], {pitch:?}, aw)"
                    )),
                    None => {
                        if def.parent.is_some() {
                            self.line("    cx.outer = cx.slot;");
                        }
                        self.line(format!(
                            "    ::rui::layout::list(v, cx, &LIST{k}, v.{name}.len(), aw)"
                        ))
                    }
                }
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.line("    None");
                self.line("}");
            }
            NodeKind::Container(c) => {
                let kids = self.children(&c.children);
                self.line(format!(
                    "const KIDS{k}: &[::rui::layout::Child<UiState>] = &[{kids}];"
                ));
                let variants = Self::variants(n);
                for (j, (_, v)) in variants.iter().enumerate() {
                    let NodeKind::Container(vc) = &v.kind else {
                        unreachable!()
                    };
                    let name = Self::stack_name(k, j);
                    self.line(format!(
                        "const {name}: ::rui::layout::Stack = ::rui::layout::Stack {{ row: {}, wrap: {}, gap: {:?}, justify: ::rui::layout::Justify::{:?}, align: ::rui::layout::Align::{:?} }};",
                        vc.row, vc.wrap, vc.gap, vc.justify, vc.align
                    ));
                }
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                self.hidden_check(n, false);
                self.by_window(&variants, |g, j, v| {
                    g.container_body(v, c, k, &Self::stack_name(k, j))
                });
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::rui::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.hidden_check(n, true);
                self.by_window(&variants, |g, j, v| {
                    if v.width == Width::Auto {
                        g.line("    None");
                    } else {
                        let NodeKind::Container(vc) = &v.kind else {
                            unreachable!()
                        };
                        let width = g.width_expr(
                            v,
                            k,
                            &Self::stack_name(k, j),
                            vc.padding.left + vc.padding.right,
                        );
                        g.line(format!(
                            "    Some({width} + {:?})",
                            v.margin.left + v.margin.right
                        ));
                    }
                });
                self.line("}");
            }
        }
        k
    }

    /// The element and its `md:` variants, with the window width each starts at.
    fn variants(n: &Node) -> Vec<(f32, &Node)> {
        std::iter::once((0.0, n))
            .chain(n.alts.iter().map(|(w, a)| (*w, a)))
            .collect()
    }

    fn stack_name(k: usize, j: usize) -> String {
        if j == 0 {
            format!("STACK{k}")
        } else {
            format!("STACK{k}_{j}")
        }
    }

    /// `body` for each variant, picked by window width (widest first).
    fn by_window(
        &mut self,
        variants: &[(f32, &Node)],
        mut body: impl FnMut(&mut Self, usize, &Node),
    ) {
        if variants.len() == 1 {
            body(self, 0, variants[0].1);
            return;
        }
        for (j, (w, v)) in variants.iter().enumerate().rev() {
            if j == variants.len() - 1 {
                self.line(format!("    if cx.window >= {w:?} {{"));
            } else if j > 0 {
                self.line(format!("    }} else if cx.window >= {w:?} {{"));
            } else {
                self.line("    } else {");
            }
            body(self, j, v);
        }
        self.line("    }");
    }

    /// The `hidden` utility, and `md:hidden` / `md:block` variants.
    fn hidden_check(&mut self, n: &Node, width_fn: bool) {
        let variants = Self::variants(n);
        if variants.iter().all(|(_, v)| !v.hidden) {
            return;
        }
        let mut cond = String::new();
        for (j, (w, v)) in variants.iter().enumerate().rev() {
            if j == 0 {
                cond.push_str(&v.hidden.to_string());
            } else {
                cond.push_str(&format!(
                    "if cx.window >= {w:?} {{ {} }} else {{ ",
                    v.hidden
                ));
            }
        }
        cond.push_str(&" }".repeat(variants.len() - 1));
        if width_fn {
            self.line(format!("    if {cond} {{ return Some(0.0); }}"));
        } else {
            self.line(format!(
                "    if {cond} {{ cx.hide({:?}, {:?}); return [0.0, 0.0]; }}",
                n.boxes, n.texts
            ));
        }
    }

    /// A container's layout, ending in its outer size: `n` is the element
    /// (or one of its variants), `c` the container with the children.
    fn container_body(&mut self, n: &Node, c: &Container, k: usize, stack_name: &str) {
        let NodeKind::Container(vc) = &n.kind else {
            unreachable!()
        };
        let (m, p) = (n.margin, vc.padding);
        let width = self.width_expr(n, k, stack_name, p.left + p.right);
        let kid_boxes = match c.box_index {
            Some(b) => (b + 1, n.boxes.1),
            None => n.boxes,
        };
        self.line(format!("    let w: f32 = {width};"));
        let (pw, ph) = (p.left + p.right, p.top + p.bottom);
        let stack =
            format!("::rui::layout::stack(v, cx, &{stack_name}, KIDS{k}, (w - {pw:?}).max(0.0)");
        if let Some(&area) = c.box_index.and_then(|b| self.scroll_of.get(&b)) {
            // A scroll area: its own height, and content as tall as it is.
            let h = match &n.height {
                Height::Px(h) => format!("{h:?}_f32"),
                Height::Expr(e) => format!("{}.max(0.0)", self.code(e, At::Layout)),
                _ => format!(
                    "ah.map_or(0.0, |ah| (ah - {:?}).max(0.0))",
                    m.top + m.bottom
                ),
            };
            self.line(format!("    let h = ({h}).max({:?});", n.min_height));
            self.line(format!("    let inner = {stack}, None);"));
            self.line(format!("    cx.extent({area}, inner[1] + {ph:?});"));
        } else {
            let fixed = match &n.height {
                Height::Auto => None,
                Height::Px(h) => Some(format!("{h:?}_f32")),
                Height::Expr(e) => Some(format!("{}.max(0.0)", self.code(e, At::Layout))),
                Height::Fill => {
                    // Known only when the parent has a height to share out.
                    self.line(format!(
                        "    let fixed_h = ah.map(|ah| (ah - {:?}).max(0.0));",
                        m.top + m.bottom
                    ));
                    self.line(format!(
                        "    let inner = {stack}, fixed_h.map(|h| (h - {ph:?}).max(0.0)));"
                    ));
                    self.line(format!(
                    "    let h = fixed_h.map_or(inner[1] + {ph:?}, |h| h.max(inner[1] + {ph:?})).max({:?});",
                    n.min_height
                ));
                    None
                }
            };
            match (&n.height, fixed) {
                (Height::Fill, _) => {}
                (_, Some(fixed)) => {
                    self.line(format!("    let h = ({fixed}).max({:?});", n.min_height));
                    self.line(format!("    {stack}, Some((h - {ph:?}).max(0.0)));"));
                }
                (_, None) => {
                    self.line(format!("    let inner = {stack}, None);"));
                    self.line(format!(
                        "    let h = (inner[1] + {ph:?}).max({:?});",
                        n.min_height
                    ));
                }
            }
        }
        self.line(format!(
            "    cx.shift({kid_boxes:?}, {:?}, {:?}, {:?});",
            n.texts,
            m.left + p.left,
            m.top + p.top
        ));
        if let Some(b) = c.box_index {
            self.line(format!(
                "    cx.boxes[{b} + cx.ob].rect = [{:?}, {:?}, w, h];",
                m.left, m.top
            ));
        }
        self.line(format!(
            "    [w + {:?}, h + {:?}]",
            m.left + m.right,
            m.top + m.bottom
        ));
    }

    /// Starts a layout (or width) function with `show="{cond}"`: when false the
    /// element is hidden and takes no space.
    fn hide_unless(&mut self, n: &Node, width_fn: bool) {
        let Some(cond) = &n.show else { return };
        let cond = self.code(cond, At::Layout);
        if width_fn {
            self.line(format!("    if !{cond} {{ return Some(0.0); }}"));
        } else {
            self.line(format!(
                "    if !{cond} {{ cx.hide({:?}, {:?}); return [0.0, 0.0]; }}",
                n.boxes, n.texts
            ));
        }
    }

    /// Rust for an expression, run `at` a kind of place.
    fn code(&self, e: &Expr, at: At) -> String {
        let sym = |s: &Sym| self.sym(s, at);
        let c = e.rust(&sym);
        if c.starts_with('(') || c.starts_with('!') {
            c
        } else {
            format!("({c})")
        }
    }

    fn sym(&self, s: &Sym, at: At) -> String {
        let base = if at == At::Layout { "v" } else { "self" };
        let read = |place: String, access: Access, call: bool| {
            let place = if call { format!("{place}()") } else { place };
            match access {
                Access::Plain => place,
                Access::Num => format!("({place} as f32)"),
                Access::Text if call => format!("::rui::__text({place})"),
                Access::Text => format!("::rui::__text(&{place})"),
            }
        };
        match s {
            Sym::Var(i) => {
                let v = &self.vars[*i];
                read(
                    format!("{base}.{}.{}", self.store_at(v.store, at), v.name),
                    v.access,
                    false,
                )
            }
            Sym::ListLen(l) => {
                let d = &self.lists[*l];
                // A virtual list shows every item; others at most `max`.
                if self
                    .spans
                    .iter()
                    .any(|sp| sp.list == *l && sp.window.is_some())
                {
                    format!("({base}.{}.{}.len() as f32)", self.stores[d.store], d.name)
                } else {
                    format!(
                        "({base}.{}.{}.len().min({}) as f32)",
                        self.stores[d.store], d.name, d.max
                    )
                }
            }
            Sym::Getter(g) => {
                let g = &self.getters[*g];
                read(
                    format!("{base}.{}.{}", self.store_at(g.store, at), g.name),
                    g.access,
                    true,
                )
            }
            Sym::Item {
                list,
                field,
                access,
                call,
                ..
            } => {
                // The current row's item, or in a nested list the outer row's.
                let own = self.is_own(*list);
                let place = match at {
                    At::Layout => {
                        let l = &self.lists[*list];
                        let s = &self.stores[l.store];
                        match l.parent {
                            None if own => format!("v.{s}.{}[cx.slot]", l.name),
                            None => format!("v.{s}.{}[cx.outer]", l.name),
                            Some(p) => format!(
                                "v.{s}.{}[cx.outer].{}[cx.slot]",
                                self.lists[p].name, l.name
                            ),
                        }
                    }
                    _ if own => "it".into(),
                    _ => "it0".into(),
                };
                read(format!("{place}.{field}"), *access, *call)
            }
            Sym::Index(list) => {
                let own = self.is_own(*list);
                match (at, own) {
                    (At::Layout, true) => "(cx.slot as f32)".into(),
                    (At::Layout, false) => "(cx.outer as f32)".into(),
                    (_, true) => "(i as f32)".into(),
                    (_, false) => "(i0 as f32)".into(),
                }
            }
            Sym::Focused(k) => format!("({base}.rui_focus == ::std::option::Option::Some({k}))"),
            Sym::Event(0) => "ex".into(),
            Sym::Event(_) => "ey".into(),
        }
    }

    /// The element's own width (border box) for an available width `aw`, clamped.
    fn width_expr(&self, n: &Node, k: usize, stack: &str, padding: f32) -> String {
        let m = n.margin.left + n.margin.right;
        let base = match &n.width {
            Width::Auto => format!("(aw - {m:?})"),
            Width::Fit => {
                format!("(::rui::layout::fit(v, cx, &{stack}, KIDS{k}, aw) + {padding:?})")
            }
            Width::Px(w) => format!("{w:?}_f32"),
            Width::Percent(p) => format!("(aw * {:?})", p / 100.0),
            Width::Expr(e) => self.code(e, At::Layout),
            Width::ExprPercent(e) => format!("(aw * {} / 100.0)", self.code(e, At::Layout)),
        };
        let max = n
            .max_width
            .map_or(String::new(), |x| format!(".min({x:?})"));
        // For a flexible element min-width is the point where its row wraps, so the
        // parent already respects it; clamping again here would overflow narrow windows.
        let min = if n.width == Width::Auto {
            0.0
        } else {
            n.min_width
        };
        format!("{base}.max({min:?}){max}.max(0.0)")
    }

    /// `self.x` and `self.rui_prev.x` for change slot `i`.
    fn slot_place(&self, ui: &Ui, i: usize) -> String {
        if !ui.inputs.is_empty() && i == ui.focus_slot() {
            return "rui_focus".into();
        }
        let roots = ui.roots();
        let (nv, nl) = (ui.vars.len(), roots.len());
        if i < nv {
            let v = &ui.vars[i];
            let st = &ui.stores[v.store];
            if st.rows.is_some() {
                // One copy per row: compared as a whole.
                return st.name.clone();
            }
            format!("{}.{}", st.name, v.name)
        } else if i < nv + nl {
            let l = &ui.lists[roots[i - nv]];
            format!("{}.{}", ui.stores[l.store].name, l.name)
        } else {
            ui.stores[ui.wholes()[i - nv - nl]].name.clone()
        }
    }

    /// `c[1] || c[4]` for the slots in `deps`, or `true` when there are none.
    fn changed(deps: &[usize]) -> String {
        if deps.is_empty() {
            return "true".into();
        }
        deps.iter()
            .map(|d| format!("c[{d}]"))
            .collect::<Vec<_>>()
            .join(" || ")
    }

    fn state(&mut self, ui: &Ui) {
        let n = ui.slot_count();
        let fields = |g: &mut Self, prefix: &str| {
            for st in &ui.stores {
                match st.rows {
                    None => g.line(format!("    {prefix}{}: {},", st.name, st.ty)),
                    // A component's state, one copy per row of its list.
                    Some(_) => g.line(format!(
                        "    {prefix}{}: ::std::vec::Vec<{}>,",
                        st.name, st.ty
                    )),
                }
            }
        };
        let inits = |g: &mut Self, indent: &str| {
            for st in &ui.stores {
                match st.rows {
                    None => g.line(format!(
                        "{indent}{}: ::std::default::Default::default(),",
                        st.name
                    )),
                    Some((_, n)) => g.line(format!(
                        "{indent}{}: ::std::vec![::std::default::Default::default(); {n}],",
                        st.name
                    )),
                }
            }
        };

        self.line("/// What the UI showed last, to find what changed.");
        self.line("#[derive(Clone)]");
        self.line("struct RuiPrev {");
        fields(self, "");
        if !ui.inputs.is_empty() {
            self.line("    rui_focus: ::std::option::Option<usize>,");
        }
        self.line("}");
        self.line("");
        self.line("/// The UI's state: one field per store. Change the stores directly; after");
        self.line("/// every event rui compares them with what is shown and updates what changed.");
        self.line("pub struct UiState {");
        fields(self, "pub ");
        if !ui.inputs.is_empty() {
            self.line("    rui_focus: ::std::option::Option<usize>,");
            self.line("    /// The caret and selection in the focused input.");
            self.line("    rui_sel: ::rui::Sel,");
            self.line("    /// The input `rui_sel` belongs to.");
            self.line("    rui_sel_of: ::std::option::Option<usize>,");
        }
        let nw = self.windows();
        if !ui.scrolls.is_empty() {
            self.line("    /// Content height of each scroll area, from the last layout.");
            self.line("    rui_extents: ::std::vec::Vec<f32>,");
        }
        if nw > 0 {
            self.line("    /// First row shown by each virtual list.");
            self.line(format!("    rui_win: [usize; {nw}],"));
        }
        self.line("    #[allow(dead_code)]");
        self.line("    rui_prev: RuiPrev,");
        self.line("    rui_boxes: ::std::vec::Vec<::rui::BoxInstance>,");
        self.line("    rui_texts: ::std::vec::Vec<::rui::TextLabel>,");
        self.line("    rui_dirty: bool,");
        self.line("}");
        self.line("");
        self.line(ALLOW);
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("impl UiState {");
        self.line("    pub fn new() -> Self {");
        self.line("        let mut s = Self {");
        inits(self, "            ");
        let focus = if ui.inputs.is_empty() {
            ""
        } else {
            "rui_focus: None,"
        };
        if !focus.is_empty() {
            self.line(format!("            {focus}"));
            self.line("            rui_sel: ::rui::Sel::at(0),");
            self.line("            rui_sel_of: None,");
        }
        if nw > 0 {
            self.line(format!("            rui_win: [0; {nw}],"));
        }
        if !ui.scrolls.is_empty() {
            self.line("            rui_extents: ::std::vec::Vec::new(),");
        }
        self.line("            rui_prev: RuiPrev {");
        inits(self, "                ");
        if !focus.is_empty() {
            self.line(format!("                {focus}"));
        }
        self.line("            },");
        self.line("            rui_boxes: initial_boxes(),");
        self.line("            rui_texts: initial_texts(),");
        self.line("            rui_dirty: true,");
        self.line("        };");
        for st in &ui.stores {
            let Some(a) = &st.init else { continue };
            match st.rows {
                None => self.line(format!("        {}", a.call_on("s", ""))),
                Some(_) => {
                    let mut each = a.clone();
                    each.store = format!("{}[r]", st.name);
                    self.line(format!(
                        "        for r in 0..s.{}.len() {}",
                        st.name,
                        each.call_on("s", "")
                    ));
                }
            }
        }
        if let Some(k) = ui.autofocus {
            self.line(format!(
                "        s.rui_focus = ::std::option::Option::Some({k});"
            ));
        }
        self.line(format!("        s.rui_apply(&[true; {n}]);"));
        // The previous state starts equal to the state, so lists that start
        // with items must be written in full once.
        for li in 0..ui.lists.len() {
            if self.spans.iter().any(|sp| sp.list == li) {
                self.line(format!("        s.rui_fill_{li}(true);"));
            }
        }
        for st in &ui.stores {
            self.line(format!(
                "        s.rui_prev.{0}.clone_from(&s.{0});",
                st.name
            ));
        }
        if !ui.inputs.is_empty() {
            self.line("        s.rui_prev.rui_focus = s.rui_focus;");
        }
        self.line("        s");
        self.line("    }");
        self.focus_api(ui);
        self.editing_fn(ui);
        self.apply(ui);
        for li in 0..ui.lists.len() {
            if self.spans.iter().any(|sp| sp.list == li) {
                self.fill(ui, li);
            }
        }
        self.line("}");
        self.line("");
        self.line("impl ::std::default::Default for UiState {");
        self.line("    fn default() -> Self {");
        self.line("        Self::new()");
        self.line("    }");
        self.line("}");
        self.line("");
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("impl ::rui::View for UiState {");
        self.line("    fn layout(&mut self, width: f32, height: f32, measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2]) -> f32 {");
        self.line("        self.rui_dirty = false;");
        self.line("        layout_all(self, width, height, measure)");
        self.line("    }");
        self.line("    fn boxes(&self) -> &[::rui::BoxInstance] {");
        self.line("        &self.rui_boxes");
        self.line("    }");
        self.line("    fn texts(&self) -> &[::rui::TextLabel] {");
        self.line("        &self.rui_texts");
        self.line("    }");
        self.line("    fn meta(&self) -> &'static ::rui::Meta {");
        self.line("        &META");
        self.line("    }");
        self.line("    fn dirty(&self) -> bool {");
        self.line("        self.rui_dirty");
        self.line("    }");
        self.line("    fn sync(&mut self) -> bool {");
        let cmp: Vec<String> = (0..n)
            .map(|i| {
                let p = self.slot_place(ui, i);
                format!("self.{p} != self.rui_prev.{p}")
            })
            .collect();
        self.line(format!(
            "        let c: [bool; {n}] = [{}];",
            cmp.join(", ")
        ));
        self.line("        if !c.contains(&true) {");
        self.line("            return false;");
        self.line("        }");
        self.line("        self.rui_apply(&c);");
        for i in 0..n {
            let p = self.slot_place(ui, i);
            self.line(format!(
                "        if c[{i}] {{ self.rui_prev.{p}.clone_from(&self.{p}); }}"
            ));
        }
        self.line("        self.rui_dirty = true;");
        self.line("        true");
        self.line("    }");
        self.action(ui);
        self.drag(ui);
        self.image_fn(ui);
        self.window_fns(ui);
        if !ui.scrolls.is_empty() {
            self.line("    fn extent(&self, area: usize) -> f32 {");
            self.line("        self.rui_extents.get(area).copied().unwrap_or(0.0)");
            self.line("    }");
        }
        self.key(ui);
        if !ui.inputs.is_empty() {
            self.line("    fn editing(&mut self) -> ::std::option::Option<::rui::Editing<'_>> {");
            self.line("        self.rui_editing()");
            self.line("    }");
            self.line("    fn edited(&mut self) {");
            self.line("        self.rui_changed();");
            self.line("    }");
        }
        self.line("}");
    }

    /// `rui_editing`: the focused input's text and selection. A newly
    /// focused input gets its caret at the end.
    fn editing_fn(&mut self, ui: &Ui) {
        if ui.inputs.is_empty() {
            return;
        }
        self.line("");
        self.line("    fn rui_editing(&mut self) -> ::std::option::Option<::rui::Editing<'_>> {");
        self.line("        let f = self.rui_focus?;");
        self.line("        let (text, max, multiline, label, id) = match f {");
        for (k, i) in ui.inputs.iter().enumerate() {
            let place = self.slot_place(ui, i.var);
            let label = match i.label {
                Some(l) => format!("::std::option::Option::Some({l})"),
                None => "::std::option::Option::None".into(),
            };
            self.line(format!(
                "            {k} => (&mut self.{place}, {}, {}, {label}, {:?}),",
                i.max, i.multiline, i.id
            ));
        }
        self.line("            _ => return ::std::option::Option::None,");
        self.line("        };");
        self.line("        if self.rui_sel_of != ::std::option::Option::Some(f) {");
        self.line("            self.rui_sel_of = ::std::option::Option::Some(f);");
        self.line("            self.rui_sel = ::rui::Sel::at(text.chars().count());");
        self.line("        }");
        self.line("        self.rui_sel.clamp(text.chars().count());");
        self.line("        ::std::option::Option::Some(::rui::Editing { text, sel: &mut self.rui_sel, max, multiline, label, id })");
        self.line("    }");
        self.line("");
        self.line("    /// Runs the focused input's @change.");
        self.line("    fn rui_changed(&mut self) {");
        self.line("        match self.rui_focus {");
        for (k, i) in ui.inputs.iter().enumerate() {
            if let Some(a) = &i.change {
                self.line(format!(
                    "            ::std::option::Option::Some({k}) => {{ {} }}",
                    self.run(a)
                ));
            }
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
    }

    /// `focus` / `focused_input`, for apps that move the keyboard themselves.
    fn focus_api(&mut self, ui: &Ui) {
        if ui.inputs.is_empty() {
            return;
        }
        self.line("");
        self.line("    /// Gives the keyboard to the input box editing `path` (as written in");
        self.line("    /// `input=\"...\"`), or to none.");
        self.line("    pub fn focus(&mut self, path: ::std::option::Option<&str>) {");
        self.line("        self.rui_focus = match path {");
        for (k, i) in ui.inputs.iter().enumerate() {
            self.line(format!("            ::std::option::Option::Some({:?}) => ::std::option::Option::Some({k}),", i.path));
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        };");
        self.line("    }");
        self.line("");
        self.line("    /// The path of the input box that has the keyboard.");
        self.line("    pub fn focused_input(&self) -> ::std::option::Option<&'static str> {");
        let paths: Vec<String> = ui.inputs.iter().map(|i| format!("{:?}", i.path)).collect();
        self.line(format!(
            "        self.rui_focus.map(|k| [{}][k])",
            paths.join(", ")
        ));
        self.line("    }");
    }

    /// Keys for the focused input: editing, Tab between inputs, Enter to submit.
    fn key(&mut self, ui: &Ui) {
        let closing: Vec<&Overlay> = ui.overlays.iter().filter(|o| o.close.is_some()).collect();
        if ui.inputs.is_empty() && closing.is_empty() {
            return;
        }
        let n = ui.inputs.len();
        self.line("    fn key(&mut self, key: &::rui::KeyPress) -> bool {");
        self.line("        use ::rui::NamedKey;");
        if !closing.is_empty() {
            // Esc closes the top open overlay.
            self.line("        if key.is(NamedKey::Escape) {");
            for o in closing.iter().rev() {
                let show = match &o.show {
                    Some(e) => self.code(e, At::Method),
                    None => "true".into(),
                };
                let run = self.run(o.close.as_ref().expect("filtered"));
                self.line(format!("            if {show} {{ {run} return true; }}"));
            }
            self.line("        }");
        }
        if ui.inputs.is_empty() {
            self.line("        false");
            self.line("    }");
            return;
        }
        self.line(
            "        let ::std::option::Option::Some(f) = self.rui_focus else { return false };",
        );
        self.line("        if key.is(NamedKey::Escape) {");
        self.line("            self.rui_focus = ::std::option::Option::None;");
        self.line("            return true;");
        self.line("        }");
        self.line("        if key.is(NamedKey::Tab) && !key.ctrl() && !key.alt() {");
        self.line(format!("            self.rui_focus = ::std::option::Option::Some(if key.shift() {{ (f + {n} - 1) % {n} }} else {{ (f + 1) % {n} }});"));
        self.line("            return true;");
        self.line("        }");
        let multi: Vec<String> = ui
            .inputs
            .iter()
            .enumerate()
            .filter(|(_, i)| i.multiline)
            .map(|(k, _)| k.to_string())
            .collect();
        let plain_enter = if multi.is_empty() {
            "".to_string()
        } else {
            // A textarea takes Enter as a new line; Ctrl+Enter submits.
            format!(" && (key.ctrl() || !matches!(f, {}))", multi.join(" | "))
        };
        self.line(format!(
            "        if key.is(NamedKey::Enter){plain_enter} {{"
        ));
        self.line("            match f {");
        for (k, i) in ui.inputs.iter().enumerate() {
            if let Some(a) = &i.submit {
                self.line(format!("                {k} => {},", self.run(a)));
            }
        }
        self.line("                _ => {}");
        self.line("            }");
        self.line("            return true;");
        self.line("        }");
        self.line("        let Some(e) = self.rui_editing() else { return false };");
        self.line("        match ::rui::edit::key(e.text, e.sel, key, e.max, e.multiline) {");
        self.line("            ::rui::edit::Outcome::Ignored => false,");
        self.line("            ::rui::edit::Outcome::Moved => true,");
        self.line("            ::rui::edit::Outcome::Changed => {");
        self.line("                self.rui_changed();");
        self.line("                true");
        self.line("            }");
        self.line("        }");
        self.line("    }");
    }

    /// Writes every binding whose inputs changed (`c`, one flag per slot).
    fn apply(&mut self, ui: &Ui) {
        let n = ui.slot_count();
        self.line("");
        self.line("    #[allow(unused_variables)]");
        self.line(format!("    fn rui_apply(&mut self, c: &[bool; {n}]) {{"));
        for (i, b) in ui.boxes.iter().enumerate() {
            let Some(e) = &b.bind_bg else { continue };
            if b.in_list {
                continue;
            }
            let cond = Self::changed(&ui.deps(e, None));
            let e = self.code(e, At::Method);
            self.line(format!(
                "        if {cond} {{ let x = {e}; self.rui_boxes[{i}].bg_color_start = x; self.rui_boxes[{i}].bg_color_end = x; }}"
            ));
        }
        for (i, t) in ui.texts.iter().enumerate() {
            if t.in_list {
                continue;
            }
            if let Some(e) = &t.bind_color {
                let cond = Self::changed(&ui.deps(e, None));
                let e = self.code(e, At::Method);
                self.line(format!(
                    "        if {cond} {{ self.rui_texts[{i}].color = {e}; }}"
                ));
            }
            if t.is_bound() {
                let mut deps = Vec::new();
                for seg in &t.template {
                    if let Segment::Expr { expr, .. } = seg {
                        deps.extend(ui.deps(expr, None));
                    }
                }
                deps.sort_unstable();
                deps.dedup();
                let cond = Self::changed(&deps);
                let s = self.format_call(&t.template);
                self.line(format!("        if {cond} {{"));
                self.line(format!("            let s = {s};"));
                self.line(format!(
                    "            if self.rui_texts[{i}].text != s.as_str() {{ self.rui_texts[{i}].text = ::std::borrow::Cow::Owned(s); }}"
                ));
                self.line("        }");
            }
        }
        for (li, l) in ui.lists.iter().enumerate() {
            // The list itself, plus anything else its item bindings read.
            let mut deps = vec![ui.list_slot(li)];
            for sp in self.spans.iter().filter(|sp| sp.list == li) {
                for b in &ui.boxes[sp.boxes.0..sp.boxes.1] {
                    if let Some(e) = &b.bind_bg {
                        deps.extend(ui.deps(e, Some(li)));
                    }
                }
                for t in &ui.texts[sp.texts.0..sp.texts.1] {
                    if let Some(e) = &t.bind_color {
                        deps.extend(ui.deps(e, Some(li)));
                    }
                    for seg in &t.template {
                        if let Segment::Expr { expr, .. } = seg {
                            deps.extend(ui.deps(expr, Some(li)));
                        }
                    }
                }
            }
            deps.sort_unstable();
            deps.dedup();
            // Something outside the items changed: every row; else only changed rows.
            if !self.spans.iter().any(|sp| sp.list == li) {
                continue;
            }
            let _ = l;
            let own = ui.list_slot(li);
            let others: Vec<usize> = deps.into_iter().filter(|&d| d != own).collect();
            let name = li;
            if others.is_empty() {
                self.line(format!(
                    "        if c[{own}] {{ self.rui_fill_{name}(false); }}"
                ));
            } else {
                self.line(format!(
                    "        if {} {{ self.rui_fill_{name}(true); }} else if c[{own}] {{ self.rui_fill_{name}(false); }}",
                    Self::changed(&others)
                ));
            }
        }
        self.line("    }");
    }

    /// The code that writes each item of list `li` into its slots.
    fn fill(&mut self, ui: &Ui, li: usize) {
        let l = &ui.lists[li];
        self.line("");
        self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
        self.line(format!(
            "    /// Writes the items of `{}` into their slots: all of them, or only",
            l.name
        ));
        self.line("    /// those that differ from what is shown.");
        self.line(format!("    fn rui_fill_{li}(&mut self, all: bool) {{"));
        let store = &ui.stores[l.store].name;
        let spans: Vec<(usize, Span)> = self
            .spans
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, sp)| sp.list == li)
            .collect();
        let prev_cur = self.cur_list.replace(Some(li));
        for (k, sp) in spans {
            let (sb, st) = sp.stride();
            // Labels and boxes of lists inside this one's rows are theirs to fill.
            let inner: Vec<Span> = self
                .spans
                .iter()
                .filter(|x| x.parent == Some(k))
                .copied()
                .collect();
            let skip_box = |i: usize| {
                inner
                    .iter()
                    .any(|x| (x.all_boxes.0..x.all_boxes.1).contains(&i))
            };
            let skip_text = |i: usize| {
                inner
                    .iter()
                    .any(|x| (x.all_texts.0..x.all_texts.1).contains(&i))
            };
            let (bo, to) = match sp.parent.map(|p| self.spans[p]) {
                None => {
                    let path = format!("{store}.{}", l.name);
                    let first = sp.first();
                    self.line(format!("        let first = {first};"));
                    self.line(format!(
                        "        for (slot, it) in self.{path}.iter().skip(first).take({}).enumerate() {{",
                        sp.max
                    ));
                    self.line("            let i = first + slot;");
                    self.line(format!(
                        "            if !all && self.rui_prev.{path}.get(first + slot) == Some(it) {{ continue; }}"
                    ));
                    (String::new(), String::new())
                }
                Some(o) => {
                    let outer = format!("{store}.{}", ui.lists[o.list].name);
                    let (osb, ost) = o.stride();
                    self.line(format!(
                        "        for (i0, it0) in self.{outer}.iter().take({}).enumerate() {{",
                        o.max
                    ));
                    self.line(format!(
                        "        for (slot, it) in it0.{}.iter().take({}).enumerate() {{",
                        l.name, sp.max
                    ));
                    self.line("            let i = slot;");
                    self.line(format!(
                        "            if !all && self.rui_prev.{outer}.get(i0).and_then(|p| p.{}.get(slot)) == Some(it) {{ continue; }}",
                        l.name
                    ));
                    (format!(" + i0 * {osb}"), format!(" + i0 * {ost}"))
                }
            };
            for i in sp.boxes.0..sp.boxes.1 {
                if skip_box(i) {
                    continue;
                }
                if let Some(e) = &ui.boxes[i].bind_bg {
                    let e = self.code(e, At::Method);
                    self.line(format!(
                        "            let x = {e}; let b = &mut self.rui_boxes[{i} + slot * {sb}{bo}]; b.bg_color_start = x; b.bg_color_end = x;"
                    ));
                }
            }
            for i in sp.texts.0..sp.texts.1 {
                if skip_text(i) {
                    continue;
                }
                let t = &ui.texts[i];
                if let Some(e) = &t.bind_color {
                    let e = self.code(e, At::Method);
                    self.line(format!(
                        "            self.rui_texts[{i} + slot * {st}{to}].color = {e};"
                    ));
                }
                if t.is_bound() {
                    let s = self.format_call(&t.template);
                    self.line("            {");
                    self.line(format!("                let s = {s};"));
                    self.line(format!(
                        "                let t = &mut self.rui_texts[{i} + slot * {st}{to}];"
                    ));
                    self.line("                if t.text != s.as_str() {");
                    self.line("                    t.text = ::std::borrow::Cow::Owned(s);");
                    self.line("                }");
                    self.line("            }");
                }
            }
            if sp.parent.is_some() {
                self.line("        }");
            }
            self.line("        }");
        }
        self.cur_list.set(prev_cur);
        self.line("    }");
    }

    /// Virtual lists in the tree.
    fn windows(&self) -> usize {
        self.spans.iter().filter(|sp| sp.window.is_some()).count()
    }

    /// `View::window` / `set_window`: which rows each virtual list shows.
    fn window_fns(&mut self, _ui: &Ui) {
        let spans: Vec<(usize, usize, usize)> = self
            .spans
            .iter()
            .enumerate()
            .filter_map(|(k, sp)| Some((k, sp.window?.0, sp.list)))
            .collect();
        if spans.is_empty() {
            return;
        }
        self.line("    fn window(&self, list: usize) -> usize {");
        self.line("        match list {");
        for (k, w, _) in &spans {
            self.line(format!("            {k} => self.rui_win[{w}],"));
        }
        self.line("            _ => 0,");
        self.line("        }");
        self.line("    }");
        self.line("    fn set_window(&mut self, list: usize, first: usize) -> bool {");
        self.line("        match list {");
        for (k, w, name) in &spans {
            self.line(format!("            {k} => {{"));
            self.line(format!(
                "                if self.rui_win[{w}] == first {{ return false; }}"
            ));
            self.line(format!("                self.rui_win[{w}] = first;"));
            self.line(format!("                self.rui_fill_{name}(true);"));
            self.line("                self.rui_dirty = true;");
            self.line("                true");
            self.line("            }");
        }
        self.line("            _ => false,");
        self.line("        }");
        self.line("    }");
    }

    /// `View::image`: what each `<img>` box shows; for one in a list row,
    /// from that row's item.
    fn image_fn(&mut self, ui: &Ui) {
        let imgs: Vec<(usize, Img)> = ui
            .boxes
            .iter()
            .enumerate()
            .filter_map(|(i, b)| Some((i, b.image.clone()?)))
            .collect();
        if imgs.is_empty() {
            return;
        }
        self.line(
            "    fn image(&self, index: usize) -> ::std::option::Option<::rui::ImageSrc<'_>> {",
        );
        self.line("        match index {");
        for (i, img) in imgs {
            let span = self.innermost(i, false).map(|k| self.spans[k]);
            let value = match &img.src {
                ImgSrc::File(path) => format!(
                    "::rui::ImageSrc::Bytes(include_bytes!({:?}))",
                    path.display().to_string()
                ),
                ImgSrc::Expr(e) => {
                    let prev = self.cur_list.replace(span.map(|sp| sp.list));
                    let code = self.code(e, At::Method);
                    self.cur_list.set(prev);
                    format!("::rui::ImageSrc::Path(::std::borrow::Cow::Owned(::std::string::ToString::to_string(&({code}))))")
                }
            };
            match span {
                None => self.line(format!(
                    "            {i} => ::std::option::Option::Some({value}),"
                )),
                Some(sp) => {
                    let (first, stride) = (sp.boxes.0, sp.stride().0);
                    let def = self.lists[sp.list].clone();
                    let store = self.stores[def.store].clone();
                    match sp.parent.map(|p| self.spans[p]) {
                        None => {
                            self.line(format!(
                                "            i if i >= {first} && (i - {first}) % {stride} == {} && (i - {first}) / {stride} < {} => {{",
                                i - first,
                                sp.max
                            ));
                            self.line(format!(
                                "                let it = self.{store}.{}.get((i - {first}) / {stride} + {})?;",
                                def.name,
                                sp.first()
                            ));
                        }
                        Some(o) => {
                            // Outer row, then this list's slot within it.
                            let (of, os) = (o.boxes.0, o.stride().0);
                            self.line(format!(
                                "            i if i >= {of} && (i - {of}) / {os} < {} && {{ let r = (i - {of}) % {os} + {of}; r >= {first} && (r - {first}) % {stride} == {} && (r - {first}) / {stride} < {} }} => {{",
                                o.max,
                                i - first,
                                sp.max
                            ));
                            self.line(format!(
                                "                let it0 = self.{store}.{}.get((i - {of}) / {os})?;",
                                self.lists[o.list].name
                            ));
                            self.line(format!(
                                "                let it = it0.{}.get(((i - {of}) % {os} + {of} - {first}) / {stride})?;",
                                def.name
                            ));
                            self.line("                let _ = it0;");
                        }
                    }
                    self.line("                let _ = it;");
                    self.line(format!(
                        "                ::std::option::Option::Some({value})"
                    ));
                    self.line("            }");
                }
            }
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        }");
        self.line("    }");
    }

    /// `@drag` dispatch: the dragged box's id to its handler, with the
    /// pointer at `ex`, `ey` (0 to 1 across the box).
    fn drag(&mut self, ui: &Ui) {
        let drags: Vec<(String, Action)> = ui
            .boxes
            .iter()
            .filter_map(|b| Some((b.click_id()?, b.drag.clone()?)))
            .collect();
        if drags.is_empty() {
            return;
        }
        self.line("    fn drag(&mut self, id: &str, ex: f32, ey: f32, item: ::std::option::Option<usize>) -> bool {");
        self.line("        let _ = (ex, ey);");
        self.line("        match id {");
        let mut seen = std::collections::HashSet::new();
        for (id, a) in drags {
            if !seen.insert(id.clone()) {
                continue;
            }
            self.line(format!(
                "            {id:?} => {{ {} true }}",
                self.with_item(&a)
            ));
        }
        self.line("            _ => { let _ = item; false }");
        self.line("        }");
        self.line("    }");
    }

    /// `on-click` dispatch: the clicked id to its action.
    fn action(&mut self, ui: &Ui) {
        self.line(
            "    fn action(&mut self, id: &str, item: ::std::option::Option<usize>) -> bool {",
        );
        if !ui.inputs.is_empty() {
            self.line("        // A click anywhere but an input takes the keyboard away from it.");
            self.line("        self.rui_focus = ::std::option::Option::None;");
        }
        self.line("        match id {");
        let mut seen = std::collections::HashSet::new();
        for (k, i) in ui.inputs.iter().enumerate() {
            self.line(format!(
                "            {:?} => {{ self.rui_focus = ::std::option::Option::Some({k}); true }}",
                i.id
            ));
        }
        for b in &ui.boxes {
            let (Some(a), Some(id)) = (&b.action, b.click_id()) else {
                continue;
            };
            if !seen.insert(id.clone()) {
                continue;
            }
            self.line(format!(
                "            {id:?} => {{ {} true }}",
                self.with_item(a)
            ));
        }
        self.line("            _ => { let _ = item; false }");
        self.line("        }");
        self.line("    }");
    }

    /// `run`, given the row `item` from the runtime: `i` (and in a nested
    /// list the outer row `i0`) when the action uses them.
    fn with_item(&self, a: &Action) -> String {
        if !a.uses_index() {
            return self.run(a);
        }
        match a.list.map(|l| &self.lists[l]) {
            Some(l) if l.parent.is_some() => format!(
                "#[allow(unused_variables)] if let Some((i0, i)) = item.map(|item| (item / {m}, item % {m})) {}",
                self.run(a),
                m = l.max
            ),
            _ => format!("if let Some(i) = item {}", self.run(a)),
        }
    }

    /// What an event runs, as a block in a `UiState` method; `i` is the
    /// clicked item's index when it uses one.
    fn run(&self, a: &Action) -> String {
        let prev = self.cur_list.replace(a.list);
        let out = self.run_steps(a);
        self.cur_list.set(prev);
        out
    }

    fn run_steps(&self, a: &Action) -> String {
        let mut out = String::from("{ ");
        for step in &a.steps {
            match step {
                Step::Call(c) => out.push_str(&c.call_on("self", "i")),
                Step::Set { var, op, value } => {
                    let v = &self.vars[*var];
                    let place = format!("self.{}.{}", self.store_at(v.store, At::Method), v.name);
                    let rhs = self.code(value, At::Method);
                    let o = op.trim_end_matches('=');
                    out.push_str(&match (v.ty, v.access) {
                        (VarType::F32, Access::Num) if op == "=" => {
                            format!("{{ {place} = ({rhs}) as _; }}")
                        }
                        (VarType::F32, Access::Num) => {
                            format!("{{ {place} = (({place} as f32) {o} ({rhs})) as _; }}")
                        }
                        (VarType::String, _) if v.editable => {
                            let push = if op == "+=" {
                                format!("{place}.push_str(&val);")
                            } else {
                                format!("{place} = val;")
                            };
                            format!("{{ let val = ::std::string::ToString::to_string(&{rhs}); {push} }}")
                        }
                        (VarType::String, _) => match value.fold() {
                            Some(Expr::Str(t)) => {
                                format!("{{ {place} = ::std::convert::Into::into({t:?}); }}")
                            }
                            _ => unreachable!("checked when parsed"),
                        },
                        _ => format!("{{ {place} {op} {rhs}; }}"),
                    });
                }
            }
            out.push(' ');
        }
        out.push('}');
        if a.steps.len() == 1 {
            out = out[2..out.len() - 2].to_string(); // the step's own block
        }
        if let [Step::Call(c)] = a.steps.as_slice() {
            return c.call_on("self", "i"); // checks the index itself
        }
        let Some(l) = a.list.filter(|_| a.uses_index()) else {
            return out;
        };
        let def = &self.lists[l];
        let store = &self.stores[def.store];
        let list = &def.name;
        match def.parent {
            None => {
                let it = if a.uses_item() {
                    format!("let it = self.{store}.{list}[i].clone(); ")
                } else {
                    String::new()
                };
                format!("{{ if i < self.{store}.{list}.len() {{ {it}{out} }} }}")
            }
            Some(p) => {
                let outer = &self.lists[p].name;
                let it = if a.uses_item() {
                    format!("let it0 = self.{store}.{outer}[i0].clone(); let it = it0.{list}[i].clone(); let _ = (&it0, &it); ")
                } else {
                    String::new()
                };
                format!("{{ if i0 < self.{store}.{outer}.len() && i < self.{store}.{outer}[i0].{list}.len() {{ {it}{out} }} }}")
            }
        }
    }

    /// A `format!` call that renders a label's template.
    fn format_call(&self, template: &[Segment]) -> String {
        if let [Segment::Expr {
            expr, precision, ..
        }] = template
        {
            let e = self.code(expr, At::Method);
            return match precision {
                None => format!("{e}.to_string()"),
                Some(p) => format!("::std::format!(\"{{:.{p}}}\", {e})"),
            };
        }
        let mut fmt = String::new();
        let mut args = Vec::new();
        for seg in template {
            match seg {
                Segment::Lit(s) => fmt.push_str(&s.replace('{', "{{").replace('}', "}}")),
                Segment::Expr {
                    expr, precision, ..
                } => {
                    match precision {
                        Some(p) => {
                            let _ = write!(fmt, "{{:.{p}}}");
                        }
                        None => fmt.push_str("{}"),
                    }
                    args.push(self.code(expr, At::Method));
                }
            }
        }
        format!("::std::format!({fmt:?}, {})", args.join(", "))
    }
}

fn arr(a: [f32; 4]) -> String {
    format!("[{:?}, {:?}, {:?}, {:?}]", a[0], a[1], a[2], a[3])
}
