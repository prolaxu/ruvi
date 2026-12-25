//! What the dev tools and tests read about a UI: where each element was
//! written, its state, and how full its lists are. Only in debug builds.
//! Also `View::background`, which every build has.

use super::*;

/// What the box model in the dev tools shows of an element; nothing if
/// there is nothing to say.
fn layout(all: &[(f32, Node)]) -> String {
    let all: Vec<String> = all.iter().map(|(from, n)| describe(*from, n)).collect();
    let plain = describe(0.0, &PLAIN);
    if all.iter().all(|l| *l == plain) {
        return "&[]".into();
    }
    format!("&[{}]", all.join(", "))
}

/// A `<col>` with no classes: not worth a line in the table.
const PLAIN: Node = Node {
    kind: NodeKind::Container(Container {
        row: false,
        wrap: false,
        gap: 0.0,
        line_gap: 0.0,
        cols: 0,
        justify: Justify::Start,
        align: Align::Start,
        padding: NONE,
        bind_gap: None,
        bind_padding: None,
        box_index: None,
        children: Vec::new(),
    }),
    margin: NONE,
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
    grow: false,
    wide: false,
    align_self: None,
    span: 1,
    boxes: (0, 0),
    texts: (0, 0),
};
const NONE: Edges = Edges {
    top: 0.0,
    right: 0.0,
    bottom: 0.0,
    left: 0.0,
};
const BOUND: &str = "follows state";

fn describe(from: f32, n: &Node) -> String {
    let edges = |e: &Edges| format!("[{:?}, {:?}, {:?}, {:?}]", e.top, e.right, e.bottom, e.left);
    let mut limits = Vec::new();
    let mut flow = "text";
    let (mut padding, mut gap) = (NONE, [0.0, 0.0]);
    let (mut justify, mut align) = ("start", "start");
    if let NodeKind::Container(c) = &n.kind {
        flow = match (c.cols, c.row, c.wrap) {
            (1.., ..) => "grid",
            (_, true, true) => "wrap",
            (_, true, _) => "row",
            _ => "column",
        };
        (padding, gap) = (c.padding, [c.gap, c.line_gap]);
        justify = match c.justify {
            Justify::Start => "start",
            Justify::Center => "center",
            Justify::End => "end",
            Justify::Between => "between",
            Justify::Around => "around",
            Justify::Evenly => "evenly",
        };
        align = match c.align {
            Align::Start => "start",
            Align::Center => "center",
            Align::End => "end",
        };
        for (what, bound) in [
            ("padding", c.bind_padding.is_some()),
            ("gap", c.bind_gap.is_some()),
        ] {
            if bound {
                limits.push(format!("{what} {BOUND}"));
            }
        }
    }
    let width = match &n.width {
        Width::Auto => "fill".into(),
        Width::Fit => "fit".into(),
        Width::Px(w) => w.to_string(),
        Width::Percent(p) => format!("{p}%"),
        Width::Expr(_) | Width::ExprPercent(_) => BOUND.into(),
    };
    let height = match &n.height {
        Height::Auto => "fit".into(),
        Height::Px(h) => h.to_string(),
        Height::Expr(_) => BOUND.into(),
        Height::Fill => "fill".into(),
        Height::Screen => "screen".into(),
        Height::Aspect(a) => format!("width / {a}"),
    };
    if n.min_width > 0.0 {
        limits.push(format!("min-width {}", n.min_width));
    }
    if let Some(w) = n.max_width {
        limits.push(format!("max-width {w}"));
    }
    if n.min_height > 0.0 {
        limits.push(format!("min-height {}", n.min_height));
    }
    match n.max_height {
        Some(MaxHeight::Px(h)) => limits.push(format!("max-height {h}")),
        Some(MaxHeight::Screen) => limits.push("max-height screen".into()),
        None => {}
    }
    format!(
        "::ruvi::dev::Layout {{ from: {from:?}, flow: {flow:?}, margin: {}, padding: {}, gap: {gap:?}, justify: {justify:?}, align: {align:?}, width: {width:?}, height: {height:?}, limits: {:?} }}",
        edges(&n.margin),
        edges(&padding),
        limits.join(", ")
    )
}

/// An element's place in the table, from 1: `0` is none.
fn one(o: Option<usize>) -> usize {
    o.map_or(0, |o| o + 1)
}

const DEBUG: &str = "#[cfg(debug_assertions)]";

impl Gen {
    /// `DEV`: where every element was written.
    pub(super) fn origins(&mut self, ui: &Ui) {
        let list = |all: &mut dyn Iterator<Item = Option<usize>>| {
            let all: Vec<String> = all.map(|o| one(o).to_string()).collect();
            all.join(",")
        };
        self.line(DEBUG);
        self.line("static DEV: ::ruvi::dev::Info = ::ruvi::dev::Info {");
        self.line("    root: env!(\"CARGO_MANIFEST_DIR\"),");
        self.line(format!("    source: {:?},", ui.source_name));
        self.line(format!("    background: {},", arr(ui.background)));
        self.line(format!("    size: ({:?}, {:?}),", ui.width, ui.height));
        self.line(format!(
            "    min_size: ({:?}, {:?}),",
            ui.min_width, ui.min_height
        ));
        self.line("    origins: &[");
        for o in &ui.origins {
            self.line(format!(
                "        ::ruvi::dev::Origin {{ tag: {:?}, file: {:?}, line: {}, col: {}, parent: {}, layout: {} }},",
                o.tag,
                o.file,
                o.line,
                o.col,
                one(o.parent),
                layout(&o.layout)
            ));
        }
        self.line("    ],");
        let boxes = list(&mut ui.boxes.iter().map(|b| b.origin));
        let texts = list(&mut ui.texts.iter().map(|t| t.origin));
        self.line(format!("    boxes: &[{boxes}],"));
        self.line(format!("    texts: &[{texts}],"));
        self.line("};");
        self.line("");
    }

