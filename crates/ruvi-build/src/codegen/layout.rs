//! Layout functions: one `n{k}` (lay out) and `w{k}` (width) per element,
//! run with the real window size.

use super::*;

impl Gen {
    pub(super) fn layout(&mut self, ui: &Ui) {
        let kids = self.children(&ui.root);
        let overlay_fns: Vec<usize> = ui
            .overlays
            .iter()
            .map(|o| {
                let mut n = o.node.clone();
                if matches!(n.width, Width::Px(_)) || o.fit && n.width == Width::Fit {
                    // Given below, no wider than the window.
                    n.width = Width::Auto;
                }
                // In a list's rows: laid out for the row it shows.
                let around = self.cur_list.replace(o.list);
                let k = self.node(&n);
                self.cur_list.set(around);
                k
            })
            .collect();
        self.line(format!(
            "const ROOT_KIDS: &[::ruvi::layout::Child<UiState>] = &[{kids}];"
        ));
        self.line("");
        self.line("#[allow(clippy::all, unused_parens)]");
        self.line("fn layout_all(s: &mut UiState, width: f32, height: f32, measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2]) -> f32 {");
        self.line("    let mut boxes = ::std::mem::take(&mut s.ruvi_boxes);");
        self.line("    let mut texts = ::std::mem::take(&mut s.ruvi_texts);");
        if self.uneven() {
            self.line("    let rows = ::std::mem::take(&mut s.ruvi_rows);");
        }
        self.line("    let v: &UiState = s;");
        self.line("    let mut cx = ::ruvi::layout::Cx::new(&mut boxes, &mut texts, measure);");
        if self.uneven() {
            self.line("    cx.rows = rows;");
        }
        self.line("    cx.window = width;");
        self.line("    cx.height = height;");
        self.line("    cx.view = [width, height];");
        self.line("    let root = ::ruvi::layout::Stack { rigid: false, row: false, wrap: false, gap: 0.0, line_gap: 0.0, cols: 0, tracks: &[], least: 0.0, reverse: false, ordered: false, justify: ::ruvi::layout::Justify::Start, align: ::ruvi::layout::Align::Start, padding: [0.0; 4] };");
        self.line(
            "    let size = ::ruvi::layout::stack(v, &mut cx, &root, ROOT_KIDS, width, Some(height));",
        );
        // Messages at the same place go beside each other, not over.
        let toast = |o: &Overlay| {
            let edge = !o.place.anchored() && !matches!(o.place, Place::Pointer | Place::Caret);
            edge && o.passive && o.close.is_some()
        };
        let mut piles: Vec<Place> = Vec::new();
        for o in ui.overlays.iter().filter(|o| toast(o)) {
            let same = ui
                .overlays
                .iter()
                .filter(|x| toast(x) && x.place == o.place);
            if same.count() > 1 && !piles.contains(&o.place) {
                self.line(format!("    let mut pile{} = 0.0_f32;", piles.len()));
                piles.push(o.place);
            }
        }
        // Overlays, against the window, after the page and the overlay they are in.
        for (at, (o, k)) in ui.overlays.iter().zip(overlay_fns).enumerate() {
            let show = self.overlay_open(ui, o, At::Layout);
            let room = match o.place {
                Place::Left | Place::Right => "width",
                Place::Pointer | Place::Caret => "(width - 16.0)",
                p if p.anchored() => "(width - 16.0)",
                _ => "(width - 32.0)",
            };
            let anchored = o.place.anchored();
            let side = matches!(o.place, Place::Left | Place::Right);
            // Its own width, but never wider than the window.
            let default_w = match (o.place, &o.node.width) {
                (_, Width::Px(w)) => *w,
                (Place::Left | Place::Right, _) => 300.0,
                (Place::Pointer | Place::Caret, _) => 220.0,
                (p, _) if p.anchored() => 220.0,
                (Place::TopLeft | Place::TopRight | Place::BottomLeft | Place::BottomRight, _) => {
                    360.0
                }
                _ => 560.0,
            };
            self.line(format!("    if {show} {{"));
            let cur = self.cur_list.replace(o.list);
            if let Some(l) = o.list {
                let (names, each) = self.rows_from(l, "row");
                self.line(format!(
                    "        #[allow(unused_variables)] let {names} = {{ let row = v.ruvi_open[{at}].unwrap_or(0); {each} }};"
                ));
                for c in self.chain(l) {
                    let (to, i) = (self.index(c, At::Layout), self.index(c, At::Method));
                    self.line(format!("        {to} = {i};"));
                }
            }
            if !o.hover {
                self.line(format!(
                    "        cx.boxes[{}].rect = [0.0, 0.0, width, {}];",
                    o.backdrop, "height"
                ));
            }
            self.line(format!(
                "        let anchor = {};",
                match o.anchor {
                    Some(a) => format!("cx.boxes[{a}{}].rect", self.anchor_row(o, a)),
                    None if o.place == Place::Pointer => {
                        "[v.ruvi_pointer[0], v.ruvi_pointer[1], 0.0, 0.0]".into()
                    }
                    None if o.place == Place::Caret => "v.ruvi_caret".into(),
                    None => "[0.0_f32; 4]".into(),
                }
            ));
            // Some of the page stays in sight beside a drawer, to close it.
            let most = if side { "(width - 48.0)" } else { room };
            match (&o.node.width, o.fit) {
                (Width::Fit | Width::Auto, true) => {
                    self.line("        cx.natural = true;");
                    self.line(format!(
                        "        let ow = w{k}(v, &mut cx, {room}).unwrap_or(0.0).max(anchor[2]).min({room});"
                    ));
                    self.line("        cx.natural = false;");
                }
                (_, fit) => self.line(format!(
                    "        let ow = w{k}(v, &mut cx, {room}).unwrap_or({default_w:?}_f32{}.min({most}));",
                    if fit { ".max(anchor[2])" } else { "" }
                )),
            }
            self.line(format!(
                "        let osz = n{k}(v, &mut cx, ow, {});",
                if side { "Some(height)" } else { "None" }
            ));
            let align = match &o.align_by {
                None => format!("::ruvi::layout::Align::{:?}", o.align),
                Some(e) => {
                    let all = ["Start", "Center", "End"];
                    let all = all
                        .map(|a| format!("::ruvi::layout::Align::{a}"))
                        .join(", ");
                    format!("[{all}][({}) as usize]", self.code(e, At::Layout))
                }
            };
            self.line(format!(
                "        let (ox, oy) = ::ruvi::layout::place(::ruvi::layout::Place::{:?}, ({align}, {:?}), osz, [width, height], anchor, {});",
                o.place,
                o.gap,
                if anchored {
                    format!("v.ruvi_scrolled[{at}]")
                } else {
                    "[0.0; 2]".into()
                }
            ));
            if let Some(p) = piles.iter().position(|p| toast(o) && *p == o.place) {
                // As long as there is room.
                let sign = match o.place {
                    Place::Bottom | Place::BottomLeft | Place::BottomRight => "-",
                    _ => "+",
                };
                self.line(format!("        let oy = if pile{p} + osz[1] + 32.0 > height {{ oy }} else {{ oy {sign} pile{p} }};"));
                let mut later = ui.overlays[at + 1..].iter();
                if later.any(|x| toast(x) && x.place == o.place) {
                    self.line(format!("        pile{p} += osz[1] + 8.0;"));
                }
            }
            self.line(format!(
                "        cx.shift({:?}, {:?}, ox, oy);",
                o.node.boxes, o.node.texts
            ));
            if o.list.is_some() {
                self.line("        cx.slot = 0;");
            }
            self.cur_list.set(cur);
            self.line("    } else {");
            self.line(format!("        cx.hide({:?}, {:?});", o.boxes, o.texts));
            self.line("    }");
        }
        for (i, t) in ui.texts.iter().enumerate() {
            let Some(b) = t.clip_box else { continue };
            if t.copy {
                continue;
            }
            self.clip_label(i, b, "clip_text");
            // And to the `overflow-hidden` boxes around that one, unless it
            // moves in them: the engine does it after that.
            for &(c, end) in &ui.clips {
                let mut layers = ui.overlays.iter();
                let above = layers.any(|o| c < o.backdrop && (o.boxes.0..o.boxes.1).contains(&b));
                let moves = ui.moves_between(c, i);
                if c < b && b < end && !above && !moves {
                    self.clip_label(i, c, "clip_text_more");
                }
            }
        }
        if !ui.scrolls.is_empty() {
            self.line("    let extents = ::std::mem::take(&mut cx.extents);");
        }
        if self.uneven() {
            self.line("    let rows = ::std::mem::take(&mut cx.rows);");
        }
        self.line("    drop(cx);");
        if self.uneven() {
            self.line("    s.ruvi_rows = rows;");
        }
        if !ui.scrolls.is_empty() {
            self.line("    s.ruvi_extents = extents;");
        }
        self.line("    s.ruvi_boxes = boxes;");
        self.line("    s.ruvi_texts = texts;");
        self.line("    size[1]");
        self.line("}");
        self.line("");
    }

