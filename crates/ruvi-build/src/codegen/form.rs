//! Forms, and the `rules` of the fields in them.

use super::*;

impl Gen {
    /// `ruvi_field`, `ruvi_rule`, `ruvi_checked` and `ruvi_form`.
    pub(super) fn forms(&mut self, ui: &Ui) {
        if !ui.checks.is_empty() {
            self.field_fn(ui);
            self.rule_fn(ui);
            self.checked_fn(ui);
        }
        if !ui.forms.is_empty() {
            self.form_fn(ui);
        }
    }

    /// `i` (and `i0`, ...) and the items of row `row` of `list`, in a function
    /// that returns an `Option`.
    fn row_try(&self, list: Option<usize>) -> String {
        let Some(l) = list else {
            return String::new();
        };
        let (names, each) = self.rows_from(l, "row");
        format!("let {names} = {each}; {}", self.items_try(l, false))
    }

    /// The box of a field's control, if the field shows and isn't disabled.
    fn field_fn(&mut self, ui: &Ui) {
        self.line("");
        self.line("    /// The control of the field with these rules, if it is in use.");
        self.line("    #[allow(unused_variables)]");
        self.line(
            "    fn ruvi_field(&self, check: usize, row: usize) -> ::std::option::Option<usize> {",
        );
        self.line("        let at = match check {");
        for (k, c) in ui.checks.iter().enumerate() {
            let around = self.cur_list.replace(c.list);
            let rows = self.row_try(c.list);
            let disable = match &c.disable {
                Expr::Bool(false) => String::new(),
                e => format!(
                    "if {} {{ return ::std::option::Option::None; }} ",
                    self.code(e, At::Method)
                ),
            };
            let boxes = ui.boxes.iter().enumerate();
            let boxes = boxes.filter(|(_, b)| !b.copy && b.check == Some(k));
            let each: Vec<String> = boxes.map(|(b, _)| self.box_here(b, c.list)).collect();
            self.cur_list.set(around);
            self.line(format!(
                "            {k} => {{ {rows}{disable}[{}].into_iter().flatten().find(|b: &usize| self.ruvi_boxes[*b].rect[2] > 0.0) }}",
                each.join(", ")
            ));
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        };");
        self.line("        at");
        self.line("    }");
    }

    /// Box `b`, which is numbered as in the first row, in the current row of
    /// `list`: an `Option`, as an overlay in rows shows only one of them.
    fn box_here(&self, b: usize, list: Option<usize>) -> String {
        let mut at = b.to_string();
        if let Some(k) = self.innermost(b, false) {
            for sp in self.span_chain(k) {
                // Of a list in the field itself, the first row.
                let around = list.is_some_and(|l| self.chain(l).contains(&sp.list));
                if around {
                    let i = self.index(sp.list, At::Method);
                    at += &format!(" + {i} * {}", sp.stride().0);
                }
            }
        }
        match self.popup_of(b, false) {
            None => format!("::std::option::Option::Some({at})"),
            Some(p) => {
                let row = self.row_of(self.popups[p].list.expect("in a list"), At::Method);
                format!(
                    "(self.ruvi_open[{p}] == ::std::option::Option::Some({row})).then_some({at})"
                )
            }
        }
    }

    /// What is wrong with a field.
    fn rule_fn(&mut self, ui: &Ui) {
        self.line("");
        self.line("    /// What the first of its rules that isn't kept says.");
        self.line("    #[allow(unused_variables)]");
        self.line("    fn ruvi_rule(&self, check: usize, row: usize) -> ::std::option::Option<::std::string::String> {");
        self.line("        match check {");
        for (k, c) in ui.checks.iter().enumerate() {
            let around = self.cur_list.replace(c.list);
            let rows = self.row_try(c.list);
            let value = self.code(&c.value, At::Method);
            let rules: Vec<String> = c.rules.iter().map(|r| self.rule(c.ty, r)).collect();
            self.cur_list.set(around);
            self.line(format!("            {k} => {{"));
            if !rows.is_empty() {
                self.line(format!("                {rows}"));
            }
            self.line(match c.ty {
                VarType::String => {
                    format!("                let v = {value}; let v: &str = &v;")
                }
                _ => format!("                let v = {value};"),
            });
            for r in rules {
                self.line(format!("                {r}"));
            }
            self.line("                ::std::option::Option::None");
            self.line("            }");
        }
        self.line("            _ => ::std::option::Option::None,");
        self.line("        }");
        self.line("    }");
    }

