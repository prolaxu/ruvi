//! `UiState`: the stores, change tracking (`sync`), and writing changed
//! values into boxes and labels (`ruvi_apply`, `ruvi_fill_*`).

use super::*;

/// The stores, those that are in another before it.
pub(super) fn parts_first(ui: &Ui) -> impl Iterator<Item = &Store> {
    let mut all: Vec<&Store> = ui.stores.iter().collect();
    all.sort_by_key(|s| std::cmp::Reverse(s.name.matches('.').count()));
    all.into_iter()
}

impl Gen {
    /// `self.x` and `self.ruvi_prev.x` for change slot `i`.
    pub(super) fn slot_place(&self, ui: &Ui, i: usize) -> String {
        if !ui.inputs.is_empty() && i == ui.focus_slot() {
            return "ruvi_focus".into();
        }
        let roots = ui.roots();
        let (nv, nl) = (ui.vars.len(), roots.len());
        if i < nv {
            let v = &ui.vars[i];
            let st = &ui.stores[v.store];
            if st.rows.is_some() {
                // One copy per row: compared as a whole.
                return st.root().into();
            }
            format!("{}.{}", st.name, v.name)
        } else if i < nv + nl {
            let l = &ui.lists[roots[i - nv]];
            let st = &ui.stores[l.store];
            match st.rows {
                Some(_) => st.root().into(),
                None => format!("{}.{}", st.name, l.name),
            }
        } else {
            let st = &ui.stores[ui.wholes()[i - nv - nl]];
            match st.rows {
                Some(_) => st.root().into(),
                None => st.name.clone(),
            }
        }
    }

    /// The window of root list `li`, if all that shows it is one virtual list:
    /// then only the rows in the window are compared, and only those are kept,
    /// however long the list is.
    pub(super) fn windowed(&self, ui: &Ui, li: usize) -> Option<usize> {
        let mut spans = self.spans.iter().filter(|sp| sp.list == li);
        let (w, _) = spans.next()?.window?;
        let read = |g: &Getter| g.deps.contains(&Dep::List(li));
        let alone = spans.next().is_none()
            && ui.lists[li].by.is_none()
            && !ui.stores[ui.lists[li].store].whole
            && ui.stores[ui.lists[li].store].rows.is_none()
            && !ui.lists.iter().any(|l| l.same == Some(li))
            && !ui.getters.iter().any(read);
        alone.then_some(w)
    }

    /// The window of the list compared in change slot `i`, see `windowed`.
    fn windowed_slot(&self, ui: &Ui, i: usize) -> Option<usize> {
        let mut roots = ui.roots().into_iter();
        roots
            .find(|&l| ui.list_slot(l) == i)
            .and_then(|l| self.windowed(ui, l))
    }

    /// The statement that keeps what is shown in change slot `i`, of `s`.
    fn keep(&self, ui: &Ui, i: usize, s: &str) -> String {
        let p = self.slot_place(ui, i);
        match self.windowed_slot(ui, i) {
            Some(w) => format!("{s}.ruvi_seen[{w}] = ::ruvi::__see_rows(&{s}.{p}, {s}.ruvi_win[{w}], &mut {s}.ruvi_prev.{p});"),
            None => format!("{s}.ruvi_prev.{p}.clone_from(&{s}.{p});"),
        }
    }

    /// `c[1] || c[4]` for the slots in `deps`, or `true` when there are none.
    pub(super) fn changed(deps: &[usize]) -> String {
        if deps.is_empty() {
            return "true".into();
        }
        deps.iter()
            .map(|d| format!("c[{d}]"))
            .collect::<Vec<_>>()
            .join(" || ")
    }

