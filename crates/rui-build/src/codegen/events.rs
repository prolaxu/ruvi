//! Input: text fields and the keyboard, `@click` and `@drag` handlers, and
//! what their steps run.

use super::*;

impl Gen {
    /// `rui_editing`: the focused input's text and selection. A newly
    /// focused input gets its caret at the end.
    pub(super) fn editing_fn(&mut self, ui: &Ui) {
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
        let carets: Vec<(usize, &String)> = ui
            .inputs
            .iter()
            .enumerate()
            .filter_map(|(k, i)| Some((k, i.caret.as_ref()?)))
            .collect();
        if !carets.is_empty() {
            self.line("    /// The caret in the store follows the one on screen, or the other");
            self.line("    /// way round when the app moved it.");
            self.line("    fn rui_follow(&mut self) {");
            self.line("        let _ = self.rui_editing();");
            self.line("        match self.rui_focus {");
            for (n, (k, path)) in carets.iter().enumerate() {
                self.line(format!(
                    "            ::std::option::Option::Some({k}) => {{"
                ));
                self.line(format!(
                    "                if self.{path} != self.rui_carets[{n}] {{"
                ));
                self.line(format!("                    self.rui_sel = self.{path};"));
                self.line("                    let _ = self.rui_editing();");
                self.line("                }");
                self.line(format!("                self.{path} = self.rui_sel;"));
                self.line(format!(
                    "                self.rui_carets[{n}] = self.rui_sel;"
                ));
                self.line("            }");
            }
            self.line("            _ => {}");
            self.line("        }");
            self.line("    }");
            self.line("");
        }
        self.line("    /// Runs the focused input's @change.");
        self.line("    fn rui_changed(&mut self) {");
        if !carets.is_empty() {
            self.line("        self.rui_follow();");
        }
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
    pub(super) fn focus_api(&mut self, ui: &Ui) {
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
    pub(super) fn key(&mut self, ui: &Ui) {
        let mut closing: Vec<&Overlay> = ui.overlays.iter().filter(|o| o.close.is_some()).collect();
        // The topmost comes last, but a toast only after what waits for an answer.
        closing.sort_by_key(|o| !o.passive);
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
                let show = self.overlay_open(ui, o, At::Method);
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

    /// `@drag` dispatch: the dragged box's id to its handler, with the
    /// pointer at `ex`, `ey` (0 to 1 across the box); `start` when it was
    /// just pressed.
    pub(super) fn drag(&mut self, ui: &Ui) {
        let drags: Vec<(String, Action)> = ui
            .boxes
            .iter()
            .filter_map(|b| Some((b.click_id()?, b.drag.clone()?)))
            .collect();
        if drags.is_empty() {
            return;
        }
        self.line("    #[allow(unused_braces, unused_parens)]\n    fn drag(&mut self, id: &str, ev: ::rui::Drag, item: ::std::option::Option<usize>) -> bool {");
        self.line("        match id {");
        let mut seen = std::collections::HashSet::new();
        for (id, a) in drags {
            if !seen.insert(id.clone()) {
                continue;
            }
            let run = self.with_item(&a);
            // Only one that asks for it hears of the end.
            let end = match run.contains("ev.end") {
                true => "",
                false => "if ev.end { return true; } ",
            };
            self.line(format!("            {id:?} => {{ {end}{run} true }}"));
        }
        self.line("            _ => { let _ = item; false }");
        self.line("        }");
        self.line("    }");
    }

    /// `on-click` dispatch: the clicked id to its action.
    pub(super) fn action(&mut self, ui: &Ui) {
        self.line(
            "    #[allow(unused_braces, unused_parens)]\n    fn action(&mut self, id: &str, item: ::std::option::Option<usize>) -> bool {",
        );
        if !ui.inputs.is_empty() {
            self.line("        // A click anywhere but an input takes the keyboard away from it.");
            self.line("        let had = self.rui_focus.take();");
        }
        self.line("        match id {");
        let mut seen = std::collections::HashSet::new();
        for (k, i) in ui.inputs.iter().enumerate() {
            self.line(format!(
                "            {:?} => {{ self.rui_focus = ::std::option::Option::Some({k}); if had != self.rui_focus {{ self.rui_sel_of = ::std::option::Option::None; }} true }}",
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

    /// `@keydown` and `@contextmenu` dispatch, closing overlays by layer,
    /// and which boxes are disabled.
    pub(super) fn listeners(&mut self, ui: &Ui) {
        // The slots of a list share slot 0's id; the row tells them apart.
        let first = || ui.boxes.iter().filter(|b| !b.copy);
        let keys: Vec<_> = first().filter_map(|b| b.keys.clone()).collect();
        if !keys.is_empty() {
            self.line("    #[allow(unused_braces, unused_parens)]");
            self.line("    #[allow(unused_assignments)]");
            self.line("    fn keydown(&mut self, id: &str, key: &str, item: ::std::option::Option<usize>) -> bool {");
            self.line("        let _ = item;");
            self.line("        match (id, key) {");
            for (id, handlers) in &keys {
                for (key, a) in handlers {
                    let run = self.with_item(a);
                    self.line(match run.contains("used = ") {
                        true => format!(
                            "            ({id:?}, {key:?}) => {{ let mut used = true; {run} used }}"
                        ),
                        false => format!("            ({id:?}, {key:?}) => {{ {run} true }}"),
                    });
                }
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        let menus: Vec<_> = first().filter_map(|b| b.context.clone()).collect();
        if !menus.is_empty() {
            self.line("    #[allow(unused_braces, unused_parens)]");
            self.line(
                "    fn context(&mut self, id: &str, item: ::std::option::Option<usize>) -> bool {",
            );
            self.line("        let _ = item;");
            self.line("        match id {");
            for (id, a) in &menus {
                self.line(format!(
                    "            {id:?} => {{ {} true }}",
                    self.with_item(a)
                ));
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        if ui.at_caret() {
            self.line("    fn set_caret(&mut self, at: [f32; 4]) -> bool {");
            self.line("        ::std::mem::replace(&mut self.rui_caret, at) != at");
            self.line("    }");
        }
        if !ui.inputs.is_empty() {
            self.line("    fn focus_on(&mut self, path: &str) {");
            self.line("        self.focus(::std::option::Option::Some(path));");
            self.line("    }");
        }
        if ui.at_pointer() {
            self.line("    fn set_pointer(&mut self, at: [f32; 2]) {");
            self.line("        self.rui_pointer = at;");
            self.line("    }");
        }
        if ui.overlays.iter().any(|o| o.timeout > 0.0) {
            self.line("    #[allow(unused_braces, unused_parens)]");
            self.line("    fn close(&mut self, layer: usize) -> bool {");
            self.line("        match layer {");
            for (k, o) in ui.overlays.iter().enumerate() {
                let Some(close) = o.close.as_ref().filter(|_| o.timeout > 0.0) else {
                    continue;
                };
                self.line(format!("            {k} => {{ {} true }}", self.run(close)));
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        if ui.any_off() {
            self.line("    fn off(&self) -> &[bool] {");
            self.line("        &self.rui_off");
            self.line("    }");
        }
    }

    /// `run`, given the row `item` from the runtime: `i` (and in a nested
    /// list the outer row `i0`) when the action uses them.
    pub(super) fn with_item(&self, a: &Action) -> String {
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
    pub(super) fn run(&self, a: &Action) -> String {
        let prev = self.cur_list.replace(a.list);
        let out = self.run_steps(a);
        self.cur_list.set(prev);
        out
    }

    pub(super) fn run_steps(&self, a: &Action) -> String {
        let mut out = String::from("{ ");
        for step in &a.steps {
            match step {
                Step::Call(c) => out.push_str(&c.call_on("self", "i")),
                Step::Let(n, ty, e) => {
                    let code = self.code(e, At::Method);
                    // A number passed on as it is keeps its own type, so a
                    // large id isn't rounded to an f32.
                    let own = code
                        .strip_prefix('(')
                        .and_then(|c| c.strip_suffix(" as f32)"))
                        .filter(|_| matches!(e, Expr::Ref(_)));
                    let _ = match (own, ty) {
                        (Some(own), _) => write!(out, "let ev{n} = {own};"),
                        (_, VarType::String) => write!(
                            out,
                            "let ev{n} = ::std::string::ToString::to_string(&{code});"
                        ),
                        _ => write!(out, "let ev{n} = {code};"),
                    };
                }
                Step::StopIf(e) => {
                    let _ = write!(out, "if {} {{ return true; }}", self.code(e, At::Method));
                }
                // `open = locked && open` with `locked` a fixed true.
                Step::Set { var, op, value }
                    if op == "=" && *value == Expr::Ref(Sym::Var(*var)) => {}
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
}
