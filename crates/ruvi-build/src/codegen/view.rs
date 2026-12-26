//! The rest of `ruvi::View`: virtual list windows and `<img>` sources.

use super::*;

impl Gen {
    /// Virtual lists in the tree.
    pub(super) fn windows(&self) -> usize {
        self.spans.iter().filter(|sp| sp.window.is_some()).count()
    }

    /// Whether one has rows that differ in height.
    pub(super) fn uneven(&self) -> bool {
        let mut all = self.spans.iter();
        all.any(|sp| sp.window.is_some_and(|w| w.1 <= 0.0))
    }

    /// `View::window` / `set_window`: which rows each virtual list shows.
    pub(super) fn window_fns(&mut self, ui: &Ui) {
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
            self.line(format!("            {k} => self.ruvi_win[{w}],"));
        }
        self.line("            _ => 0,");
        self.line("        }");
        self.line("    }");
        if self.uneven() {
            self.line("    fn rows(&self, list: usize) -> ::std::option::Option<&::ruvi::Rows> {");
            self.line("        match list {");
            for (k, sp) in self.spans.clone().into_iter().enumerate() {
                if let Some((w, _)) = sp.window.filter(|w| w.1 <= 0.0) {
                    self.line(format!("            {k} => self.ruvi_rows.get({w}),"));
                }
            }
            self.line("            _ => ::std::option::Option::None,");
            self.line("        }");
            self.line("    }");
        }
        self.line("    fn set_window(&mut self, list: usize, first: usize) -> bool {");
        self.line("        match list {");
        for (k, w, name) in &spans {
            self.line(format!("            {k} => {{"));
            self.line(format!(
                "                if self.ruvi_win[{w}] == first {{ return false; }}"
            ));
            self.line(format!("                self.ruvi_win[{w}] = first;"));
            self.line(format!("                self.ruvi_fill_{name}(true);"));
            for li in (0..ui.lists.len()).filter(|li| li != name) {
                let shown = self.spans.iter().any(|sp| sp.list == li);
                if shown && self.chain(li).contains(name) {
                    self.line(format!("                self.ruvi_fill_{li}(true);"));
                }
            }
            if ui.overlays.iter().any(|o| o.list.is_some()) {
                self.line("                self.ruvi_show_all();");
            }
            self.line("                self.ruvi_dirty = true;");
            self.line("                true");
            self.line("            }");
        }
        self.line("            _ => false,");
        self.line("        }");
        self.line("    }");
    }

    /// `View::effects`: what the window's `no-ripple` and `no-animation`
    /// leave.
    pub(super) fn effects_fn(&mut self, ui: &Ui) {
        let [ripple, animation] = &ui.no_effects;
        if (ripple, animation) == (&Expr::Bool(false), &Expr::Bool(false)) {
            return;
        }
        let ripple = self.code(ripple, At::Method);
        let animation = self.code(animation, At::Method);
        self.line("    fn effects(&self) -> ::ruvi::Effects {");
        self.line(format!(
            "        ::ruvi::Effects {{ ripple: !{ripple}, animation: !{animation} }}"
        ));
        self.line("    }");
    }

    /// `View::image`: what each `<img>` box shows.
    pub(super) fn image_fn(&mut self, ui: &Ui) {
        // A component can hand on what its slides show, also embedded ones.
        let embeds: String = (ui.embeds.iter().enumerate())
            .map(|(k, path)| {
                let path = path.display().to_string();
                format!("\"embedded:{k}\" => ::ruvi::ImageSrc::Bytes(include_bytes!({path:?})), ")
            })
            .collect();
        let boxes = ui.boxes.iter().enumerate().filter(|(_, b)| !b.copy);
        let imgs = boxes.filter_map(|(i, b)| {
            let value = match &b.image.as_ref()?.src {
                ImgSrc::File(path) => format!(
                    "::ruvi::ImageSrc::Bytes(include_bytes!({:?}))",
                    path.display().to_string()
                ),
                ImgSrc::Expr(e) if !embeds.is_empty() => format!(
                    "{{ let src = ::std::string::ToString::to_string(&({})); match &*src {{ {embeds}_ => ::ruvi::ImageSrc::Path(::std::borrow::Cow::Owned(src)) }} }}",
                    self.in_row(i, e)
                ),
                ImgSrc::Expr(e) => format!(
                    "::ruvi::ImageSrc::Path(::std::borrow::Cow::Owned(::std::string::ToString::to_string(&({}))))",
                    self.in_row(i, e)
                ),
            };
            Some((i, value))
        });
        let imgs: Vec<_> = imgs.collect();
        self.by_box("image", "::ruvi::ImageSrc<'_>", imgs);
    }

    /// `View::aria`: what a screen reader is told about each box with a
    /// `role` or `aria-*`.
    pub(super) fn aria_fn(&mut self, ui: &Ui) {
        let boxes = ui.boxes.iter().enumerate();
        let all = boxes.filter(|(_, b)| !b.copy).filter_map(|(i, b)| {
            let a = b.aria.as_ref()?;
            let mut value = String::from("::ruvi::Aria { ");
            if let Some(role) = a.role {
                value += &format!("role: ::std::option::Option::Some(::ruvi::Role::{role}), ");
            }
            for (field, ty, e) in &a.fields {
                let code = self.in_row(i, e);
                let code = match ty {
                    VarType::String => format!("::std::string::ToString::to_string(&({code}))"),
                    _ => code,
                };
                value += &format!("{field}: ::std::option::Option::Some({code}), ");
            }
            Some((i, value + "..::std::default::Default::default() }"))
        });
        let all: Vec<_> = all.collect();
        self.by_box("aria", "::ruvi::Aria", all);
    }

    /// `e`, for box `i`: in a list, about its row's item.
    fn in_row(&self, i: usize, e: &Expr) -> String {
        let list = self.list_of_box(i);
        let prev = self.cur_list.replace(list);
        let code = self.code(e, At::Method);
        self.cur_list.set(prev);
        code
    }

    /// A method of `View` that gives a value for some boxes: `values` has the
    /// code for each, which for one in a list row can use that row's item.
    fn by_box(&mut self, name: &str, ty: &str, values: Vec<(usize, String)>) {
        if values.is_empty() {
            return;
        }
        self.line(format!(
            "    fn {name}(&self, index: usize) -> ::std::option::Option<{ty}> {{"
        ));
        self.line("        #[allow(unused_variables)]");
        self.line("        let (home, item) = META.home(index);");
        let mut popups: Vec<usize> = values
            .iter()
            .filter_map(|(i, _)| self.popup_of(*i, false))
            .collect();
        popups.sort_unstable();
        popups.dedup();
        let in_rows = |(i, _): &(usize, String)| self.innermost(*i, false).is_some();
        if !popups.is_empty() || values.iter().any(in_rows) {
            // What the row shows, in a virtual list.
            self.line("        let item = item.map(|(list, n)| META.row(self, list, n));");
        }
        if !popups.is_empty() {
            // In an overlay of a row, that row counts too. The innermost has
            // the row of those around it.
            let mut code = String::new();
            for p in popups.into_iter().rev() {
                let (a, b) = self.popups[p].boxes;
                code += &format!("if ({a}..{b}).contains(&home) {{ let (n, of) = item.map_or((0, 1), |n| (n, META.home(index).1.map_or(1, |(l, _)| META.rows_in(l)))); self.ruvi_open[{p}].map(|row| row * of + n) }} else ");
            }
            self.line(format!("        let item = {code}{{ item }};"));
        }
        self.line("        match home {");
        for (i, value) in values {
            let Some(l) = self.list_of_box(i) else {
                self.line(format!(
                    "            {i} => ::std::option::Option::Some({value}),"
                ));
                continue;
            };
            let around = self.cur_list.replace(Some(l));
            let (names, each) = self.rows_from(l, "item");
            let items = self.items_try(l, false);
            self.cur_list.set(around);
            self.line(format!("            {i} => {{"));
            self.line("                let item = item?;");
            self.line(format!("                let {names} = {each};"));
            self.line(format!("                {items}"));
            self.line(format!(
                "                ::std::option::Option::Some({value})"
            ));
            self.line("            }");
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        }");
        self.line("    }");
    }
}