    pub(super) fn state(&mut self, ui: &Ui) {
        let n = ui.slot_count();
        let fields = |g: &mut Self, prefix: &str| {
            for st in ui.stores.iter().filter(|s| !s.is_part()) {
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
            for st in ui.stores.iter().filter(|s| !s.is_part()) {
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
        // A store can be all methods, like one that only sets the theme.
        self.line("#[allow(dead_code)]");
        self.line("struct RuviPrev {");
        fields(self, "");
        if !ui.inputs.is_empty() {
            self.line("    ruvi_focus: ::std::option::Option<(usize, usize)>,");
        }
        self.line("}");
        self.line("");
        self.line("/// The UI's state: one field per store. Change the stores directly; after");
        self.line(
            "/// every event ruvi compares them with what is shown and updates what changed.",
        );
        self.line("pub struct UiState {");
        fields(self, "pub ");
        if !ui.inputs.is_empty() {
            self.line("    ruvi_focus: ::std::option::Option<(usize, usize)>,");
            self.line("    /// The caret and selection in the focused input.");
            self.line("    ruvi_sel: ::ruvi::Sel,");
            self.line("    /// The input `ruvi_sel` belongs to.");
            self.line("    ruvi_sel_of: ::std::option::Option<(usize, usize)>,");
            if ui.tells() {
                self.line("    /// The input that was told it has the keyboard.");
                self.line("    ruvi_told: ::std::option::Option<(usize, usize)>,");
            }
            if ui.debounces() {
                self.line(
                    "    /// The input whose @change waits, and whether it was typed in since.",
                );
                self.line("    ruvi_late: ::std::option::Option<(usize, usize)>,");
                self.line("    ruvi_again: bool,");
            }
            if ui.inputs.iter().any(|i| i.target.is_none()) {
                self.line("    /// The text of an input that only tells what was typed.");
                self.line("    ruvi_typed: ::std::string::String,");
            }
            let carets = ui.inputs.iter().filter(|i| i.caret.is_some()).count();
            if carets > 0 {
                self.line("    /// What the stores' carets were last.");
                self.line(format!("    ruvi_carets: [::ruvi::Sel; {carets}],"));
            }
        }
        let nw = self.windows();
        if !ui.scrolls.is_empty() {
            self.line(
                "    /// Content height of each box that is a scroll area, from the last layout.",
            );
            self.line("    ruvi_extents: ::std::vec::Vec<f32>,");
        }
        for st in ui.stores.iter().filter(|s| s.key.is_some()) {
            self.line("    /// Whose state each row's is.");
            self.line(format!(
                "    ruvi_keys_{}: ::std::vec::Vec<::std::option::Option<u64>>,",
                st.name
            ));
        }
        if ui.anchors() {
            self.line("    /// How far each overlay's anchor has been scrolled.");
            self.line(format!(
                "    ruvi_scrolled: [[f32; 2]; {}],",
                ui.overlays.len()
            ));
        }
        if ui.overlays.iter().any(|o| o.list.is_some()) {
            let n = ui.overlays.len();
            self.line("    /// The row that each overlay in a list's rows shows, and for a");
            self.line("    /// tooltip the row the pointer is over.");
            self.line(format!(
                "    ruvi_open: [::std::option::Option<usize>; {n}],"
            ));
            self.line("    #[allow(dead_code)]");
            self.line(format!(
                "    ruvi_over: [::std::option::Option<usize>; {n}],"
            ));
            if ui.overlays.iter().any(|o| o.list.is_some() && o.submenu) {
                self.line("    /// The one that each menu in a menu showed last.");
                self.line(format!(
                    "    ruvi_last: [::std::option::Option<usize>; {n}],"
                ));
            }
        }
        if ui.at_caret() {
            self.line("    /// Where the caret is in the window.");
            self.line("    ruvi_caret: [f32; 4],");
        }
        if ui.at_pointer() {
            self.line("    /// Where the last right click was.");
            self.line("    ruvi_pointer: [f32; 2],");
        }
        if ui.any_off() {
            self.line("    /// Which boxes are disabled.");
            self.line("    ruvi_off: ::std::vec::Vec<bool>,");
        }
        if nw > 0 {
            self.line("    /// First row shown by each virtual list.");
            self.line(format!("    ruvi_win: [usize; {nw}],"));
            if self.uneven() {
                self.line("    /// How tall their rows are, where these differ.");
                self.line("    ruvi_rows: ::std::vec::Vec<::ruvi::Rows>,");
            }
            self.line("    /// The first row and the length each was last compared with.");
            self.line("    #[allow(dead_code)]");
            self.line(format!("    ruvi_seen: [(usize, usize); {nw}],"));
        }
        self.line("    #[allow(dead_code)]");
        self.line("    ruvi_prev: RuviPrev,");
        self.line("    ruvi_boxes: ::std::vec::Vec<::ruvi::BoxInstance>,");
        self.line("    ruvi_texts: ::std::vec::Vec<::ruvi::TextLabel>,");
        self.line("    ruvi_dirty: bool,");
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
            "ruvi_focus: None,"
        };
        if !focus.is_empty() {
            self.line(format!("            {focus}"));
            self.line("            ruvi_sel: ::ruvi::Sel::at(0),");
            self.line("            ruvi_sel_of: None,");
            if ui.tells() {
                self.line("            ruvi_told: None,");
            }
            if ui.debounces() {
                self.line("            ruvi_late: None,");
                self.line("            ruvi_again: false,");
            }
            if ui.inputs.iter().any(|i| i.target.is_none()) {
                self.line("            ruvi_typed: ::std::string::String::new(),");
            }
            let carets = ui.inputs.iter().filter(|i| i.caret.is_some()).count();
            if carets > 0 {
                self.line(format!(
                    "            ruvi_carets: [::ruvi::Sel::at(0); {carets}],"
                ));
            }
        }
        if ui.anchors() {
            self.line(format!(
                "            ruvi_scrolled: [[0.0; 2]; {}],",
                ui.overlays.len()
            ));
        }
        if ui.overlays.iter().any(|o| o.list.is_some()) {
            let n = ui.overlays.len();
            self.line(format!("            ruvi_open: [None; {n}],"));
            self.line(format!("            ruvi_over: [None; {n}],"));
            if ui.overlays.iter().any(|o| o.list.is_some() && o.submenu) {
                self.line(format!("            ruvi_last: [None; {n}],"));
            }
        }
        if ui.at_caret() {
            self.line("            ruvi_caret: [0.0; 4],");
        }
        if ui.at_pointer() {
            self.line("            ruvi_pointer: [0.0; 2],");
        }
        if ui.any_off() {
            self.line(format!(
                "            ruvi_off: ::std::vec![false; {}],",
                ui.boxes.len()
            ));
        }
        if nw > 0 {
            self.line(format!("            ruvi_win: [0; {nw}],"));
            if self.uneven() {
                self.line(format!(
                    "            ruvi_rows: ::std::vec![::std::default::Default::default(); {nw}],"
                ));
            }
            self.line(format!("            ruvi_seen: [(0, 0); {nw}],"));
        }
        if !ui.scrolls.is_empty() {
            self.line("            ruvi_extents: ::std::vec::Vec::new(),");
        }
        for st in ui.stores.iter().filter(|s| s.key.is_some()) {
            self.line(format!(
                "            ruvi_keys_{}: ::std::vec::Vec::new(),",
                st.name
            ));
        }
        self.line("            ruvi_prev: RuviPrev {");
        inits(self, "                ");
        if !focus.is_empty() {
            self.line(format!("                {focus}"));
        }
        self.line("            },");
        self.line("            ruvi_boxes: initial_boxes(),");
        self.line("            ruvi_texts: initial_texts(),");
        self.line("            ruvi_dirty: true,");
        self.line("        };");
        self.refresh(ui, "s", "        ");
        for st in parts_first(ui) {
            let Some(a) = &st.init else { continue };
            match st.rows {
                None => self.line(format!("        {}", self.call(a, "s"))),
                Some(_) => {
                    let mut each = a.clone();
                    each.store = in_row(&st.name, "r");
                    self.line(format!(
                        "        for r in 0..s.{}.len() {}",
                        st.root(),
                        self.call(&each, "s")
                    ));
                }
            }
        }
        if ui.stores.iter().any(|s| s.init.is_some()) {
            self.refresh(ui, "s", "        ");
        }
        if !ui.watches.is_empty() {
            self.line("        s.ruvi_watch(true);");
        }
        if let Some(k) = ui.autofocus {
            self.line(format!(
                "        s.ruvi_focus = ::std::option::Option::Some(({k}, 0));"
            ));
        }
        if !self.fixed(ui).is_empty() {
            self.line("        s.ruvi_start();");
        }
        self.line(format!("        s.ruvi_apply(&[true; {n}]);"));
        // The previous state starts equal to the state, so lists that start
        // with items must be written in full once.
        for li in 0..ui.lists.len() {
            if self.spans.iter().any(|sp| sp.list == li) {
                self.line(format!("        s.ruvi_fill_{li}(true);"));
            }
        }
        let mut kept: Vec<String> = (0..n).map(|i| self.keep(ui, i, "s")).collect();
        kept.dedup();
        for keep in kept {
            self.line(format!("        {keep}"));
        }
        self.line("        s");
        self.line("    }");
        self.watch_fn(ui);
        self.focus_api(ui);
        self.editing_fn(ui);
        self.start(ui);
        self.apply(ui);
        self.popups(ui);
        self.forms(ui);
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
        self.line("impl ::ruvi::View for UiState {");
        self.line("    fn layout(&mut self, width: f32, height: f32, measure: &mut dyn FnMut(&str, f32, u32, f32) -> [f32; 2]) -> f32 {");
        self.line("        self.ruvi_dirty = false;");
        self.line("        layout_all(self, width, height, measure)");
        self.line("    }");
        self.line("    fn boxes(&self) -> &[::ruvi::BoxInstance] {");
        self.line("        &self.ruvi_boxes");
        self.line("    }");
        self.line("    fn texts(&self) -> &[::ruvi::TextLabel] {");
        self.line("        &self.ruvi_texts");
        self.line("    }");
        self.line("    fn meta(&self) -> &'static ::ruvi::Meta {");
        self.line("        &META");
        self.line("    }");
        self.line("    fn dirty(&self) -> bool {");
        self.line("        self.ruvi_dirty");
        self.line("    }");
        self.line("    fn sync(&mut self) -> bool {");
        if ui.inputs.iter().any(|i| i.list.is_some()) {
            self.line("        // The row that was typed in is gone.");
            self.line("        if self.ruvi_focus.is_some() && self.ruvi_editing().is_none() { self.ruvi_focus = ::std::option::Option::None; }");
        }
        if ui.inputs.iter().any(|i| i.trim) {
            self.line("        if let ::std::option::Option::Some(f) = self.ruvi_prev.ruvi_focus.filter(|f| self.ruvi_focus != ::std::option::Option::Some(*f)) { self.ruvi_trim(f); }");
        }
        if ui.debounces() {
            self.line("        if self.ruvi_late != self.ruvi_focus { self.ruvi_now(); }");
        }
        if ui.tells() {
            self.line("        self.ruvi_tell(self.ruvi_focus);");
        }
        if ui.inputs.iter().any(|i| i.caret.is_some()) {
            self.line("        self.ruvi_follow();");
        }
        self.refresh(ui, "self", "        ");
        if !ui.checks.is_empty() {
            self.line("        self.ruvi_checked();");
        }
        match ui.watches.is_empty() {
            true => {
                let now = self.compared(ui);
                self.line(format!("        let c: [bool; {n}] = {now};"));
            }
            false => self.line(format!(
                "        let c: [bool; {n}] = self.ruvi_watch(false);"
            )),
        }
        self.line("        if !c.contains(&true) {");
        self.line("            return false;");
        self.line("        }");
        self.line("        self.ruvi_apply(&c);");
        for i in 0..n {
            let keep = self.keep(ui, i, "self");
            self.line(format!("        if c[{i}] {{ {keep} }}"));
        }
        let laid_out = self.layout_slots(ui);
        if laid_out.len() == n {
            self.line("        self.ruvi_dirty = true;");
        } else if !laid_out.is_empty() {
            self.line("        // The rest only changes how things are drawn.");
            self.line(format!(
                "        self.ruvi_dirty |= {};",
                Self::changed(&laid_out)
            ));
        }
        self.line("        true");
        self.line("    }");
        self.action(ui);
        self.drag(ui);
        self.listeners(ui);
        self.image_fn(ui);
        self.aria_fn(ui);
        self.effects_fn(ui);
        self.form_view(ui);
        self.line("    fn restyle(&mut self) {");
        if !ui.checks.is_empty() {
            self.line("        // What they say can be in another language now.");
            self.line("        self.ruvi_checked();");
        }
        if !self.fixed(ui).is_empty() {
            self.line("        self.ruvi_start();");
        }
        self.line(format!("        self.ruvi_apply(&[true; {n}]);"));
        self.line("        self.ruvi_dirty = true;");
        self.line("    }");
        self.window_fns(ui);
        self.popup_fns(ui);
        self.background(ui);
        self.dev(ui);
        if !ui.scrolls.is_empty() {
            self.line("    fn extent(&self, area: usize) -> f32 {");
            self.line(
                "        self.ruvi_extents.get(META.scrolls[area].index).copied().unwrap_or(0.0)",
            );
            self.line("    }");
        }
        if ui.anchors() {
            self.line("    fn set_scrolled(&mut self, layer: usize, by: [f32; 2]) {");
            self.line("        self.ruvi_scrolled[layer] = by;");
            self.line("    }");
        }
        self.key(ui);
        if !ui.inputs.is_empty() {
            self.line("    fn editing(&mut self) -> ::std::option::Option<::ruvi::Editing<'_>> {");
            self.line("        self.ruvi_editing()");
            self.line("    }");
            self.line("    fn edited(&mut self) {");
            self.line("        self.ruvi_changed();");
            self.line("    }");
            self.late(ui);
        }
        self.line("}");
    }

    /// Which change slots differ from what is shown, as an array.
    fn compared(&self, ui: &Ui) -> String {
        let each: Vec<String> = (0..ui.slot_count())
            .map(|i| {
                let p = self.slot_place(ui, i);
                match self.windowed_slot(ui, i) {
                    Some(w) => format!("::ruvi::__rows_changed(&self.{p}, self.ruvi_win[{w}], &self.ruvi_prev.{p}, self.ruvi_seen[{w}])"),
                    None => format!("self.{p} != self.ruvi_prev.{p}"),
                }
            })
            .collect();
        format!("[{}]", each.join(", "))
    }

    /// `ruvi_watch`: runs each `v-watch` that reads something that changed,
    /// or all of them. One can change what another reads, or what a store
    /// works something out from; so it looks again, but not forever.
    fn watch_fn(&mut self, ui: &Ui) {
        if ui.watches.is_empty() {
            return;
        }
        let n = ui.slot_count();
        let now = self.compared(ui);
        self.line("    #[allow(unused_variables, unused_assignments, unused_parens)]");
        self.line(format!(
            "    fn ruvi_watch(&mut self, all: bool) -> [bool; {n}] {{"
        ));
        self.line(format!("        let mut c: [bool; {n}] = {now};"));
        for (k, _) in ui.watches.iter().enumerate() {
            self.line(format!("        let mut seen{k} = [false; {n}];"));
        }
        self.line("        for turn in 0..4 {");
        self.line("            let mut ran = false;");
        for (k, a) in ui.watches.iter().enumerate() {
            let mut deps: Vec<usize> = Vec::new();
            // What a method called here has worked out is read after it, and
            // is no reason to call it again.
            let mut own: Vec<&str> = Vec::new();
            let own_slot = |d: &usize, own: &[&str]| {
                let var = ui.vars.get(*d);
                var.is_some_and(|v| own.contains(&ui.stores[v.store].name.as_str()))
            };
            for step in &a.steps {
                let reads = step.expr().into_iter().flat_map(|e| ui.deps(e));
                deps.extend(reads.filter(|d| !own_slot(d, &own)));
                if let Step::Call(c) = step {
                    own.push(&c.store);
                    for (_, v) in &c.values {
                        if let ValTy::List(e) = v {
                            deps.extend(ui.deps(e));
                        }
                    }
                }
            }
            deps.sort_unstable();
            deps.dedup();
            let new: Vec<String> = deps
                .iter()
                .map(|d| format!("c[{d}] && !seen{k}[{d}]"))
                .collect();
            let new = new.iter().map(|n| format!(" || ({n})")).collect::<String>();
            self.line(format!("            if (all && turn == 0){new} {{"));
            self.line(format!("                seen{k} = c;"));
            let run = self.run(a);
            self.line(format!("                {run}"));
            self.line(format!("                c = {now};"));
            self.line("                ran = true;");
            self.line("            }");
        }
        self.line("            if !ran { break; }");
        self.refresh(ui, "self", "            ");
        self.line(format!("            c = {now};"));
        self.line("        }");
        self.line("        c");
        self.line("    }");
    }

    /// Lets stores with watchers and computed lists bring those up to date.
    fn refresh(&mut self, ui: &Ui, base: &str, indent: &str) {
        self.refresh_all(ui, base, indent, false);
        for st in &ui.stores {
            let (Some((list, n)), Some(key)) = (st.rows, &st.key) else {
                continue;
            };
            let row = self.key_of_row(ui, list, key, base);
            let inits: Vec<String> = parts_first(ui)
                .filter(|x| x.root() == st.name)
                .filter_map(|x| {
                    let init = Call {
                        store: format!("0{}", &x.name[st.name.len()..]),
                        ..x.init.clone()?
                    };
                    Some(self.call(&init, "new"))
                })
                .collect();
            let new = match inits.is_empty() {
                true => "::std::default::Default::default()".to_string(),
                false => format!(
                    "{{ let mut new = ({}::default(),); {}; new.0 }}",
                    st.ty,
                    inits.join("; ")
                ),
            };
            self.line(format!(
                "{indent}::ruvi::__rekey(&mut {base}.ruvi_keys_{0}, (0..{n}).map(|r| {row}), &mut {base}.{0}, || {new});",
                st.name
            ));
        }
        self.refresh_all(ui, base, indent, true);
    }

    /// What the item in row `r` of `list` is known by, as code.
    fn key_of_row(&self, ui: &Ui, list: usize, key: &RowKey, base: &str) -> String {
        let around = self.cur_list.replace(Some(list));
        let (names, each) = self.rows_from(list, "r");
        let mut finds = String::new();
        let mut keys = Vec::new();
        for (k, c) in self.chain(list).into_iter().enumerate() {
            let (i, it) = (self.index(c, At::Method), self.item(c));
            let from = match ui.lists[c].parent {
                None => self.list_in(c, base, At::Method),
                Some(p) => format!("{}.{}", self.item(p), ui.lists[c].name),
            };
            finds += &format!("let {it} = {from}.get({i})?; let _ = {it}; ");
            keys.push(match key.0.get(k).cloned().flatten() {
                Some(m) => format!("::ruvi::__key(&{it}{m})"),
                None => format!("::ruvi::__key(&{})", self.place(c, At::Method)),
            });
        }
        self.cur_list.set(around);
        let one = keys.len() == 1;
        let key = match one {
            true => keys.remove(0),
            false => format!("::ruvi::__key(&({}))", keys.join(", ")),
        };
        format!("(|| {{ let {names} = {each}; {finds}::std::option::Option::Some({key}) }})()")
    }

    /// `refresh`, for the stores that a component has in every row, or the others.
    fn refresh_all(&mut self, ui: &Ui, base: &str, indent: &str, in_rows: bool) {
        for st in parts_first(ui).filter(|s| s.rows.is_some() == in_rows) {
            let Some(a) = &st.refresh else { continue };
            let (name, each) = match st.rows {
                None => (a.clone(), String::new()),
                Some(_) => {
                    let mut each = a.clone();
                    each.store = in_row(&st.name, "r");
                    (each, format!("for r in 0..{base}.{}.len() ", st.root()))
                }
            };
            self.line(format!("{indent}{each}{}", self.call(&name, base)));
        }
    }

    /// Every write outside lists, with what it reads.
    fn writes(&self, ui: &Ui) -> Vec<(Vec<Expr>, String)> {
        let mut out = Vec::new();
        for (i, b) in ui.boxes.iter().enumerate().filter(|(_, b)| !b.in_list) {
            out.extend(self.write_box(b, &format!("self.ruvi_boxes[{i}]")));
        }
        for (i, t) in ui.texts.iter().enumerate().filter(|(_, t)| !t.in_list) {
            if let Some(e) = &t.bind_color {
                let c = self.code(e, At::Method);
                out.push((
                    vec![e.clone()],
                    format!("self.ruvi_texts[{i}].color = {c};"),
                ));
            }
            if t.is_bound() {
                let write = self.write_label(&format!("self.ruvi_texts[{i}].text"), &t.template);
                out.push((t.reads().cloned().collect(), write));
            }
        }
        out
    }

    /// The writes that read no state.
    fn fixed(&self, ui: &Ui) -> Vec<String> {
        self.writes(ui)
            .into_iter()
            .filter(|(reads, _)| reads.iter().all(Expr::is_const))
            .map(|(_, write)| write)
            .collect()
    }

    /// `ruvi_start`: what no state changes, like the initials of a fixed name.
    fn start(&mut self, ui: &Ui) {
        let fixed = self.fixed(ui);
        if fixed.is_empty() {
            return;
        }
        self.line("");
        self.line("    /// Writes what no state changes: once, at the start.");
        self.line("    fn ruvi_start(&mut self) {");
        for write in &fixed {
            self.line(format!("        {write}"));
        }
        self.line("    }");
    }

    /// The change slots that take part in the layout: lists, texts, and all
    /// that layout code reads. The others only change how things are drawn.
    pub(super) fn layout_slots(&self, ui: &Ui) -> Vec<usize> {
        let mut out: Vec<usize> = (0..ui.lists.len()).map(|li| ui.list_slot(li)).collect();
        let laid_out = self.laid_out.borrow();
        for e in ui.texts.iter().flat_map(|t| t.reads()).chain(&*laid_out) {
            let deps = ui.deps(e);
            let mut reads = false;
            e.each_sym(&mut |s| reads |= !matches!(s, crate::expr::Sym::Space(_)));
            if deps.is_empty() && reads {
                // A getter that reads no field: no telling when it changes.
                return (0..ui.slot_count()).collect();
            }
            out.extend(deps);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Writes every binding whose inputs changed (`c`, one flag per slot).
    pub(super) fn apply(&mut self, ui: &Ui) {
        let n = ui.slot_count();
        self.line("");
        self.line("    #[allow(unused_variables)]");
        self.line(format!("    fn ruvi_apply(&mut self, c: &[bool; {n}]) {{"));
        // Everything that reads the same state goes under one test.
        let mut groups: Vec<(Vec<usize>, Vec<String>)> = Vec::new();
        for (reads, write) in self.writes(ui) {
            if reads.iter().all(Expr::is_const) {
                continue; // in `ruvi_start`
            }
            let mut deps: Vec<usize> = reads.iter().flat_map(|e| ui.deps(e)).collect();
            deps.sort_unstable();
            deps.dedup();
            match groups.iter_mut().find(|(d, _)| *d == deps) {
                Some((_, g)) => g.push(write),
                None => groups.push((deps, vec![write])),
            }
        }
        for (deps, writes) in groups {
            self.line(format!("        if {} {{", Self::changed(&deps)));
            for write in writes {
                self.line(format!("            {write}"));
            }
            self.line("        }");
        }
        for k in (0..ui.overlays.len()).filter(|&k| ui.overlays[k].list.is_some()) {
            let deps = self.popup_deps(ui, k);
            self.line(format!(
                "        if {} {{ self.ruvi_show_{k}(); }}",
                Self::changed(&deps)
            ));
        }
        for (li, l) in ui.lists.iter().enumerate() {
            // The list itself, plus anything else its item bindings read.
            let mut deps = vec![ui.list_slot(li)];
            deps.extend(l.by.map(|by| ui.list_slot(by)));
            for sp in self.spans.iter().filter(|sp| sp.list == li) {
                for b in &ui.boxes[sp.boxes.0..sp.boxes.1] {
                    for e in b.bound() {
                        deps.extend(ui.deps(e));
                    }
                }
                for t in &ui.texts[sp.texts.0..sp.texts.1] {
                    if let Some(e) = &t.bind_color {
                        deps.extend(ui.deps(e));
                    }
                    for e in t.reads() {
                        deps.extend(ui.deps(e));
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
                    "        if c[{own}] {{ self.ruvi_fill_{name}(false); }}"
                ));
            } else {
                self.line(format!(
                    "        if {} {{ self.ruvi_fill_{name}(true); }} else if c[{own}] {{ self.ruvi_fill_{name}(false); }}",
                    Self::changed(&others)
                ));
            }
        }
        self.line("    }");
    }

    /// The code that writes each item of list `li` into its slots, and says so
    /// when there are more items than slots.
    pub(super) fn fill(&mut self, ui: &Ui, li: usize) {
        let l = &ui.lists[li];
        self.line("");
        self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
        self.line(format!(
            "    /// Writes the items of `{}` into their slots: all of them, or only",
            l.name
        ));
        self.line("    /// those that differ from what is shown.");
        self.line(format!("    fn ruvi_fill_{li}(&mut self, all: bool) {{"));
        let spans: Vec<(usize, Span)> = self
            .spans
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, sp)| sp.list == li)
            .collect();
        let prev_cur = self.cur_list.replace(Some(li));
        for (k, sp) in spans {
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
            let spans = self.span_chain(k);
            let popup = self.popup_of_span(k);
            // Rows are compared with what is shown; so are the rows around
            // them, if these show something of those.
            let reads = self.rows_read(ui, &sp, &skip_box, &skip_text);
            let (mut bo, mut to) = (String::new(), String::new());
            let mut same = Vec::new();
            if let Some(p) = popup {
                self.line(format!("        {}", self.in_open_row(p)));
                for (d, l) in self
                    .chain(self.popups[p].list.expect("in a list"))
                    .into_iter()
                    .enumerate()
                    .filter(|(_, l)| reads.contains(l))
                {
                    let (was, it) = (self.shown_item(ui, l), self.item(l));
                    self.line(format!(
                        "        let around{d} = all || {was} == Some({it});"
                    ));
                    same.push(format!("around{d}"));
                }
            }
            for (d, o) in spans.iter().enumerate() {
                let last = d + 1 == spans.len();
                let r = if last { "slot".into() } else { format!("r{d}") };
                let (i, it) = (self.index(o.list, At::Method), self.item(o.list));
                let list = self.list_by_item(o.list);
                let (sb, st) = o.stride();
                let skip = match (d, o.window) {
                    (0, Some(_)) => {
                        self.line(format!("        let first = {};", o.first()));
                        ".skip(first)"
                    }
                    _ => "",
                };
                self.line(format!(
                    "        for ({r}, {it}) in {list}.iter(){skip}.take({}).enumerate() {{",
                    o.max
                ));
                self.line(match skip {
                    "" => format!("        let {i} = {r};"),
                    _ => format!("        let {i} = first + {r};"),
                });
                if last || reads.contains(&o.list) {
                    let was = self.shown_item(ui, o.list);
                    match last {
                        true => same.push(format!("{was} == Some({it})")),
                        false => {
                            self.line(format!("        let same{d} = all || {was} == Some({it});"));
                            same.push(format!("same{d}"));
                        }
                    }
                }
                let _ = write!(bo, " + {r} * {sb}");
                let _ = write!(to, " + {r} * {st}");
            }
            self.line(format!(
                "            if !all && {} {{ continue; }}",
                same.join(" && ")
            ));
            let boxes = ui.boxes.iter().enumerate().take(sp.boxes.1);
            for (i, b) in boxes.skip(sp.boxes.0) {
                if skip_box(i) {
                    continue;
                }
                let place = format!("self.ruvi_boxes[{i}{bo}]");
                for (_, write) in self.write_box(b, &place) {
                    self.line(format!("            {write}"));
                }
            }
            let texts = ui.texts.iter().enumerate().take(sp.texts.1);
            for (i, t) in texts.skip(sp.texts.0) {
                if skip_text(i) {
                    continue;
                }
                if let Some(e) = &t.bind_color {
                    let e = self.code(e, At::Method);
                    self.line(format!("            self.ruvi_texts[{i}{to}].color = {e};"));
                }
                if t.is_bound() {
                    let place = format!("self.ruvi_texts[{i}{to}].text");
                    let write = self.write_label(&place, &t.template);
                    self.line(format!("            {write}"));
                }
            }
            let ends = spans.len() + if popup.is_some() { 2 } else { 0 };
            self.line(format!("        {}", "} ".repeat(ends).trim_end()));
            self.see_len(ui, &sp, |name, len, max| {
                format!("if {len} > {max} {{ ::ruvi::__cut({name:?}, {len}, {max}); }}")
            });
        }
        self.cur_list.set(prev_cur);
        self.line("    }");
    }

    /// The item of list `l`'s current row that is shown now, as an `Option`.
    fn shown_item(&self, ui: &Ui, l: usize) -> String {
        let (def, i) = (&ui.lists[l], self.index(l, At::Method));
        match def.parent {
            Some(p) => format!(
                "{}.and_then(|p| p.{}.get({i}))",
                self.shown_item(ui, p),
                def.name
            ),
            None => {
                let was = match self.windowed(ui, l) {
                    Some(w) => format!("{i}.wrapping_sub(self.ruvi_seen[{w}].0)"),
                    None => i,
                };
                format!(
                    "{}.get({was})",
                    self.list_in(l, "self.ruvi_prev", At::Method)
                )
            }
        }
    }

    /// The lists whose items the rows of `sp` show something of, without
    /// what `skip_box` and `skip_text` leave out.
    fn rows_read(
        &self,
        ui: &Ui,
        sp: &Span,
        skip_box: &dyn Fn(usize) -> bool,
        skip_text: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut out = Vec::new();
        let mut see = |e: &Expr| {
            e.each_sym(&mut |s| {
                if let crate::expr::Sym::Item { list, .. } | crate::expr::Sym::Row(list) = s {
                    out.push(*list);
                }
            })
        };
        for i in (sp.boxes.0..sp.boxes.1).filter(|&i| !skip_box(i)) {
            ui.boxes[i].bound().for_each(&mut see);
        }
        for i in (sp.texts.0..sp.texts.1).filter(|&i| !skip_text(i)) {
            ui.texts[i].bind_color.iter().for_each(&mut see);
            ui.texts[i].reads().for_each(&mut see);
        }
        out
    }
}
