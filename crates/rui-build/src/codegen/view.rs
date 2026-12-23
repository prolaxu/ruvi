//! The rest of `rui::View`: virtual list windows and `<img>` sources.

use super::*;

impl Gen {
    /// Virtual lists in the tree.
    pub(super) fn windows(&self) -> usize {
        self.spans.iter().filter(|sp| sp.window.is_some()).count()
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
            for (li, _) in ui
                .lists
                .iter()
                .enumerate()
                .filter(|(_, l)| l.parent == Some(*name))
            {
                if self.spans.iter().any(|sp| sp.list == li) {
                    self.line(format!("                self.rui_fill_{li}(true);"));
                }
            }
            self.line("                self.rui_dirty = true;");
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
        self.line("    fn effects(&self) -> ::rui::Effects {");
        self.line(format!(
            "        ::rui::Effects {{ ripple: !{ripple}, animation: !{animation} }}"
        ));
        self.line("    }");
    }

    /// `View::image`: what each `<img>` box shows.
    pub(super) fn image_fn(&mut self, ui: &Ui) {
        let boxes = ui.boxes.iter().enumerate();
        let imgs = boxes.filter_map(|(i, b)| {
            let value = match &b.image.as_ref()?.src {
                ImgSrc::File(path) => format!(
                    "::rui::ImageSrc::Bytes(include_bytes!({:?}))",
                    path.display().to_string()
                ),
                ImgSrc::Expr(e) => format!(
                    "::rui::ImageSrc::Path(::std::borrow::Cow::Owned(::std::string::ToString::to_string(&({}))))",
                    self.in_row(i, e)
                ),
            };
            Some((i, value))
        });
        let imgs: Vec<_> = imgs.collect();
        self.by_box("image", "::rui::ImageSrc<'_>", imgs);
    }

    /// `View::aria`: what a screen reader is told about each box with a
    /// `role` or `aria-*`.
    pub(super) fn aria_fn(&mut self, ui: &Ui) {
        let boxes = ui.boxes.iter().enumerate();
        let all = boxes.filter(|(_, b)| !b.copy).filter_map(|(i, b)| {
            let a = b.aria.as_ref()?;
            let mut value = String::from("::rui::Aria { ");
            if let Some(role) = a.role {
                value += &format!("role: ::std::option::Option::Some(::rui::Role::{role}), ");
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
        self.by_box("aria", "::rui::Aria", all);
    }

    /// `e`, for box `i`: in a list, about its row's item.
    fn in_row(&self, i: usize, e: &Expr) -> String {
        let list = self.innermost(i, false).map(|k| self.spans[k].list);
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
        self.line("        match index {");
        for (i, value) in values {
            let span = self.innermost(i, false).map(|k| self.spans[k]);
            match span {
                None => self.line(format!(
                    "            {i} => ::std::option::Option::Some({value}),"
                )),
                Some(sp) => {
                    let (first, stride) = (sp.boxes.0, sp.stride().0);
                    let def = self.lists[sp.list].clone();
                    let store = self.stores[def.store].clone();
                    let around = sp.parent.map(|p| self.spans[p]);
                    let from = match around.map_or(first, |o| o.boxes.0) {
                        0 => String::new(),
                        n => format!("i >= {n} && "),
                    };
                    match around {
                        None => {
                            self.line(format!(
                                "            i if {from}(i - {first}) % {stride} == {} && (i - {first}) / {stride} < {} => {{",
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
                                "            i if {from}(i - {of}) / {os} < {} && {{ let r = (i - {of}) % {os} + {of}; r >= {first} && (r - {first}) % {stride} == {} && (r - {first}) / {stride} < {} }} => {{",
                                o.max,
                                i - first,
                                sp.max
                            ));
                            self.line(format!(
                                "                let it0 = self.{store}.{}.get((i - {of}) / {os} + {})?;",
                                self.lists[o.list].name,
                                o.first()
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
}