    /// From box `a` of the first row to that of the row that `o`, placed
    /// against it, shows.
    fn anchor_row(&self, o: &Overlay, a: usize) -> String {
        let mut out = String::new();
        let Some(k) = self.innermost(a, false).filter(|_| o.list.is_some()) else {
            return out;
        };
        for sp in self.span_chain(k) {
            let i = self.index(sp.list, At::Layout);
            let slot = match sp.window {
                None => i,
                Some((w, _)) => format!("{i}.saturating_sub(v.ruvi_win[{w}]).min({})", sp.max - 1),
            };
            out += &format!(" + {slot} * {}", sp.stride().0);
        }
        out
    }

    /// Clips label `i`, in every row if it is in a list, to box `b`.
    fn clip_label(&mut self, i: usize, b: usize, clip: &str) {
        let Some(sp) = self.innermost(i, true) else {
            self.line(format!("    cx.{clip}({i}, {b});"));
            return;
        };
        let (mut text, mut bx) = (i.to_string(), b.to_string());
        let mut code = format!("cx.{clip}(");
        let mut loops = String::from("    ");
        let mut ends = String::new();
        for (d, o) in self.span_chain(sp).into_iter().enumerate() {
            let (sb, st) = o.stride();
            text += &format!(" + r{d} * {st}");
            if (o.boxes.0..o.boxes.1).contains(&b) {
                bx += &format!(" + r{d} * {sb}");
            }
            loops += &format!("for r{d} in 0..{} {{ ", o.max);
            ends += " }";
        }
        code += &format!("{text}, {bx});");
        self.line(format!("{loops}{code}{ends}"));
    }