    /// A rule about `v`, which is a `ty`: returns what is wrong.
    fn rule(&self, ty: VarType, r: &Rule) -> String {
        const SOME: &str = "::std::option::Option::Some";
        // A number of the type that a function of the app takes.
        let given = match ty {
            VarType::F32 => "v as _",
            _ => "v",
        };
        let says = |what: String| {
            format!("if let {SOME}(m) = ::ruvi::rules::Says::says({what}) {{ return {SOME}(m); }}")
        };
        match r {
            Rule::Ready {
                name,
                args,
                said,
                message,
            } => {
                let codes: Vec<String> = args.iter().map(|a| self.code(a, At::Method)).collect();
                let each: String = codes
                    .iter()
                    .map(|c| match *name {
                        // Text, by reference.
                        "pattern" | "same" => format!(", &{c}"),
                        _ => format!(", {c}"),
                    })
                    .collect();
                let says = match message {
                    Some(m) => format!(
                        "::std::string::ToString::to_string(&{})",
                        self.code(m, At::Method)
                    ),
                    None => {
                        let named: Vec<String> =
                            codes[..*said].iter().map(|c| format!("&{c}")).collect();
                        format!("::ruvi::words::with({name:?}, &[{}])", named.join(", "))
                    }
                };
                let v = match ty {
                    VarType::String => "v",
                    _ => "&v",
                };
                format!("if !::ruvi::rules::{name}({v}{each}) {{ return {SOME}({says}); }}")
            }
            Rule::Function(path) => says(format!("{path}({given})")),
            Rule::Method { store, name, owned } => {
                let given = match owned {
                    true => "::std::string::ToString::to_string(v)",
                    false => given,
                };
                let store = self.store_at(*store, At::Method);
                says(format!("self.{store}.{name}({given})"))
            }
            Rule::Text(e) => says(self.code(e, At::Method)),
        }
    }

    /// `ruvi_checked`: what is wrong now in the fields that show it.
    fn checked_fn(&mut self, ui: &Ui) {
        self.line("");
        self.line("    /// Looks at the fields that show what is wrong with them.");
        self.line("    fn ruvi_checked(&mut self) {");
        for (k, c) in ui.checks.iter().enumerate() {
            let st = &ui.stores[c.store];
            let (each, state) = match st.rows {
                None => ("let row = 0; ".to_string(), format!("self.{}", st.name)),
                Some(_) => (
                    format!("for row in 0..self.{}.len() ", st.name),
                    format!("self.{}[row]", st.name),
                ),
            };
            self.line(format!("        {each}{{ if {state}.shown {{"));
            self.line(format!(
                "            let now = self.ruvi_field({k}, row).map(|_| self.ruvi_rule({k}, row));"
            ));
            self.line(format!("            let s = &mut {state};"));
            // Once it doesn't show, it starts anew.
            let stays = match c.on_demand {
                true => "s.shown = matches!(now, ::std::option::Option::Some(::std::option::Option::Some(_)));",
                false => "s.shown = now.is_some();",
            };
            self.line(format!("            {stays}"));
            self.line("            let now = now.flatten();");
            self.line("            s.wrong = now.is_some();");
            self.line("            s.message = now.unwrap_or_default();");
            self.line("        } }");
        }
        self.line("    }");
    }