    /// `View::background`: the stores' `on_background`.
    pub(super) fn background(&mut self, ui: &Ui) {
        if ui.stores.iter().all(|s| s.background.is_none()) {
            return;
        }
        self.line("    fn background(&mut self) {");
        for st in &ui.stores {
            let Some(call) = &st.background else { continue };
            match st.rows {
                None => self.line(format!("        {}", self.call(call, "self"))),
                Some(_) => {
                    let mut each = call.clone();
                    each.store = in_row(&st.name, "r");
                    self.line(format!(
                        "        for r in 0..self.{}.len() {}",
                        st.root(),
                        self.call(&each, "self")
                    ));
                }
            }
        }
        self.line("    }");
    }

    /// `View::dev_*`: reading and writing the state by name.
    pub(super) fn dev(&mut self, ui: &Ui) {
        self.line(format!("    {DEBUG}"));
        self.line(
            "    fn dev(&self) -> ::std::option::Option<&'static ::ruvi::dev::Info> { Some(&DEV) }",
        );

        self.line(format!("    {DEBUG}"));
        self.line("    fn dev_save(&self) -> ::ruvi::dev::Value {");
        self.line("        ::ruvi::dev::Value::Map(::std::vec![");
        for st in ui.stores.iter().filter(|s| !s.is_part()) {
            self.line(format!(
                "            (::std::string::String::from({:?}), ::ruvi::dev::State::save(&self.{})),",
                st.name, st.name
            ));
        }
        self.line("        ])");
        self.line("    }");

        self.line(format!("    {DEBUG}"));
        self.line("    #[allow(unused_variables)]");
        self.line("    fn dev_load(&mut self, from: &::ruvi::dev::Value) {");
        for st in ui.stores.iter().filter(|s| !s.is_part()) {
            let load = match st.rows {
                None => format!("::ruvi::dev::State::load(&mut self.{}, v);", st.name),
                // As many copies as this build has rows.
                Some(_) => format!(
                    "for (s, v) in self.{}.iter_mut().zip(v.items()) {{ ::ruvi::dev::State::load(s, v); }}",
                    st.name
                ),
            };
            self.line(format!(
                "        if let Some(v) = from.get({:?}) {{ {load} }}",
                st.name
            ));
        }
        self.line("    }");

        self.line(format!("    {DEBUG}"));
        self.line("    #[allow(unused_variables)]");
        self.line(
            "    fn dev_lists(&self, see: &mut dyn FnMut(&'static str, usize, usize, usize)) {",
        );
        for k in 0..self.spans.len() {
            let sp = self.spans[k];
            let first = one(match sp.stride().0 {
                0 => ui.texts[sp.texts.0].origin,
                _ => ui.boxes[sp.boxes.0].origin,
            });
            self.see_len(ui, &sp, |name, len, max| {
                format!("see({name:?}, {len}, {max}, {first});")
            });
        }
        self.line("    }");
    }

    /// Runs `code(name, length, most shown)` for the list of `sp`, in every
    /// row around it. Not for a virtual list, which shows every row.
    pub(super) fn see_len(
        &mut self,
        ui: &Ui,
        sp: &Span,
        code: impl Fn(&str, &str, usize) -> String,
    ) {
        if sp.window.is_some() {
            return;
        }
        let around = self.cur_list.replace(Some(sp.list));
        let (mut loops, mut ends) = (String::new(), String::new());
        for c in self.chain(sp.list).into_iter().filter(|&c| c != sp.list) {
            let (i, it) = (self.index(c, At::Method), self.item(c));
            let (list, max) = (self.list_by_item(c), self.lists[c].max);
            loops += &format!(
                "for ({i}, {it}) in {list}.iter().take({max}).enumerate() {{ let _ = ({i}, {it}); "
            );
            ends += " }";
        }
        // As it is written: `board.cols[..].cards`.
        let mut name = ui.lists[sp.list].name.clone();
        let mut top = sp.list;
        while let Some(p) = ui.lists[top].parent {
            name = format!("{}[..].{name}", ui.lists[p].name);
            top = p;
        }
        let store = &ui.stores[ui.lists[top].store];
        let store = match store.rows {
            Some(_) => in_row(&store.name, ".."),
            None => store.name.clone(),
        };
        let len = format!("{}.len()", self.list_by_item(sp.list));
        self.cur_list.set(around);
        let run = code(&format!("{store}.{name}"), &len, sp.max);
        self.line(format!("        {loops}{run}{ends}"));
    }
}
