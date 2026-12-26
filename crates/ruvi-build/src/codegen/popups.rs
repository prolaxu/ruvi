//! Overlays in the rows of lists. There is one of each for all rows: it
//! shows the first row that has it open, or for a tooltip the one the pointer
//! is over. `ruvi_open` has that row's number.

use super::*;

impl Gen {
    /// The overlay in the rows of a list that box (or label) `i` is in.
    pub(super) fn popup_of(&self, i: usize, texts: bool) -> Option<usize> {
        self.popups.iter().rposition(|p| {
            let r = if texts { p.texts } else { p.boxes };
            p.list.is_some() && (r.0..r.1).contains(&i)
        })
    }

    /// The one that span `k` is in.
    pub(super) fn popup_of_span(&self, k: usize) -> Option<usize> {
        let sp = &self.span_chain(k)[0];
        match sp.stride().0 {
            0 => self.popup_of(sp.all_texts.0, true),
            _ => self.popup_of(sp.all_boxes.0, false),
        }
    }

    /// The list whose rows box `i` is in, or shows one of.
    pub(super) fn list_of_box(&self, i: usize) -> Option<usize> {
        let span = self.innermost(i, false).map(|k| self.spans[k].list);
        span.or_else(|| self.popups[self.popup_of(i, false)?].list)
    }

    /// The one that overlay `k` is in.
    fn popup_around(&self, k: usize) -> Option<usize> {
        let at = self.popups[k].boxes.0;
        self.popups[..k]
            .iter()
            .rposition(|p| p.list.is_some() && p.boxes.0 < at && at < p.boxes.1)
    }

    /// `i`, `i0`, ... of the row that overlay `k` shows, and its items by
    /// reference, in a block that is left open: `{ ... if ... { ...`.
    pub(super) fn in_open_row(&self, k: usize) -> String {
        let l = self.popups[k].list.expect("in a list");
        let (names, each) = self.rows_from(l, "row");
        let mut out = format!(
            "if let ::std::option::Option::Some(row) = self.ruvi_open[{k}] {{ let {names} = {each}; if {} {{ ",
            self.has_rows(l)
        );
        for c in self.chain(l) {
            let (it, i) = (self.item(c), self.index(c, At::Method));
            let _ = write!(out, "let {it} = &{}[{i}]; ", self.list_by_item(c));
        }
        out
    }

    /// The methods that find the row each shows, and show it.
    pub(super) fn popups(&mut self, ui: &Ui) {
        for (k, o) in ui.overlays.iter().enumerate() {
            let Some(l) = o.list else { continue };
            let cur = self.cur_list.replace(Some(l));
            self.find_row(ui, k, o, l);
            self.show_row(ui, k, o);
            self.cur_list.set(cur);
        }
        if ui.overlays.iter().all(|o| o.list.is_none()) {
            return;
        }
        self.line("");
        self.line("    /// Shows what the overlays in rows show, all of it.");
        self.line("    fn ruvi_show_all(&mut self) {");
        for (k, _) in ui
            .overlays
            .iter()
            .enumerate()
            .filter(|(_, o)| o.list.is_some())
        {
            self.line(format!("        self.ruvi_show_{k}();"));
        }
        self.line("    }");
    }

    /// `ruvi_find_<k>`: the number of the row that has overlay `k` open.
    fn find_row(&mut self, ui: &Ui, k: usize, o: &Overlay, l: usize) {
        self.line("");
        self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
        self.line(format!(
            "    fn ruvi_find_{k}(&self) -> ::std::option::Option<usize> {{"
        ));
        let mut chain = self.chain(l);
        let row = self.row_of(l, At::Method);
        let mut ends = String::new();
        let around = self.popup_around(k);
        let fixed = match (o.hover, around) {
            (true, _) => Some((l, format!("self.ruvi_over[{k}]?"))),
            (false, Some(p)) => {
                let list = self.popups[p].list.expect("in a list");
                Some((list, format!("self.ruvi_open[{p}]?")))
            }
            _ => None,
        };
        if let Some((list, open)) = fixed {
            let (names, each) = self.rows_from(list, "row");
            self.line(format!("        let row = {open};"));
            self.line(format!("        let {names} = {each};"));
            self.line(format!("        {}", self.items_try(list, false)));
            let done = self.chain(list);
            chain.retain(|c| !done.contains(c));
        }
        for c in chain {
            let (i, it) = (self.index(c, At::Method), self.item(c));
            // Of a virtual list, the rows there are.
            let (first, max) = self.shown_rows(o, c);
            let list = self.list_by_item(c);
            self.line(format!(
                "        for ({i}, {it}) in {list}.iter().enumerate().skip({first}).take({max}) {{"
            ));
            ends.push('}');
        }
        let show = match &o.show {
            Some(e) => self.code(e, At::Method),
            None => "true".into(),
        };
        let _ = ui;
        self.line(format!(
            "        if {show} {{ return ::std::option::Option::Some({row}); }}"
        ));
        self.line(format!("        {ends}"));
        self.line("        ::std::option::Option::None");
        self.line("    }");
    }

