//! What the dev tools and tests read about a UI: where each element was
//! written, its state, and how full its lists are. Only in debug builds.
//! Also `View::background`, which every build has.

use super::*;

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
                "        ::ruvi::dev::Origin {{ tag: {:?}, file: {:?}, line: {}, col: {}, parent: {} }},",
                o.tag,
                o.file,
                o.line,
                o.col,
                one(o.parent)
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
