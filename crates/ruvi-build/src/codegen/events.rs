//! Input: text fields and the keyboard, `@click` and `@drag` handlers, and
//! what their steps run.

use super::*;

impl Gen {
    /// `ruvi_editing`: the focused input's text and selection. A newly
    /// focused input gets its caret at the end.
    pub(super) fn editing_fn(&mut self, ui: &Ui) {
        if ui.inputs.is_empty() {
            return;
        }
        self.line("");
        self.line("    fn ruvi_editing(&mut self) -> ::std::option::Option<::ruvi::Editing<'_>> {");
        self.line("        #[allow(unused_variables)]");
        self.line("        let (f, row) = self.ruvi_focus?;");
        let masks = ui.inputs.iter().any(|i| i.mask.is_some());
        let mask = if masks { ", mask" } else { "" };
        self.line(format!(
            "        let (text, max, multiline, readonly, digits, label, id{mask}) = match f {{"
        ));
        for (k, i) in ui.inputs.iter().enumerate() {
            let around = self.cur_list.replace(i.list);
            let row = i.list.map_or(String::new(), |l| self.row_lets(l));
            let (mut before, text) = match &i.target {
                Some(t) => (String::new(), self.text_of(t)),
                None => {
                    let item = i.list.map_or(String::new(), |l| self.items_try(l, true));
                    let value = self.code(&i.value, At::Method);
                    (
                        format!("{item}let now = ::std::string::ToString::to_string(&{value}); if self.ruvi_typed != now {{ self.ruvi_typed = now; }} "),
                        "&mut self.ruvi_typed".into(),
                    )
                }
            };
            let of_mask = i.mask.iter();
            let mut of_mask = of_mask.flat_map(|m| [&m.mask, &m.fill, &m.reverse, &m.unmasked]);
            let fixed = i.readonly.is_const() && of_mask.all(Expr::is_const);
            if let (Some(l), true, false) = (i.list, i.target.is_some(), fixed) {
                before += &self.items_try(l, true);
            }
            let readonly = match &i.readonly {
                Expr::Bool(on) => on.to_string(),
                e => {
                    let _ = write!(before, "let readonly = {}; ", self.code(e, At::Method));
                    "readonly".into()
                }
            };
            let shape = match &i.mask {
                None if masks => ", ::std::option::Option::None".to_string(),
                None => String::new(),
                Some(m) => {
                    let [mask, fill, reverse, unmasked] =
                        [&m.mask, &m.fill, &m.reverse, &m.unmasked]
                            .map(|e| self.code(e, At::Method));
                    let _ = write!(before, "let mask = ::ruvi::mask::__shape(&{mask}, &{fill}, {reverse}, {unmasked}); ");
                    ", mask".into()
                }
            };
            self.cur_list.set(around);
            self.line(format!(
                "            {k} => {{ {row}{before}({text}, {}, {}, {readonly}, {}, {}, {:?}{shape}) }}",
                i.max,
                i.multiline,
                i.digits,
                self.label_of(i),
                i.id
            ));
        }
        self.line("            _ => return ::std::option::Option::None,");
        self.line("        };");
        let listed: Vec<String> = (0..ui.inputs.len())
            .filter(|&k| ui.inputs[k].list.is_some())
            .map(|k| k.to_string())
            .collect();
        self.line(match listed.is_empty() {
            true => "        let item = ::std::option::Option::None;".to_string(),
            false => format!(
                "        let item = if matches!(f, {}) {{ ::std::option::Option::Some(row) }} else {{ ::std::option::Option::None }};",
                listed.join(" | ")
            ),
        });
        self.line("        let new = self.ruvi_sel_of != self.ruvi_focus;");
        self.line("        if new {");
        self.line("            self.ruvi_sel_of = self.ruvi_focus;");
        self.line("        }");
        let mask = if masks {
            "mask"
        } else {
            "mask: ::std::option::Option::None"
        };
        self.line(format!("        let mut editing = ::ruvi::Editing {{ text, sel: &mut self.ruvi_sel, max, multiline, readonly, digits, label, id, item, {mask} }};"));
        self.line("        editing.__clamp(new);");
        self.line("        ::std::option::Option::Some(editing)");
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
            self.line("    fn ruvi_follow(&mut self) {");
            self.line("        let _ = self.ruvi_editing();");
            self.line("        match self.ruvi_focus {");
            for (n, (k, path)) in carets.iter().enumerate() {
                self.line(format!(
                    "            ::std::option::Option::Some(({k}, _)) => {{"
                ));
                self.line(format!(
                    "                if self.{path} != self.ruvi_carets[{n}] {{"
                ));
                self.line(format!("                    self.ruvi_sel = self.{path};"));
                self.line("                    let _ = self.ruvi_editing();");
                self.line("                }");
                self.line(format!("                self.{path} = self.ruvi_sel;"));
                self.line(format!(
                    "                self.ruvi_carets[{n}] = self.ruvi_sel;"
                ));
                self.line("            }");
            }
            self.line("            _ => {}");
            self.line("        }");
            self.line("    }");
            self.line("");
        }
        self.line("    /// Runs the focused input's @change.");
        self.line("    fn ruvi_changed(&mut self) {");
        if !carets.is_empty() {
            self.line("        self.ruvi_follow();");
        }
        self.line(
            "        let ::std::option::Option::Some((f, row)) = self.ruvi_focus else { return };",
        );
        self.line("        #[allow(unused_variables)]");
        self.line("        let item = ::std::option::Option::Some(row);");
        self.line("        match f {");
        for (k, i) in ui.inputs.iter().enumerate() {
            let mut run = String::new();
            if !i.updates.is_empty() {
                run += match &i.target {
                    Some(_) => "let ::std::option::Option::Some(now) = self.ruvi_editing().map(|e| e.text.clone()) else { return }; ",
                    None => "let now = self.ruvi_typed.clone(); ",
                };
            }
            for (n, a) in &i.updates {
                let _ = write!(
                    run,
                    "{{ #[allow(unused_variables)] let ev{n} = now.clone(); {} }} ",
                    self.with_item(a)
                );
            }
            match &i.change {
                Some(_) if i.late().is_some() => {
                    run += "self.ruvi_late = ::std::option::Option::Some((f, row)); self.ruvi_again = true;";
                }
                Some(a) => run += &self.with_item(a),
                None => {}
            }
            if !run.is_empty() {
                self.line(format!("            {k} => {{ {run} }}"));
            }
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
        self.tell_fn(ui);
        self.late_fn(ui);
        let trims: Vec<String> = (0..ui.inputs.len())
            .filter(|&k| ui.inputs[k].trim)
            .map(|k| k.to_string())
            .collect();
        if trims.is_empty() {
            return;
        }
        self.line("");
        self.line("    /// `v-model.trim`: takes the spaces around the text in box `f` away.");
        self.line("    fn ruvi_trim(&mut self, f: (usize, usize)) {");
        self.line(format!(
            "        if !matches!(f.0, {}) {{ return; }}",
            trims.join(" | ")
        ));
        self.line("        let now = self.ruvi_focus.replace(f);");
        self.line("        let trimmed = self.ruvi_editing().is_some_and(|e| {");
        self.line("            let t = e.text.trim().to_string();");
        self.line("            let trimmed = t.len() != e.text.len();");
        self.line("            *e.text = t;");
        self.line("            trimmed");
        self.line("        });");
        self.line("        if trimmed { self.ruvi_changed(); }");
        self.line("        self.ruvi_focus = now;");
        self.line("    }");
    }