    /// The first row there is of list `l`, which overlay `o` is in, and how
    /// many there can be.
    fn shown_rows(&self, o: &Overlay, l: usize) -> (String, usize) {
        let own = o.anchor.and_then(|a| self.innermost(a, false));
        let own = own.and_then(|k| self.span_chain(k).into_iter().find(|sp| sp.list == l));
        let any = || self.spans.iter().find(|sp| sp.list == l).copied();
        match own.or_else(any) {
            Some(sp) => (sp.first(), sp.max),
            None => ("0".into(), self.lists[l].max),
        }
    }

    /// `ruvi_show_<k>`: finds the row that overlay `k` shows and writes what
    /// it shows of it.
    fn show_row(&mut self, ui: &Ui, k: usize, o: &Overlay) {
        self.line("");
        self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
        self.line(format!("    fn ruvi_show_{k}(&mut self) {{"));
        self.line(format!("        let was = self.ruvi_open[{k}];"));
        self.line(format!(
            "        self.ruvi_open[{k}] = self.ruvi_find_{k}();"
        ));
        self.line(format!("        let moved = was != self.ruvi_open[{k}];"));
        self.line("        self.ruvi_dirty |= moved;");
        if o.submenu {
            self.line(format!(
                "        self.ruvi_last[{k}] = self.ruvi_open[{k}].or(self.ruvi_last[{k}]);"
            ));
        }
        self.line(format!("        {}", self.in_open_row(k)));
        let mine = |i: usize, texts: bool| {
            self.popup_of(i, texts) == Some(k)
                && !self.spans.iter().any(|sp| {
                    let r = if texts { sp.all_texts } else { sp.all_boxes };
                    (r.0..r.1).contains(&i)
                })
        };
        let mut writes = Vec::new();
        for i in (o.boxes.0..o.boxes.1).filter(|&i| mine(i, false)) {
            let place = format!("self.ruvi_boxes[{i}]");
            writes.extend(
                self.write_box(&ui.boxes[i], &place)
                    .into_iter()
                    .map(|w| w.1),
            );
        }
        for i in (o.texts.0..o.texts.1).filter(|&i| mine(i, true)) {
            let t = &ui.texts[i];
            if let Some(e) = &t.bind_color {
                let c = self.code(e, At::Method);
                writes.push(format!("self.ruvi_texts[{i}].color = {c};"));
            }
            if t.is_bound() {
                writes.push(self.write_label(&format!("self.ruvi_texts[{i}].text"), &t.template));
            }
        }
        for w in writes {
            self.line(format!("            {w}"));
        }
        self.line("        } }");
        // The lists in it are now of another row.
        let mut lists: Vec<usize> = (0..self.spans.len())
            .filter(|&s| self.popup_of_span(s) == Some(k))
            .map(|s| self.spans[s].list)
            .collect();
        lists.sort_unstable();
        lists.dedup();
        for li in lists {
            self.line(format!("        if moved {{ self.ruvi_fill_{li}(true); }}"));
        }
        self.line("    }");
    }

    /// The change slots that what overlay `k` shows depends on.
    pub(super) fn popup_deps(&self, ui: &Ui, k: usize) -> Vec<usize> {
        let o = &ui.overlays[k];
        let mut deps: Vec<usize> = o.show.iter().flat_map(|e| ui.deps(e)).collect();
        for c in self.chain(o.list.expect("in a list")) {
            deps.push(ui.list_slot(c));
        }
        for i in (o.boxes.0..o.boxes.1).filter(|&i| !ui.boxes[i].copy) {
            deps.extend(ui.boxes[i].bound().flat_map(|e| ui.deps(e)));
        }
        for t in ui.texts[o.texts.0..o.texts.1].iter().filter(|t| !t.copy) {
            deps.extend(
                t.bind_color
                    .iter()
                    .chain(t.reads())
                    .flat_map(|e| ui.deps(e)),
            );
        }
        if let Some(p) = self.popup_around(k) {
            deps.extend(self.popup_deps(ui, p));
        }
        deps.sort_unstable();
        deps.dedup();
        deps
    }

    /// `View::open_row` and `set_open_row`.
    pub(super) fn popup_fns(&mut self, ui: &Ui) {
        if ui.overlays.iter().all(|o| o.list.is_none()) {
            return;
        }
        self.line("    fn open_row(&self, layer: usize) -> ::std::option::Option<usize> {");
        self.line("        self.ruvi_open.get(layer).copied().flatten()");
        self.line("    }");
        let all = ui.overlays.iter().enumerate();
        let tips: Vec<usize> = all
            .filter(|(_, o)| o.hover && o.list.is_some())
            .map(|(k, _)| k)
            .collect();
        if tips.is_empty() {
            return;
        }
        self.line("    fn set_open_row(&mut self, layer: usize, row: ::std::option::Option<usize>) -> bool {");
        self.line("        if self.ruvi_over[layer] == row { return false; }");
        self.line("        self.ruvi_over[layer] = row;");
        self.line("        match layer {");
        for k in tips {
            self.line(format!("            {k} => self.ruvi_show_{k}(),"));
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("        true");
        self.line("    }");
    }
}