    /// Emits the functions for `nodes` and returns their `Child` descriptors.
    pub(super) fn children(&mut self, nodes: &[Node]) -> String {
        let mut items = Vec::new();
        for n in nodes {
            let k = self.node(n);
            items.push(format!(
                "::ruvi::layout::Child {{ layout: n{k}, width: w{k}, free: {}, cells: {}, {}, boxes: {:?}, texts: {:?} }}",
                n.free.is_some(),
                matches!(&n.kind, NodeKind::List(l) if l.grid),
                self.cells(n),
                n.boxes,
                n.texts,
            ));
        }
        items.join(", ")
    }

    /// `cell` and `more` of a child: its place among the others, and that from
    /// other window widths on where it differs.
    fn cells(&self, n: &Node) -> String {
        let one = |v: &Node| {
            // What is in it is only told by the element itself.
            let shrink = match (&n.kind, v.cell.shrink) {
                (_, Some(false)) => "No",
                (NodeKind::Container(_), Some(true)) => "Given",
                (NodeKind::Container(c), None) if self.content_shrinks(v, c) => "Content",
                (NodeKind::Container(_), None) => "No",
                _ => self.shrink(n),
            };
            let c = v.cell;
            let auto = c.auto.iter().enumerate();
            let auto: u8 = auto.map(|(i, on)| u8::from(*on) << i).sum();
            format!(
                "::ruvi::layout::Cell {{ align: {}, fill: {}, span: {}, start: {}, offset: {}, rows: {}, order: {}, auto: {auto}, shrink: ::ruvi::layout::Shrink::{shrink}, min_width: {:?} }}",
                match v.align_self {
                    Some(a) => format!("Some(::ruvi::layout::Align::{a:?})"),
                    None => "None".into(),
                },
                v.height == Height::Fill,
                c.span,
                c.start,
                c.offset,
                c.rows,
                c.order,
                v.min_width + v.margin.left + v.margin.right,
            )
        };
        let base = one(n);
        let mut more: Vec<(f32, String)> = Vec::new();
        for (from, a) in &n.alts {
            more.push((*from, one(a)));
        }
        if more.iter().all(|(_, c)| *c == base) {
            return format!("cell: {base}, more: &[]");
        }
        let more: Vec<String> = more.iter().map(|(w, c)| format!("({w:?}, {c})")).collect();
        format!("cell: {base}, more: &[{}]", more.join(", "))
    }