    /// `ruvi_form`: submits, validates or resets a form.
    fn form_fn(&mut self, ui: &Ui) {
        const SOME: &str = "::std::option::Option::Some";
        self.line("");
        self.line("    #[allow(unused_variables, unused_mut, unused_assignments, unused_braces)]");
        self.line("    fn ruvi_form(&mut self, form: usize, row: usize, ask: ::ruvi::FormAsk) {");
        self.line("        use ::ruvi::FormAsk::*;");
        if ui.inputs.iter().any(|i| i.trim) {
            self.line(format!(
                "        if let {SOME}(f) = self.ruvi_focus {{ self.ruvi_trim(f); }}"
            ));
        }
        if ui.debounces() {
            self.line("        self.ruvi_now();");
        }
        self.line(format!(
            "        let item: ::std::option::Option<usize> = {SOME}(row);"
        ));
        self.line("        match form {");
        for (f, form) in ui.forms.iter().enumerate() {
            let run = |a: &Option<Action>| a.as_ref().map_or(String::new(), |a| self.with_item(a));
            // The rows of field `c` in this row of the form.
            let rows = |c: &Check| match (c.list, form.list) {
                (None, _) => "0..1".to_string(),
                (l, within) if l == within => "row..row + 1".into(),
                (Some(l), within) => {
                    let of = |l| self.chain(l).into_iter().map(|c| self.lists[c].max);
                    let all: usize = of(l).product();
                    let n = all / within.map_or(1, |w| of(w).product());
                    format!("row * {n}..row * {n} + {n}")
                }
            };
            let state = |c: &Check| {
                let st = &ui.stores[c.store];
                match st.rows {
                    None => format!("self.{}", st.name),
                    Some(_) => format!("self.{}[r]", st.name),
                }
            };
            let checks: Vec<(usize, &Check)> = ui
                .checks
                .iter()
                .enumerate()
                .filter(|(_, c)| c.form == Some(f))
                .collect();
            let mut out = vec![format!("            {f} => {{")];
            let mut line = |s: String| out.push(format!("                {s}"));
            let clear: String = checks
                .iter()
                .map(|(_, c)| {
                    let clears = "::std::default::Default::default()";
                    format!("for r in {} {{ {} = {clears}; }} ", rows(c), state(c))
                })
                .collect();
            line("if matches!(ask, Submit | Validate) {".into());
            if !checks.is_empty() {
                line("    let mut fields: ::std::vec::Vec<(usize, usize, usize)> = ::std::vec::Vec::new();".into());
                for (k, c) in &checks {
                    line(format!(
                        "    fields.extend(({}).filter_map(|r| {SOME}((self.ruvi_field({k}, r)?, {k}, r))));",
                        rows(c)
                    ));
                }
                // As they are on the page.
                line("    fields.sort_unstable();".into());
                line("    let mut first = ::std::option::Option::None;".into());
                line("    for (at, k, r) in fields {".into());
                line(format!(
                    "        let {SOME}(m) = self.ruvi_rule(k, r) else {{ continue }};"
                ));
                line("        match k {".into());
                for (k, c) in &checks {
                    line(format!("            {k} => {}.shown = true,", state(c)));
                }
                line("            _ => {}".into());
                line("        }".into());
                line(
                    "        if first.is_none() { first = ::std::option::Option::Some((at, m)); }"
                        .into(),
                );
                if !form.greedy {
                    line("        break;".into());
                }
                line("    }".into());
                line(format!("    if let {SOME}((at, message)) = first {{"));
                if form.focus_error {
                    line("        ::ruvi::__focus_box(at);".into());
                }
                if let Some((n, a)) = &form.error {
                    line(format!(
                        "        let ev{n} = message; {}",
                        self.with_item(a)
                    ));
                }
                line("        return;".into());
                line("    }".into());
            }
            line(format!("    {}", run(&form.success)));
            line(format!(
                "    if ask == Submit {{ {} {clear}}}",
                run(&form.submit)
            ));
            line("    return;".into());
            line("}".into());
            line(format!("if ask == Reset {{ {} }}", run(&form.reset)));
            line(clear);
            if let Some(k) = form.focus {
                line(format!(
                    "if ask == Reset {{ self.ruvi_focus = {SOME}(({k}, 0)); }}"
                ));
            }
            line("}".into());
            for l in out {
                self.line(l);
            }
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
    }

    /// `View::form`: by the form's id, `"signup"` or `"rows[2]"`.
    pub(super) fn form_view(&mut self, ui: &Ui) {
        let named: Vec<(usize, &Form)> = ui
            .forms
            .iter()
            .enumerate()
            .filter(|(_, f)| f.id.is_some())
            .collect();
        if named.is_empty() {
            return;
        }
        self.line("    fn form(&mut self, id: &str, ask: ::ruvi::FormAsk) {");
        self.line("        let (path, rows) = ::ruvi::__rows_in(id);");
        self.line("        #[allow(unused_variables)]");
        self.line("        let row = |k: usize| rows.get(k).copied().unwrap_or(0);");
        self.line("        match path.trim_end_matches(\"[]\") {");
        for (k, f) in named {
            let mut row = String::from("0");
            for (n, c) in f
                .list
                .map_or(Vec::new(), |l| self.chain(l))
                .into_iter()
                .enumerate()
            {
                row = match n {
                    0 => "row(0)".into(),
                    _ => format!("({row}) * {} + row({n})", self.lists[c].max),
                };
            }
            self.line(format!(
                "            {:?} => self.ruvi_form({k}, {row}, ask),",
                f.id.as_deref().unwrap_or_default()
            ));
        }
        self.line("            _ => {}");
        self.line("        }");
        self.line("    }");
    }

    /// The step that asks a form for something.
    pub(super) fn ask_form(&self, f: &FormStep) -> String {
        let row = f.list.map_or("0".into(), |l| self.row_of(l, At::Method));
        format!(
            "{{ self.ruvi_form({}, {row}, ::ruvi::FormAsk::{}); }}",
            f.form, f.ask
        )
    }
}