    /// `ruvi_now`: runs the `@change` that waits for the typing to stop.
    fn late_fn(&mut self, ui: &Ui) {
        if !ui.debounces() {
            return;
        }
        self.line("");
        self.line("    /// Runs the @change that is waiting, if one is.");
        self.line("    fn ruvi_now(&mut self) {");
        self.line("        let ::std::option::Option::Some((f, row)) = self.ruvi_late.take() else { return };");
        self.line("        #[allow(unused_variables)]");
        self.line("        let item = ::std::option::Option::Some(row);");
        self.line("        match f {");
        for (k, i) in ui.inputs.iter().enumerate() {
            if let Some(a) = i.late() {
                let run = self.with_item(a);
                self.line(format!("            {k} => {{ {run} }}"));
            }
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
    }

    /// `View::late`: how long the `@change` waits, and that it is time.
    pub(super) fn late(&mut self, ui: &Ui) {
        if !ui.debounces() {
            return;
        }
        self.line("    fn late(&mut self, now: bool) -> ::std::option::Option<(f32, bool)> {");
        self.line("        if now { self.ruvi_now(); }");
        self.line("        let wait = match self.ruvi_late?.0 {");
        for (k, i) in ui.inputs.iter().enumerate() {
            if i.late().is_some() {
                self.line(format!("            {k} => {:?},", i.debounce / 1000.0));
            }
        }
        self.line("            _ => return ::std::option::Option::None,");
        self.line("        };");
        self.line(
            "        ::std::option::Option::Some((wait, ::std::mem::take(&mut self.ruvi_again)))",
        );
        self.line("    }");
    }

    /// `ruvi_tell`: runs the `@blur` of the text box that had the keyboard
    /// and the `@focus` of the one that has it now, once each.
    fn tell_fn(&mut self, ui: &Ui) {
        if !ui.tells() {
            return;
        }
        self.line("");
        self.line(
            "    /// Runs the @blur and @focus of the text boxes the keyboard moved between.",
        );
        self.line("    fn ruvi_tell(&mut self, now: ::std::option::Option<(usize, usize)>) {");
        self.line("        if self.ruvi_told == now { return; }");
        self.line("        let was = ::std::mem::replace(&mut self.ruvi_told, now);");
        for (from, of) in [("was", 0), ("now", 1)] {
            self.line(format!(
                "        if let ::std::option::Option::Some((f, row)) = {from} {{"
            ));
            self.line("            #[allow(unused_variables)]");
            self.line("            let item = ::std::option::Option::Some(row);");
            self.line("            match f {");
            for (k, i) in ui.inputs.iter().enumerate() {
                if let Some(a) = [&i.blur, &i.focus][of] {
                    let run = self.with_item(a);
                    self.line(format!("                {k} => {{ {run} }}"));
                }
            }
            self.line("                _ => {}");
            self.line("            }");
            self.line("        }");
        }
        self.line("    }");
    }

    /// `focus` / `focused_input`, for apps that move the keyboard themselves.
    pub(super) fn focus_api(&mut self, ui: &Ui) {
        if ui.inputs.is_empty() {
            return;
        }
        self.line("");
        self.line("    /// Gives the keyboard to the text box editing `path`, `store.field` or in");
        self.line("    /// a list's third row `store.list[2].field`, or to none.");
        self.line("    pub fn focus(&mut self, path: ::std::option::Option<&str>) {");
        self.line("        let (path, rows) = ::ruvi::__rows_in(path.unwrap_or_default());");
        self.line("        #[allow(unused_variables)]");
        self.line("        let row = |k: usize| rows.get(k).copied().unwrap_or(0);");
        self.line("        self.ruvi_focus = match &*path {");
        for (k, i) in ui.inputs.iter().enumerate() {
            let row = self.row_named(ui, i);
            self.line(format!(
                "            {:?} => ::std::option::Option::Some(({k}, {row})),",
                i.path
            ));
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        };");
        self.line("    }");
        self.line("");
        self.line("    /// The path of the text box that has the keyboard: in a list,");
        self.line("    /// `store.list[].field`, whichever row it is in.");
        self.line("    pub fn focused_input(&self) -> ::std::option::Option<&'static str> {");
        let paths: Vec<String> = ui.inputs.iter().map(|i| format!("{:?}", i.path)).collect();
        self.line(format!(
            "        self.ruvi_focus.map(|f| [{}][f.0])",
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
        self.line("    fn key(&mut self, key: &::ruvi::KeyPress) -> bool {");
        self.line("        use ::ruvi::NamedKey;");
        if !closing.is_empty() {
            // Esc closes the top open overlay.
            self.line("        if key.is(NamedKey::Escape) {");
            for o in closing.iter().rev() {
                let show = self.overlay_open(ui, o, At::Method);
                let run = self.run_close(ui, o, o.close.as_ref().expect("filtered"));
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
            "        let ::std::option::Option::Some((f, row)) = self.ruvi_focus else { return false };",
        );
        self.line("        if key.is(NamedKey::Escape) {");
        self.line("            self.ruvi_focus = ::std::option::Option::None;");
        self.line("            return true;");
        self.line("        }");
        self.line("        if key.is(NamedKey::Tab) && !key.ctrl() && !key.alt() {");
        self.line(format!("            self.ruvi_focus = ::std::option::Option::Some((if key.shift() {{ (f + {n} - 1) % {n} }} else {{ (f + 1) % {n} }}, 0));"));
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
        if ui.inputs.iter().any(|i| i.trim) {
            self.line("            self.ruvi_trim((f, row));");
        }
        if ui.debounces() {
            self.line("            self.ruvi_now();");
        }
        self.line("            #[allow(unused_variables)]");
        self.line("            let item = ::std::option::Option::Some(row);");
        self.line("            match f {");
        for (k, i) in ui.inputs.iter().enumerate() {
            if let Some(a) = &i.submit {
                self.line(format!(
                    "                {k} => {{ {} }}",
                    self.with_item(a)
                ));
            }
        }
        self.line("                _ => {}");
        self.line("            }");
        self.line("            return true;");
        self.line("        }");
        self.line("        let Some(mut e) = self.ruvi_editing() else { return false };");
        self.line("        match e.key(key) {");
        self.line("            ::ruvi::edit::Outcome::Ignored => false,");
        self.line("            ::ruvi::edit::Outcome::Moved => true,");
        self.line("            ::ruvi::edit::Outcome::Changed => {");
        self.line("                self.ruvi_changed();");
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
        self.line("    #[allow(unused_braces, unused_parens)]\n    fn drag(&mut self, id: &str, ev: ::ruvi::Drag, item: ::std::option::Option<usize>) -> bool {");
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
            self.line("        let had = self.ruvi_focus.take();");
        }
        // The buttons in a text box, which leave it the keyboard.
        let mut inside: Vec<(String, usize)> = Vec::new();
        for (field, (k, _)) in ui.boxes.iter().filter_map(|b| Some((b, b.input.as_ref()?))) {
            let (from, to) = field.subtree.0;
            let within = ui.boxes.iter().take(to).skip(from);
            for b in within.filter(|b| b.input.is_none() && b.action.is_some()) {
                inside.extend(b.click_id().map(|id| (id, *k)));
            }
        }
        inside.sort();
        inside.dedup();
        let trims = ui.inputs.iter().any(|i| i.trim);
        if trims || ui.tells() || ui.debounces() {
            let ids = ui.inputs.iter().enumerate();
            let ids = ids.map(|(k, i)| format!("({k}, {:?})", i.id));
            let kept = inside.iter().map(|(id, k)| format!("({k}, {id:?})"));
            let ids: Vec<String> = ids.chain(kept).collect();
            self.line("        // Leaving a text box: before anything reads it.");
            self.line(format!(
                "        if let ::std::option::Option::Some(f) = had.filter(|f| ![{}].contains(&(f.0, id))) {{",
                ids.join(", ")
            ));
            self.line(match trims {
                true => "            self.ruvi_trim(f);",
                false => "            let _ = f;",
            });
            if ui.debounces() {
                self.line("            self.ruvi_now();");
            }
            if ui.tells() {
                self.line("            self.ruvi_tell(::std::option::Option::None);");
            }
            self.line("        }");
        }
        let tell = match ui.tells() {
            true => "self.ruvi_tell(self.ruvi_focus); ",
            false => "",
        };
        self.line("        match id {");
        let mut seen = std::collections::HashSet::new();
        for (k, i) in ui.inputs.iter().enumerate() {
            self.line(format!(
                "            {:?} => {{ self.ruvi_focus = ::std::option::Option::Some(({k}, item.unwrap_or(0))); if had != self.ruvi_focus {{ self.ruvi_sel_of = ::std::option::Option::None; }} {tell}true }}",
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
            let run = self.with_item(a);
            let Some((_, k)) = inside.iter().find(|(i, _)| *i == id) else {
                self.line(format!("            {id:?} => {{ {run} true }}"));
                continue;
            };
            let row = match ui.inputs[*k].list {
                Some(_) => "item.unwrap_or(0)",
                None => "0",
            };
            self.line(format!("            {id:?} => {{"));
            self.line(format!(
                "                self.ruvi_focus = had.filter(|f| *f == ({k}, {row}));"
            ));
            self.line("                let was = self.ruvi_editing().map(|e| e.text.clone());");
            self.line(format!("                {run}"));
            self.line("                // The caret goes to the end of another text.");
            self.line("                if self.ruvi_editing().map(|e| e.text.clone()) != was { self.ruvi_sel_of = ::std::option::Option::None; }");
            self.line("                true");
            self.line("            }");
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
        let watches: Vec<_> = first().flat_map(|b| b.watches.clone()).collect();
        if !watches.is_empty() {
            self.line("    #[allow(unused_braces, unused_parens, unused_variables)]");
            self.line("    fn notice(&mut self, id: &str, ev: &::ruvi::Notice, item: ::std::option::Option<usize>) -> bool {");
            self.line("        match id {");
            for (what, id, a) in &watches {
                let files = match a.steps.iter().any(|s| s.uses_payload(DROPPED)) {
                    true => format!("let ev{DROPPED} = ::ruvi::__dropped(); "),
                    false => String::new(),
                };
                let run = self.with_item(a);
                // As with `@drag`, only one that asks for it hears of the end.
                let end = match what.starts_with("Pan") && !run.contains("ev.end") {
                    true => "if ev.end { return true; } ",
                    false => "",
                };
                self.line(format!(
                    "            {id:?} => {{ {files}{end}{run} true }}"
                ));
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        if ui.at_caret() {
            self.line("    fn set_caret(&mut self, at: [f32; 4]) -> bool {");
            self.line("        ::std::mem::replace(&mut self.ruvi_caret, at) != at");
            self.line("    }");
        }
        if !ui.inputs.is_empty() {
            self.line("    fn focus_on(&mut self, path: &str) {");
            self.line("        self.focus(::std::option::Option::Some(path));");
            self.line("    }");
        }
        if ui.at_pointer() {
            self.line("    fn set_pointer(&mut self, at: [f32; 2]) {");
            self.line("        self.ruvi_pointer = at;");
            self.line("    }");
        }
        let closes = |o: &Overlay| {
            o.timeout > 0.0 || o.timeout_by.is_some() || o.submenu || o.swipe.is_some()
        };
        if ui.overlays.iter().any(closes) {
            self.line("    #[allow(unused_braces, unused_parens)]");
            self.line("    fn close(&mut self, layer: usize) -> bool {");
            self.line("        match layer {");
            for (k, o) in ui.overlays.iter().enumerate() {
                let Some(close) = o.close.as_ref().filter(|_| closes(o)) else {
                    continue;
                };
                self.line(format!(
                    "            {k} => {{ {} true }}",
                    self.run_close(ui, o, close)
                ));
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        if ui.overlays.iter().any(|o| o.timeout_by.is_some()) {
            self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
            self.line("    fn timeout(&self, layer: usize) -> [f32; 2] {");
            self.line("        match layer {");
            for (k, o) in ui.overlays.iter().enumerate() {
                let Some((seconds, again)) = &o.timeout_by else {
                    continue;
                };
                let around = self.cur_list.replace(o.list);
                let (row, end) = match o.list {
                    Some(_) => (self.in_open_row(k), " } } [0.0; 2]"),
                    None => (String::new(), ""),
                };
                let (a, b) = (self.code(seconds, At::Method), self.code(again, At::Method));
                self.cur_list.set(around);
                let both = match o.list {
                    Some(_) => format!("return [{a}, {b}];"),
                    None => format!("[{a}, {b}]"),
                };
                self.line(format!("            {k} => {{ {row}{both}{end} }}"));
            }
            self.line("            _ => [0.0; 2],");
            self.line("        }");
            self.line("    }");
        }
        self.slides(ui);
        if ui.overlays.iter().any(|o| o.pinned.is_some()) {
            self.line("    #[allow(unused_parens)]");
            self.line("    fn pinned(&self, layer: usize) -> bool {");
            self.line("        match layer {");
            for (k, o) in ui.overlays.iter().enumerate() {
                if let Some(e) = &o.pinned {
                    let code = self.code(e, At::Method);
                    self.line(format!("            {k} => {code},"));
                }
            }
            self.line("            _ => false,");
            self.line("        }");
            self.line("    }");
        }
        if ui
            .overlays
            .iter()
            .any(|o| o.turned.iter().any(Option::is_some))
        {
            self.line("    #[allow(unused_braces, unused_parens, unused_variables)]");
            self.line("    fn turned(&mut self, layer: usize, open: bool, item: ::std::option::Option<usize>) {");
            self.line("        match (layer, open) {");
            for (k, o) in ui.overlays.iter().enumerate() {
                for (a, open) in o.turned.iter().zip([true, false]) {
                    if let Some(a) = a {
                        let run = self.with_item(a);
                        self.line(format!("            ({k}, {open}) => {run}"));
                    }
                }
            }
            self.line("            _ => {}");
            self.line("        }");
            self.line("    }");
        }
        if ui.any_off() {
            self.line("    fn off(&self) -> &[bool] {");
            self.line("        &self.ruvi_off");
            self.line("    }");
        }
    }

    /// `View::slides` and `pull`, for `swipe` and `swipe-open`.
    fn slides(&mut self, ui: &Ui) {
        let all = || ui.overlays.iter().enumerate();
        if all().all(|(_, o)| o.swipe.is_none() && o.pull.is_none()) {
            return;
        }
        self.line("    #[allow(clippy::all, unused_variables, unused_parens)]");
        self.line("    fn slides(&self, layer: usize, open: bool) -> bool {");
        self.line("        match (layer, open) {");
        for (k, o) in all() {
            if let Some(e) = &o.swipe {
                let around = self.cur_list.replace(o.list);
                let row = o.list.map(|_| self.in_open_row(k));
                let code = self.code(e, At::Method);
                self.cur_list.set(around);
                let run = match row {
                    Some(row) => format!("{row}return {code}; }} }} false"),
                    None => code,
                };
                self.line(format!("            ({k}, true) => {{ {run} }}"));
            }
            if let Some(p) = &o.pull {
                // As if it were open: then it would show.
                let show = o.show.as_ref().map_or(Expr::Bool(true), |e| {
                    e.swap(&p.open, &Expr::Bool(true)).simplify()
                });
                let (open, allowed) = (
                    self.code(&p.open, At::Method),
                    self.code(&p.allowed, At::Method),
                );
                let mut code = format!("!{open} && {allowed} && {}", self.code(&show, At::Method));
                if let Some(around) = ui.overlay_around(o) {
                    code += &format!(" && ({})", self.overlay_open(ui, around, At::Method));
                }
                self.line(format!("            ({k}, false) => {{ {code} }}"));
            }
        }
        self.line("            _ => false,");
        self.line("        }");
        self.line("    }");
        if all().all(|(_, o)| o.pull.is_none()) {
            return;
        }
        self.line("    #[allow(unused_braces, unused_parens)]");
        self.line("    fn pull(&mut self, layer: usize) {");
        self.line("        match layer {");
        for (k, o) in all() {
            if let Some(p) = &o.pull {
                let run = self.run(&p.action);
                self.line(format!("            {k} => {run}"));
            }
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
    }

    /// `run`, given the row `item` from the runtime: `i`, and in a nested
    /// list `i0` and so on, when the action uses them.
    pub(super) fn with_item(&self, a: &Action) -> String {
        if !a.uses_index() {
            return self.run(a);
        }
        let run = self.run(a);
        let Some(l) = a.list else {
            return format!("if let Some(i) = item {run}");
        };
        let around = self.cur_list.replace(Some(l));
        let (names, each) = self.rows_from(l, "item");
        self.cur_list.set(around);
        match names.starts_with('(') {
            true => format!(
                "#[allow(unused_variables)] if let Some({names}) = item.map(|item| {each}) {run}"
            ),
            false => format!("if let Some(i) = item {run}"),
        }
    }

    /// What closes overlay `o`: for one in a list's rows, in the row it shows.
    fn run_close(&self, ui: &Ui, o: &Overlay, close: &Action) -> String {
        if o.list.is_none() || !close.uses_index() {
            return self.run(close);
        }
        let k = ui.overlays.iter().position(|p| p.backdrop == o.backdrop);
        let k = k.expect("one of them");
        // One in a menu that is closed already: in the row that was shown.
        let last = match o.submenu {
            true => format!(".or(self.ruvi_last[{k}])"),
            false => String::new(),
        };
        format!(
            "{{ let item = self.ruvi_open[{k}]{last}; {} }}",
            self.with_item(close)
        )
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
        // Where the steps under a condition end.
        let mut ends: Vec<(usize, usize)> = Vec::new();
        // The list of the item that step `s` changes, if one from `next` on
        // reads the item: that is as it is now.
        let again = |s: &Step, next: usize| match s {
            Step::Set { target, .. } => match target.sym {
                Sym::Item { list, .. } => {
                    let mut after = a.steps[next..].iter();
                    after.any(Step::reads_item).then_some(list)
                }
                _ => None,
            },
            _ => None,
        };
        for (k, step) in a.steps.iter().enumerate() {
            while let Some((start, _)) = ends.pop_if(|(_, end)| *end == k) {
                out.push_str("} ");
                let list = a.steps[start..k].iter().find_map(|s| again(s, k));
                if let Some(l) = list {
                    out.push_str(&self.item_again(l, !ends.is_empty()));
                    out.push(' ');
                }
            }
            match step {
                Step::When(e, n) => {
                    let _ = write!(out, "if {} {{", self.code(e, At::Method));
                    ends.push((k, k + 1 + n));
                }
                Step::PassIf(e) => {
                    let _ = write!(out, "if {} {{ return false; }}", self.code(e, At::Method));
                }
                Step::Wait(e) => {
                    let _ = write!(
                        out,
                        "if ev.asks {{ ::ruvi::__wait(&{}); return true; }}",
                        self.code(e, At::Method)
                    );
                }
                Step::Call(c) => out.push_str(&self.call(c, "self")),
                Step::Form(f) => out.push_str(&self.ask_form(f)),
                Step::Follow(e) => {
                    let _ = write!(out, "::ruvi::__follow(&{});", self.code(e, At::Method));
                }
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
                Step::LetItem(n, from) => {
                    let _ = match from {
                        ItemFrom::Row(l) => write!(out, "let ev{n} = {}.clone();", self.item(*l)),
                        ItemFrom::Payload(p) => write!(out, "let ev{n} = ev{p}.clone();"),
                    };
                }
                // `open = locked && open` with `locked` a fixed true.
                Step::Set { target, op, value }
                    if op == "=" && *value == Expr::Ref(target.sym.clone()) => {}
                Step::Set { target, op, value } => {
                    out.push_str(&self.set(target, op, value));
                    if let Some(l) = again(step, k + 1) {
                        out.push(' ');
                        out.push_str(&self.item_again(l, !ends.is_empty()));
                    }
                }
            }
            out.push(' ');
        }
        for _ in ends {
            out.push_str("} ");
        }
        out.push('}');
        if a.steps.len() == 1 {
            out = out[2..out.len() - 2].to_string(); // the step's own block
        }
        if let [Step::Call(c)] = a.steps.as_slice() {
            return self.call(c, "self"); // checks the index itself
        }
        let Some(l) = a.list.filter(|_| a.uses_index()) else {
            return out;
        };
        let items = match a.uses_item() {
            true => self.items_let(l),
            false => String::new(),
        };
        format!("{{ if {} {{ {items}{out} }} }}", self.has_rows(l))
    }

    /// `field = value` and the like, as a block.
    fn set(&self, target: &Target, op: &str, value: &Expr) -> String {
        let (place, item) = match &target.sym {
            Sym::Var(v) => {
                let v = &self.vars[*v];
                let place = format!("self.{}.{}", self.store_at(v.store, At::Method), v.name);
                (place, None)
            }
            Sym::Item { list, field, .. } => (
                format!("x.{field}"),
                Some(self.item_in(*list, "self", "get_mut")),
            ),
            _ => unreachable!("a target is a field"),
        };
        let o = op.trim_end_matches('=');
        let change = |rhs: &str| match (target.ty, target.access) {
            (VarType::F32, Access::Num) if op == "=" => format!("{place} = ({rhs}) as _;"),
            (VarType::F32, Access::Num) => {
                format!("{place} = (({place} as f32) {o} ({rhs})) as _;")
            }
            (VarType::String, _) if target.editable && op == "+=" => {
                format!("{place}.push_str(&{rhs});")
            }
            (VarType::String, _) if !target.editable => {
                format!("{place} = ::std::convert::Into::into({rhs});")
            }
            _ => format!("{place} {op} {rhs};"),
        };
        let rhs = match target.ty {
            VarType::String if target.editable => format!(
                "::std::string::ToString::to_string(&{})",
                self.code(value, At::Method)
            ),
            VarType::String => match value.fold() {
                Some(Expr::Str(t)) => format!("{t:?}"),
                _ => unreachable!("checked when parsed"),
            },
            _ => self.code(value, At::Method),
        };
        match item {
            // Worked out first: it can read what is being changed.
            Some(item) => format!(
                "{{ let val = {rhs}; if let ::std::option::Option::Some(x) = {item} {{ {} }} }}",
                change("val")
            ),
            None if target.ty == VarType::String && target.editable => {
                format!("{{ let val = {rhs}; {} }}", change("val"))
            }
            None => format!("{{ {} }}", change(&rhs)),
        }
    }

    /// The item of list `l` once more, after a change; `inside` the block of
    /// a condition, the one around it stays.
    fn item_again(&self, l: usize, inside: bool) -> String {
        let (it, now) = (self.item(l), self.item_in(l, "self", "get"));
        match inside {
            true => {
                format!("let {it} = {now}.cloned().unwrap_or_else(|| {it}.clone()); let _ = &{it};")
            }
            false => format!("let {it} = {now}.cloned().unwrap_or({it});"),
        }
    }

    /// `i` (and `i0`, ...) from `row`, the row of list `l` a text box is in.
    fn row_lets(&self, l: usize) -> String {
        let (names, each) = self.rows_from(l, "row");
        format!("let {names} = {each}; ")
    }

    /// The text a box edits, in the row `i`.
    fn text_of(&self, t: &Target) -> String {
        match &t.sym {
            Sym::Item { list, field, .. } => {
                format!("&mut {}?.{field}", self.item_in(*list, "self", "get_mut"))
            }
            Sym::Var(v) => {
                let v = &self.vars[*v];
                match self.store_rows[v.store] {
                    None => format!("&mut self.{}.{}", self.stores[v.store], v.name),
                    Some((l, _)) => {
                        let (root, part) = match self.stores[v.store].split_once('.') {
                            Some((root, part)) => (root, format!("{part}.")),
                            None => (self.stores[v.store].as_str(), String::new()),
                        };
                        let row = self.row_of(l, At::Method);
                        format!("&mut self.{root}.get_mut({row})?.{part}{}", v.name)
                    }
                }
            }
            _ => unreachable!("a target is a field"),
        }
    }

    /// The label that shows a box's text: in a list, that of the row `i`,
    /// if a virtual list shows it now.
    fn label_of(&self, input: &Input) -> String {
        const NONE: &str = "::std::option::Option::None";
        let Some(l) = input.label else {
            return NONE.into();
        };
        let shows =
            |sp: &Span| Some(sp.list) == input.list && (sp.texts.0..sp.texts.1).contains(&l);
        // In an overlay of a row, while it shows this one.
        let popup = self.popup_of(l, true).map(|p| {
            let row = self.row_of(self.popups[p].list.expect("in a list"), At::Method);
            format!(".filter(|_| self.ruvi_open[{p}] == ::std::option::Option::Some({row}))")
        });
        let popup = popup.unwrap_or_default();
        let Some(k) = self.spans.iter().position(shows) else {
            return format!("::std::option::Option::Some({l}){popup}");
        };
        let spans = self.span_chain(k);
        // The outermost list, whose rows can be a window.
        let root = spans[0];
        let mut at = format!("{l} + r * {}", root.stride().1);
        for sp in &spans[1..] {
            let i = self.index(sp.list, At::Method);
            at += &format!(" + {i} * {}", sp.stride().1);
        }
        format!(
            "{}.checked_sub({}).filter(|r| *r < {}).map(|r| {at}){popup}",
            self.index(root.list, At::Method),
            root.first(),
            root.max
        )
    }

    /// The row of `rows` (the numbers written in a path) a box is in.
    fn row_named(&self, ui: &Ui, input: &Input) -> String {
        let Some(l) = input.list else {
            return "0".into();
        };
        // The lists that the path has a `[]` for.
        let (mut named, mut copies) = (Vec::new(), None);
        match input.target.as_ref().map(|t| &t.sym) {
            Some(Sym::Var(v)) => copies = ui.stores[ui.vars[*v].store].rows,
            Some(Sym::Item { list, .. }) => {
                let mut next = Some(*list);
                while let Some(l) = next {
                    named.push(l);
                    next = self.lists[l].parent;
                }
                let root = named[named.len() - 1];
                copies = ui.stores[self.lists[root].store].rows;
            }
            _ => named = self.chain(l),
        }
        let (mut out, mut k) = (String::from("0"), 0);
        for c in self.chain(l) {
            if copies.is_some_and(|(r, _)| r == c) {
                out = format!("row({k})");
                k += 1;
                continue;
            }
            let max = self.lists[c].max;
            let own = named.contains(&c);
            out = match (out.as_str(), own) {
                ("0", false) => out,
                ("0", true) => format!("row({k})"),
                (_, false) => format!("({out}) * {max}"),
                (_, true) => format!("({out}) * {max} + row({k})"),
            };
            k += usize::from(own);
        }
        out
    }
}
