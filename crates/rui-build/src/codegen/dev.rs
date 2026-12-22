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
        self.line("static DEV: ::rui::dev::Info = ::rui::dev::Info {");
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
                "        ::rui::dev::Origin {{ tag: {:?}, file: {:?}, line: {}, col: {}, parent: {} }},",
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
                None => self.line(format!("        {}", call.call_on("self", ""))),
                Some(_) => {
                    let mut each = call.clone();
                    each.store = format!("{}[r]", st.name);
                    self.line(format!(
                        "        for r in 0..self.{}.len() {}",
                        st.name,
                        each.call_on("self", "")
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
            "    fn dev(&self) -> ::std::option::Option<&'static ::rui::dev::Info> { Some(&DEV) }",
        );

        self.line(format!("    {DEBUG}"));
        self.line("    fn dev_save(&self) -> ::rui::dev::Value {");
        self.line("        ::rui::dev::Value::Map(::std::vec![");
        for st in &ui.stores {
            self.line(format!(
                "            (::std::string::String::from({:?}), ::rui::dev::State::save(&self.{})),",
                st.name, st.name
            ));
        }
        self.line("        ])");
        self.line("    }");

        self.line(format!("    {DEBUG}"));
        self.line("    #[allow(unused_variables)]");
        self.line("    fn dev_load(&mut self, from: &::rui::dev::Value) {");
        for st in &ui.stores {
            let load = match st.rows {
                None => format!("::rui::dev::State::load(&mut self.{}, v);", st.name),
                // As many copies as this build has rows.
                Some(_) => format!(
                    "for (s, v) in self.{}.iter_mut().zip(v.items()) {{ ::rui::dev::State::load(s, v); }}",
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
        for sp in self.spans.clone() {
            if sp.window.is_some() {
                continue; // shows every row
            }
            let l = &ui.lists[sp.list];
            let store = &ui.stores[l.store].name;
            let max = sp.max;
            let row = match sp.stride().0 {
                0 => ui.texts[sp.texts.0].origin,
                _ => ui.boxes[sp.boxes.0].origin,
            };
            let first = one(row);
            match sp.parent.map(|p| self.spans[p]) {
                None => self.line(format!(
                    "        see({:?}, self.{store}.{}.len(), {max}, {first});",
                    format!("{store}.{}", l.name),
                    l.name
                )),
                Some(o) => {
                    let outer = &ui.lists[o.list].name;
                    self.line(format!(
                        "        for it in &self.{store}.{outer} {{ see({:?}, it.{}.len(), {max}, {first}); }}",
                        format!("{store}.{outer}[..].{}", l.name),
                        l.name
                    ));
                }
            }
        }
        self.line("    }");
    }
}