    pub(super) fn node(&mut self, n: &Node) -> usize {
        let k = self.next;
        self.next += 1;
        match &n.kind {
            NodeKind::Text(t) => {
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                self.hidden_check(n, false);
                let wrap = self.text_wrap[*t];
                self.line(format!("    let size = cx.text_size({t}, aw, {wrap});"));
                self.line(format!("    let t = &mut cx.texts[{t} + cx.ot];"));
                self.line("    t.y = 0.0;");
                if n.wide {
                    self.line("    let w = size[0].max(aw);");
                    self.line("    t.x = t.look.indent(w, size[0]);");
                    self.line("    [w, size[1]]");
                } else {
                    self.line("    t.x = 0.0;");
                    self.line("    size");
                }
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.hidden_check(n, true);
                if self.text_wrap[*t] {
                    // Too long for the line: take what is left, and wrap.
                    self.line(format!("    let w = cx.measure_text({t}, true);"));
                    self.line("    if w > aw + 0.5 && !cx.natural { None } else { Some(w) }");
                } else {
                    self.line(format!("    Some(cx.measure_text({t}, false))"));
                }
                self.line("}");
            }
            NodeKind::List(l) => {
                let outer_list = self.cur_list.replace(Some(l.list));
                let item = self.node(&l.item);
                self.cur_list.set(outer_list);
                let def = self.lists[l.list].clone();
                // The row around it is still `cx.slot` here.
                let around = self.cur_list.replace(def.within);
                let name = self.list_in(l.list, "v", At::Layout);
                self.cur_list.set(around);
                let enter = def.within.map(|w| {
                    let d = self.chain(w).len() - 1;
                    format!("    cx.at[{d}] = cx.slot;")
                });
                let max = self
                    .spans
                    .iter()
                    .find(|sp| sp.boxes == l.slot_boxes && sp.texts == l.slot_texts)
                    .map_or(def.max, |sp| sp.max);
                self.line(format!(
                    "const LIST{k}: ::ruvi::layout::List<UiState> = ::ruvi::layout::List {{ item: n{item}, width: w{item}, row: {}, wrap: {}, grid: {}, reverse: {}, {}, gap: {:?}, line_gap: {:?}, align: ::ruvi::layout::Align::{:?}, max: {max}, boxes: {:?}, texts: {:?} }};",
                    l.row, l.wrap, l.grid, l.reverse, self.cells(&l.item), l.gap, l.line_gap,
                    l.align, l.slot_boxes, l.slot_texts
                ));
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                match l.window {
                    Some((w, pitch)) if pitch <= 0.0 => self.line(format!(
                        "    ::ruvi::layout::window_of(v, cx, &LIST{k}, {name}.len(), v.ruvi_win[{w}], {w}, aw)"
                    )),
                    Some((w, pitch)) => self.line(format!(
                        "    ::ruvi::layout::window(v, cx, &LIST{k}, {name}.len(), v.ruvi_win[{w}], {pitch:?}, aw)"
                    )),
                    None => {
                        if let Some(enter) = &enter {
                            self.line(enter);
                        }
                        if n.free.is_some() {
                            self.line(format!("    ::ruvi::layout::free_list(v, cx, &LIST{k}, {name}.len(), aw, ah);"));
                            self.line("    [0.0, 0.0]");
                        } else {
                        self.line(format!(
                            "    ::ruvi::layout::list(v, cx, &LIST{k}, {name}.len(), aw)"
                        ))
                        }
                    }
                }
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.free_width(n);
                self.line("    if !cx.natural { return None; }");
                if l.window.is_some() {
                    self.line("    Some(f32::MIN_POSITIVE)");
                } else {
                    if let Some(enter) = &enter {
                        self.line(enter);
                    }
                    self.line(format!(
                        "    Some(::ruvi::layout::list_width(v, cx, &LIST{k}, {name}.len(), aw))"
                    ));
                }
                self.line("}");
            }
            NodeKind::Container(c) => {
                let kids = self.children(&c.children);
                self.line(format!(
                    "const KIDS{k}: &[::ruvi::layout::Child<UiState>] = &[{kids}];"
                ));
                let variants = Self::variants(n);
                let ordered = c.children.iter().any(|k| {
                    let all = Self::variants(k);
                    all.iter().any(|(_, v)| v.cell.order != 0)
                });
                for (j, (_, v)) in variants.iter().enumerate() {
                    let NodeKind::Container(vc) = &v.kind else {
                        unreachable!()
                    };
                    let name = Self::stack_name(k, j);
                    self.line(format!(
                        "const {name}: ::ruvi::layout::Stack = ::ruvi::layout::Stack {{ rigid: {}, row: {}, wrap: {}, gap: {:?}, line_gap: {:?}, cols: {}, tracks: &[{}], least: {:?}, reverse: {}, ordered: {}, justify: ::ruvi::layout::Justify::{:?}, align: ::ruvi::layout::Align::{:?}, padding: [{:?}, {:?}, {:?}, {:?}] }};",
                        matches!(v.height, Height::Px(_) | Height::Expr(_) | Height::Screen | Height::Aspect(_)), vc.row, vc.wrap, vc.gap, vc.line_gap, vc.cols,
                        vc.tracks.iter().map(|t| format!("::ruvi::layout::Track::{t:?}")).collect::<Vec<_>>().join(", "),
                        vc.least, vc.reverse, ordered, vc.justify, vc.align,
                        vc.padding.top, vc.padding.right, vc.padding.bottom, vc.padding.left
                    ));
                }
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn n{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32, ah: Option<f32>) -> [f32; 2] {{"
                ));
                self.hide_unless(n, false);
                self.hidden_check(n, false);
                self.by_window(&variants, |g, j, v| {
                    g.container_body(v, c, k, &Self::stack_name(k, j))
                });
                self.line("}");
                self.line("#[allow(unused_variables, clippy::all, unused_parens)]");
                self.line(format!(
                    "fn w{k}(v: &UiState, cx: &mut ::ruvi::layout::Cx, aw: f32) -> Option<f32> {{"
                ));
                self.hide_unless(n, true);
                self.hidden_check(n, true);
                self.free_width(n);
                self.by_window(&variants, |g, j, v| {
                    let NodeKind::Container(vc) = &v.kind else {
                        unreachable!()
                    };
                    let (stack, [_, right, _, left]) = g.spaces(vc, &Self::stack_name(k, j));
                    let pad = add(&left, &right);
                    // Its width depends on its container's, which is asking
                    // how wide its content is: then so does this one.
                    let by_parent = matches!(
                        v.width,
                        Width::Auto | Width::Percent(_) | Width::ExprPercent(_)
                    );
                    if by_parent {
                        let max = v.max_width.map_or(String::new(), |x| format!(".min({x:?})"));
                        g.line(format!(
                            "    if cx.natural {{ return Some((::ruvi::layout::fit(v, cx, &{stack}, KIDS{k}, aw) + {pad}).max({:?}){max}.max(f32::MIN_POSITIVE) + {:?}); }}",
                            v.min_width,
                            v.margin.left + v.margin.right
                        ));
                    }
                    if let Width::OrFill(e) = &v.width {
                        let e = g.code(e, At::Layout);
                        g.line(format!(
                            "    if {e} > 0.0 {{ Some({e} + {0:?}) }} else if cx.natural {{ Some(::ruvi::layout::fit(v, cx, &{stack}, KIDS{k}, aw) + {pad} + {0:?}) }} else {{ None }}",
                            v.margin.left + v.margin.right
                        ));
                    } else if v.width == Width::Auto {
                        g.line("    None");
                    } else {
                        let width = g.width_expr(v, c, k, &stack, &pad);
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

    /// Whether `n` can be narrower than its content, in one line: a
    /// `::ruvi::layout::Shrink`.
    pub(super) fn shrink(&self, n: &Node) -> &'static str {
        match &n.kind {
            NodeKind::Text(t) if self.text_wrap[*t] => "Text",
            NodeKind::Container(c) if self.content_shrinks(n, c) => "Content",
            _ => "No",
        }
    }

    /// Whether `n`, the element or a variant of it, is as wide as what is in
    /// `c`, and that can wrap.
    fn content_shrinks(&self, n: &Node, c: &Container) -> bool {
        n.width == Width::Fit && (c.row && c.wrap || c.children.iter().any(|k| self.gives_way(k)))
    }

    /// Whether something in `n` wraps when `n` gets narrower.
    fn gives_way(&self, n: &Node) -> bool {
        match &n.kind {
            NodeKind::Container(c) if n.width == Width::Auto => {
                c.row && c.wrap || c.children.iter().any(|k| self.gives_way(k))
            }
            NodeKind::List(l) => self.gives_way(&l.item),
            _ => self.shrink(n) != "No",
        }
    }

    /// The element and its `md:` variants, with the window width each starts at.
    pub(super) fn variants(n: &Node) -> Vec<(f32, &Node)> {
        std::iter::once((0.0, n))
            .chain(n.alts.iter().map(|(w, a)| (*w, a)))
            .collect()
    }

    pub(super) fn stack_name(k: usize, j: usize) -> String {
        if j == 0 {
            format!("STACK{k}")
        } else {
            format!("STACK{k}_{j}")
        }
    }

    /// The stacking rules of `c` and its padding (top, right, bottom, left),
    /// as code. What follows state is worked out first, into variables.
    fn spaces(&mut self, c: &Container, stack: &str) -> (String, [String; 4]) {
        let p = c.padding;
        let mut padding = [p.top, p.right, p.bottom, p.left].map(|v| format!("{v:?}"));
        if c.bind_gap.is_none() && c.bind_padding.is_none() && c.bind_places.is_none() {
            return (stack.to_string(), padding);
        }
        if let Some(all) = &c.bind_padding {
            for ((e, out), name) in all.iter().zip(&mut padding).zip(["pt", "pr", "pb", "pl"]) {
                let code = self.code(e, At::Layout);
                self.line(format!("    let {name}: f32 = ({code}).max(0.0);"));
                *out = name.into();
            }
        }
        let gap = c.bind_gap.as_ref().map(|all| {
            let [gap, lines] = all.each_ref().map(|e| self.code(e, At::Layout));
            format!("gap: ({gap}).max(0.0), line_gap: ({lines}).max(0.0), ")
        });
        let places = c.bind_places.as_ref().map(|all| {
            let [justify, align] = all.each_ref().map(|e| self.code(e, At::Layout));
            let of = |n: String, of: &str, all: &str| {
                let all = all.split(' ').map(|a| format!("::ruvi::layout::{of}::{a}"));
                let all = all.collect::<Vec<_>>().join(", ");
                format!("{}: [{all}][({n}) as usize], ", of.to_lowercase())
            };
            of(justify, "Justify", "Start Center End Between Around Evenly")
                + &of(align, "Align", "Start Center End Baseline")
        });
        let all = padding.join(", ");
        self.line(format!(
            "    let stack = ::ruvi::layout::Stack {{ {}{}padding: [{all}], ..{stack} }};",
            gap.unwrap_or_default(),
            places.unwrap_or_default()
        ));
        ("stack".into(), padding)
    }

    /// `body` for each variant, picked by window width (widest first).
    pub(super) fn by_window(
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
                self.line(format!("    if {} {{", from(*w)));
            } else if j > 0 {
                self.line(format!("    }} else if {} {{", from(*w)));
            } else {
                self.line("    } else {");
            }
            body(self, j, v);
        }
        self.line("    }");
    }

    /// The `hidden` utility, and `md:hidden` / `md:block` variants.
    pub(super) fn hidden_check(&mut self, n: &Node, width_fn: bool) {
        let variants = Self::variants(n);
        if variants.iter().all(|(_, v)| !v.hidden) {
            return;
        }
        let mut cond = String::new();
        for (j, (w, v)) in variants.iter().enumerate().rev() {
            if j == 0 {
                cond.push_str(&v.hidden.to_string());
            } else {
                cond.push_str(&format!("if {} {{ {} }} else {{ ", from(*w), v.hidden));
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
    pub(super) fn container_body(&mut self, n: &Node, c: &Container, k: usize, stack_name: &str) {
        let NodeKind::Container(vc) = &n.kind else {
            unreachable!()
        };
        if n.fixed {
            // In what the `<scroll>` around it shows, not in its parent.
            self.line("    let (aw, ah) = (cx.view[0], Some(cx.view[1]));");
        }
        let m = n.margin;
        let (stack, [top, right, bottom, left]) = self.spaces(vc, stack_name);
        let stack_name = &stack;
        let (pw, mut ph) = (add(&left, &right), add(&top, &bottom));
        let width = self.width_expr(n, c, k, stack_name, &pw);
        let kid_boxes = match c.box_index {
            Some(b) => (b + 1, n.boxes.1),
            None => n.boxes,
        };
        self.line(format!("    let w: f32 = {width};"));
        let area = c
            .box_index
            .and_then(|b| Some((b, *self.scroll_of.get(&b)?)));
        // What is `fixed` in an area goes by the size of the area.
        let holds = area.is_some() && self.holds_fixed(c);
        let mut stack =
            format!("::ruvi::layout::stack(v, cx, &{stack_name}, KIDS{k}, (w - {pw}).max(0.0)");
        if let Some((b, true)) = area {
            // As wide as its content, and at least as the area.
            self.line(format!("    let cw = ::ruvi::layout::fit(v, cx, &{stack_name}, KIDS{k}, (w - {pw}).max(0.0)).max(w - {pw}).max(0.0);"));
            self.line(format!("    cx.extent({b}, cw + {pw});"));
            stack = format!("::ruvi::layout::stack(v, cx, &{stack_name}, KIDS{k}, cw");
            // Its bar goes below what it holds. A strip with a height of its
            // own has that bar over its edge.
            let own = n.max_height.is_none();
            if own && matches!(n.height, Height::Auto | Height::Fill) {
                self.line(format!(
                    "    let bar = if cw > w - {pw} + 0.5 {{ ::ruvi::layout::BAR }} else {{ 0.0 }};"
                ));
                ph = format!("({ph} + bar)");
            }
        }
        if let Some((b, false)) = area {
            // A scroll area: its own height, and content as tall as it is.
            let h = match &n.height {
                Height::Auto => {
                    // As tall as its content, up to its max-height.
                    self.line(format!("    let inner = {stack}, None);"));
                    let max = match n.max_height {
                        Some(MaxHeight::Px(h)) => format!("{h:?}_f32.min(cx.height - 32.0)"),
                        _ => "(cx.height - 32.0)".into(),
                    };
                    format!("(inner[1] + {ph}).min({max})")
                }
                Height::Px(h) => format!("{h:?}_f32"),
                Height::Expr(e) => format!("{}.max(0.0)", self.code(e, At::Layout)),
                Height::Screen => "cx.height".into(),
                Height::Aspect(a) => format!("(w / {a:?})"),
                _ => format!(
                    "ah.map_or(0.0, |ah| (ah - {:?}).max(0.0))",
                    m.top + m.bottom
                ),
            };
            self.line(format!("    let h = ({h}).max({:?});", n.min_height));
            if holds {
                self.line("    let around = ::std::mem::replace(&mut cx.view, [w, h]);");
            }
            if holds && n.height == Height::Auto {
                self.line(format!("    let inner = {stack}, None);"));
            }
            if n.height != Height::Auto {
                self.line(format!("    let inner = {stack}, None);"));
                if c.uses_height() {
                    // Shorter than the area: lined up in its height.
                    self.line(format!(
                        "    let inner = if inner[1] + {ph} < h {{ {stack}, Some(h - {ph})) }} else {{ inner }};"
                    ));
                }
            }
            if holds {
                self.line("    cx.view = around;");
            }
            self.line(format!("    cx.extent({b}, inner[1] + {ph});"));
        } else {
            let fixed = match &n.height {
                Height::Auto => None,
                Height::Px(h) => Some(format!("{h:?}_f32")),
                Height::Expr(e) => Some(format!("{}.max(0.0)", self.code(e, At::Layout))),
                Height::Screen => Some("cx.height".into()),
                Height::Aspect(a) => Some(format!("(w / {a:?})")),
                Height::Fill => {
                    // Known only when the parent has a height to share out.
                    self.line(format!(
                        "    let fixed_h = ah.map(|ah| (ah - {:?}).max({:?}));",
                        m.top + m.bottom,
                        n.min_height
                    ));
                    self.line(format!(
                        "    let inner = {stack}, fixed_h.map(|h| (h - {ph}).max(0.0)));"
                    ));
                    if ph.parse().map_or(true, |ph: f32| n.min_height > ph) && c.uses_least() {
                        // Taller than its content: lined up in that height.
                        self.line(format!(
                            "    let inner = if fixed_h.is_none() && inner[1] + {ph} < {0:?} {{ {stack}, Some(({0:?}_f32 - {ph}).max(0.0))) }} else {{ inner }};",
                            n.min_height
                        ));
                    }
                    self.line(format!(
                    "    let h = fixed_h.map_or(inner[1] + {ph}, |h| h.max(inner[1] + {ph})).max({:?});",
                    n.min_height
                ));
                    None
                }
            };
            match (&n.height, fixed) {
                (Height::Fill, _) => {}
                (_, Some(fixed)) => {
                    self.line(format!("    let h = ({fixed}).max({:?});", n.min_height));
                    self.line(format!("    {stack}, Some((h - {ph}).max(0.0)));"));
                }
                (_, None) => {
                    self.line(format!("    let inner = {stack}, None);"));
                    if ph.parse().map_or(true, |ph: f32| n.min_height > ph) && c.uses_least() {
                        // Taller than its content: lined up in that height.
                        self.line(format!(
                            "    let inner = if inner[1] + {ph} < {:?} {{ {stack}, Some(({:?}_f32 - {ph}).max(0.0))) }} else {{ inner }};",
                            n.min_height,
                            n.min_height
                        ));
                    }
                    self.line(format!(
                        "    let h = (inner[1] + {ph}).max({:?});",
                        n.min_height
                    ));
                }
            }
        }
        // Where the box goes: at the margin, or where `left` and `top` say.
        let (x, y) = match &n.free {
            None => (format!("{:?}", m.left), format!("{:?}", m.top)),
            Some((l, t)) => {
                let at = |s: &Spot, all: &str, size: &str, near: f32, far: f32| {
                    let e = self.code(s.expr(), At::Layout);
                    match s {
                        Spot::Start(_) => format!("{e} + {near:?}"),
                        Spot::End(_) => format!("{all} - {size} - {far:?} - ({e})"),
                    }
                };
                let l = at(l, "aw", "w", m.left, m.right);
                let t = at(t, "ah.unwrap_or(0.0)", "h", m.top, m.bottom);
                self.line(format!("    let (left, top): (f32, f32) = ({l}, {t});"));
                ("left".to_string(), "top".to_string())
            }
        };
        self.line(format!(
            "    cx.shift({kid_boxes:?}, {:?}, {x} + {left}, {y} + {top});",
            n.texts
        ));
        if let Some(b) = c.box_index {
            self.line(format!(
                "    cx.boxes[{b} + cx.ob].rect = [{x}, {y}, w, h];"
            ));
            // An area's own clip rect has no use in a layout. The engine takes
            // from it where the box is to be drawn.
            if n.fixed {
                self.line(format!(
                    "    cx.boxes[{b} + cx.ob].clip = [{x}, {y}, 0.0, 0.0];"
                ));
            } else if let Some(m) = &n.moves {
                let [x, y, scale] = m.each_ref().map(|e| self.code(e, At::Layout));
                self.line(format!(
                    "    cx.boxes[{b} + cx.ob].clip = [{x}, {y}, 0.0, ({scale} - 1.0) * 100.0];"
                ));
            }
        }
        if n.free.is_some() {
            self.line("    [0.0, 0.0]");
            return;
        }
        self.line(format!(
            "    [w + {:?}, h + {:?}]",
            m.left + m.right,
            m.top + m.bottom
        ));
    }

    /// Whether something in `c` is `fixed`, and not in an area of its own.
    fn holds_fixed(&self, c: &Container) -> bool {
        c.children.iter().any(|n| {
            let mut n = n;
            while let NodeKind::List(l) = &n.kind {
                n = &l.item;
            }
            let NodeKind::Container(c) = &n.kind else {
                return false;
            };
            let area = c.box_index.is_some_and(|b| self.scroll_of.contains_key(&b));
            n.fixed || !area && self.holds_fixed(c)
        })
    }

    /// In a width function: one placed by itself takes no room.
    fn free_width(&mut self, n: &Node) {
        if n.free.is_some() {
            self.line("    if true { return Some(0.0); }");
        }
    }

    /// Starts a layout (or width) function with `show="{cond}"`: when false the
    /// element is hidden and takes no space.
    pub(super) fn hide_unless(&mut self, n: &Node, width_fn: bool) {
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

    /// The element's own width (border box) for an available width `aw`, clamped.
    pub(super) fn width_expr(
        &self,
        n: &Node,
        c: &Container,
        k: usize,
        stack: &str,
        padding: &str,
    ) -> String {
        let m = n.margin.left + n.margin.right;
        let base = match &n.width {
            Width::Auto => format!("(aw - {m:?})"),
            Width::Fit => {
                let fit =
                    format!("(::ruvi::layout::fit(v, cx, &{stack}, KIDS{k}, aw) + {padding})");
                match self.content_shrinks(n, c) {
                    true => format!("{fit}.min(aw - {m:?})"),
                    false => fit,
                }
            }
            Width::Px(w) => format!("{w:?}_f32"),
            Width::Percent(p) => format!("(aw * {:?})", p / 100.0),
            Width::OrFill(e) => {
                let e = self.code(e, At::Layout);
                format!("(if {e} > 0.0 {{ {e} }} else {{ aw - {m:?} }})")
            }
            Width::Expr(e) => self.code(e, At::Layout),
            Width::ExprPercent(e) => format!("(aw * {} / 100.0)", self.code(e, At::Layout)),
        };
        let base = match n.width {
            Width::Auto => base,
            // It gives way in a full row, which has less for it then.
            _ if n.cell.shrink == Some(true) => format!("{base}.min((aw - {m:?}).max(0.0))"),
            _ => base,
        };
        let max = n
            .max_width
            .map_or(String::new(), |x| format!(".min({x:?})"));
        // For a flexible element min-width is the point where its row wraps, so the
        // parent already respects it; clamping again here would overflow narrow windows.
        let min = if matches!(n.width, Width::Auto | Width::OrFill(_)) {
            0.0
        } else {
            n.min_width
        };
        format!("{base}.max({min:?}){max}.max(0.0)")
    }
}

/// Whether the window is one that the variant `from` is for.
fn from(from: f32) -> String {
    match from >= crate::utility::LANDSCAPE {
        true => format!("cx.from({from:?})"),
        false => format!("cx.window >= {from:?}"),
    }
}

/// `a + b` as code: the sum, if both are numbers.
fn add(a: &str, b: &str) -> String {
    match (a.parse::<f32>(), b.parse::<f32>()) {
        (Ok(a), Ok(b)) => format!("{:?}", a + b),
        _ => format!("({a} + {b})"),
    }
}
