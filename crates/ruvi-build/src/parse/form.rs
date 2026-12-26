//! `<form>`: the element with `form` that `ruvi:kit`'s one is made of, its
//! buttons, and the `rules` of the fields in it.

use super::*;

/// The form around what is parsed now.
#[derive(Clone, Copy)]
pub(super) struct InForm {
    /// Its place in `Ctx::forms`.
    pub(super) form: usize,
    /// In an overlay in the form, like the hours of a time field: Enter there
    /// doesn't submit the form.
    pub(super) popup: bool,
}

/// What only an element with `form` takes.
pub(super) const FORM_ATTRS: &[&str] = &[
    "form",
    "greedy",
    "no-error-focus",
    "no-reset-focus",
    "@reset",
    "@validation-success",
    "@validation-error",
];

/// A field's state while its `rules` are looked at.
const STATE: &str = "#[derive(::ruvi::Store)]
pub struct RuviCheck {
    pub shown: bool,
    pub wrong: bool,
    pub message: String,
}
";

/// The ready rules, functions of `ruvi::rules`: what each is given after the
/// value, how many of these its message names, and what it can be about.
const READY: &[(&str, &[VarType], usize, &[VarType])] = {
    use VarType::*;
    const TEXT: &[VarType] = &[String];
    const NUMBER: &[VarType] = &[String, F32];
    &[
        ("required", &[], 0, &[String, F32, Bool]),
        ("min_length", &[F32], 1, TEXT),
        ("max_length", &[F32], 1, TEXT),
        ("number", &[], 0, TEXT),
        ("integer", &[], 0, NUMBER),
        ("min", &[F32], 1, NUMBER),
        ("max", &[F32], 1, NUMBER),
        ("between", &[F32, F32], 2, NUMBER),
        ("email", &[], 0, TEXT),
        ("url", &[], 0, TEXT),
        ("date", &[], 0, TEXT),
        ("time", &[], 0, TEXT),
        ("hex_color", &[], 0, TEXT),
        ("pattern", &[String], 0, TEXT),
        ("same", &[String], 0, TEXT),
        ("min_picked", &[F32], 1, &[F32]),
        ("max_picked", &[F32], 1, &[F32]),
    ]
};

/// `min_length(3)` -> `min_length`, `3`; `email` -> `email`, nothing.
fn named(item: &str) -> Option<(&str, &str)> {
    let (name, args) = match item.split_once('(') {
        Some((name, rest)) => (name.trim(), rest.trim_end().strip_suffix(')')?),
        None => (item, ""),
    };
    READY.iter().any(|r| r.0 == name).then_some((name, args))
}

/// `[required, email]`, with or without the brackets.
fn items(src: &str) -> Vec<&str> {
    let src = src.trim();
    let inner = src.strip_prefix('[').and_then(|s| s.strip_suffix(']'));
    let each = split_top(inner.unwrap_or(src), ',').into_iter();
    each.map(str::trim).filter(|s| !s.is_empty()).collect()
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// `rules` as written at a use site, to be read in the component: the
    /// names of the ready rules stay what they are.
    pub(super) fn rules_given(&self, src: &str) -> String {
        let here = |s: &str| self.localize(&self.sub(s));
        let each = items(src).into_iter().map(|item| match named(item) {
            Some((name, "")) => name.to_string(),
            Some((name, args)) => format!("{name}({})", here(args)),
            None => here(item),
        });
        each.collect::<Vec<_>>().join(", ")
    }

    /// The `rules` of a use of a component with a `model` and an `error`: what
    /// is wrong comes to its props. Returns the place in `Ctx::checks`.
    pub(super) fn rules(
        &mut self,
        node: XNode,
        tag: &str,
        src: &str,
        lazy: &str,
        props: &mut HashMap<String, Prop>,
        events: &mut HashMap<String, Handler>,
    ) -> Result<usize, Error> {
        let expr = |p: &str| props.get(p).map_or("", |p| p.expr.trim_matches('\''));
        // Of `options` that are on or off: the rules are about how many are on.
        let picks = props
            .get("options")
            .is_some_and(|p| p.missing != Some(true))
            && !expr("option_picked").is_empty()
            && (matches!(expr("type"), "checkbox" | "toggle") || expr("multiple") == "true");
        // Or, for an <uploader>, about how many files are in its list.
        let files = !props.contains_key("model") && !expr("files").is_empty();
        let picks = picks || files;
        let model = match picks {
            true if files => format!("{}.len", expr("files")),
            true => format!("count({}, '{}')", expr("options"), expr("option_picked")),
            false => props.get("model").map_or("", |p| &p.expr).to_string(),
        };
        let Ok((value, ty)) = expr::parse(&model, &Scope { cx: self }) else {
            return Err(self.err(
                node,
                "rules are about text, a number or a bool; what this field changes is none of them",
            ));
        };
        let each = items(src)
            .into_iter()
            .map(|r| self.rule(node, r, ty, picks));
        let rules = each.collect::<Result<Vec<_>, _>>()?;
        if self.in_virtual || self.for_virtual() {
            return Err(self.err(
                node,
                "rules can't be in a virtual list's rows, which show different items as you scroll",
            ));
        }
        // Its state.
        let st = match self.owned.get("rules") {
            Some(st) => st.clone(),
            None => {
                let source = rust::Source {
                    code: STATE,
                    file: "rules",
                    line: 1,
                };
                let read =
                    rust::read(&[source]).map_err(|(_, _, _, message)| self.err(node, message))?;
                let st = read.into_iter().next().expect("one struct");
                self.scripts.push(Script::Inline {
                    name: "rules.rs".into(),
                    code: STATE.into(),
                });
                self.owned.insert("rules".into(), st.clone());
                st
            }
        };
        let list = self.alias.as_ref().map(|a| a.list);
        let rows = list.map(|l| (l, self.rows_of(l)));
        let n = self.instances.entry("rules".into()).or_insert(0);
        *n += 1;
        let name = format!("{}_rules_{n}", tag.replace('-', "_"));
        // There already if a slot shows this for the second time.
        let there = self.stores.iter().position(|s| s.name == name);
        let store = match there.filter(|_| self.again > 0) {
            Some(s) => s,
            None => self.instantiate(&st, name.clone(), rows)?,
        };
        let on_demand = lazy == "ondemand";
        if lazy == "false" {
            let show = format!("{name}.shown = true");
            let h = self.handler(node, "rules", &show, vec![ValTy::Is(ty)])?;
            if picks {
                // Its event `change` tells of a pick.
                match events.get_mut("change") {
                    Some(own) => {
                        let mut a = h.action;
                        a.steps.append(&mut own.action.steps);
                        own.action.steps = a.steps;
                        own.action.list = own.action.list.or(a.list);
                        own.action.row |= a.row;
                    }
                    None => {
                        let h = Handler {
                            values: Vec::new(),
                            ..h
                        };
                        events.insert("change".into(), h);
                    }
                }
            } else if let Some(p) = props.get_mut("model") {
                p.writer.get_or_insert_default().updates.push(h);
            }
        }
        // The app's own `error` comes first.
        let own = props.get("error").map_or("false", |p| &p.expr).to_string();
        if let Some(p) = props.get_mut("error_message") {
            let given = p.missing != Some(true) && !["", "''"].contains(&p.expr.as_str());
            let expr = match given {
                true => format!("(({own}) ? ({}) : {name}.message)", p.expr),
                false => format!("{name}.message"),
            };
            *p = Prop {
                missing: Some(false),
                ..Prop::bound(expr)
            };
        }
        props.insert(
            "error".into(),
            Prop::bound(format!("(({own}) || {name}.wrong)")),
        );
        let disable = match props.get("disable") {
            Some(p) => self.expr_src(node, "disable", &p.expr, VarType::Bool)?,
            None => Expr::Bool(false),
        };
        if let Some(k) = self.checks.iter().position(|c| c.store == store) {
            return Ok(k);
        }
        self.checks.push(Check {
            store,
            ty,
            value,
            rules,
            on_demand,
            disable: disable.simplify(),
            list,
            form: self.form.map(|f| f.form),
        });
        Ok(self.checks.len() - 1)
    }

    /// One of the `rules` of a field that holds a `ty`.
    /// `picks`: the number is how many options are on.
    fn rule(&self, node: XNode, item: &str, ty: VarType, picks: bool) -> Result<Rule, Error> {
        if let Some((name, args)) = named(item) {
            if picks && name == "required" {
                let rule = self.ready(node, name, args, VarType::Bool)?;
                let Rule::Ready { message, .. } = rule else {
                    return Ok(rule);
                };
                let word = || Expr::Call(expr::Func::Word("required"), Vec::new());
                return Ok(Rule::Ready {
                    name: "min_picked",
                    args: vec![Expr::Num(1.0)],
                    said: 0,
                    message: Some(message.unwrap_or_else(word)),
                });
            }
            if picks != name.ends_with("_picked") {
                return Err(self.err(node, match picks {
                    true => format!("rules: {name} isn't for picked options; those are required, min_picked(2) and max_picked(3)"),
                    false => format!("rules: {name} is for options of which more than one can be picked"),
                }));
            }
            return self.ready(node, name, args, ty);
        }
        if item.contains("::") {
            let path = syn::parse_str::<syn::Path>(item);
            if path.is_err() {
                return Err(self.err(node, format!("rules: '{item}' is no path of a Rust function, like crate::account::check; it is given the value and returns an Option<String>")));
            }
            return Ok(Rule::Function(item.to_string()));
        }
        // A method that is given the value.
        let path = self.local(item);
        if let Some((s, name)) = self.split_store(&path) {
            let mut all = self.methods[s].iter();
            let takes = |m: &&rust::Method| m.name == name && !m.args.is_empty();
            if let Some(m) = all.find(takes) {
                return self.method_rule(node, s, m, ty);
            }
        }
        let word = item.chars().all(|c| c.is_alphanumeric() || c == '_');
        let (e, have) = match expr::parse(item, &Scope { cx: self }) {
            Ok(e) => e,
            Err(_)
                if word
                    || item
                        .split_once('(')
                        .is_some_and(|(n, _)| !n.contains(['.', ' ', '\''])) =>
            {
                let name = item.split('(').next().unwrap_or(item);
                let names: Vec<&str> = READY.iter().map(|r| r.0).collect();
                let hint = utility::hint(name, names.iter().copied());
                return Err(self.err(node, format!("there is no rule '{name}'; the ready ones are {}; one of your own is a Rust function, like crate::account::check, a store's method, or text that says what is wrong{hint}", names.join(", "))));
            }
            Err(m) => return Err(self.err(node, format!("rules: {m}"))),
        };
        match have {
            VarType::String => Ok(Rule::Text(e)),
            VarType::Bool => Err(self.err(
                node,
                format!("rules: '{item}' is a bool; say what is wrong when it isn't true: {item} ? '' : 'what is wrong'"),
            )),
            t => Err(self.err(
                node,
                format!("rules: '{item}' is a {}; a rule is text that says what is wrong, or '' when nothing is", t.name()),
            )),
        }
    }

    /// `min_length(3, 'Too short')`.
    fn ready(&self, node: XNode, name: &str, args: &str, ty: VarType) -> Result<Rule, Error> {
        let mut all = READY.iter();
        let &(name, params, said, about) = all.find(|r| r.0 == name).expect("a ready rule");
        if !about.contains(&ty) {
            return Err(self.err(
                node,
                format!("rules: {name} isn't for a field that holds a {}", ty.name()),
            ));
        }
        let given: Vec<&str> = split_top(args, ',').into_iter().map(str::trim).collect();
        let given: Vec<&str> = given.into_iter().filter(|a| !a.is_empty()).collect();
        let n = params.len();
        if given.len() != n && given.len() != n + 1 {
            let mut eg: Vec<&str> = params
                .iter()
                .map(|p| match p {
                    VarType::F32 => "3",
                    _ if name == "pattern" => "'##-##'",
                    _ => "signup.password",
                })
                .collect();
            let plain = match n {
                0 => name.to_string(),
                _ => format!("{name}({})", eg.join(", ")),
            };
            eg.push("'what is wrong'");
            return Err(self.err(
                node,
                format!("rules: write {plain}, or {name}({})", eg.join(", ")),
            ));
        }
        let mut each = Vec::new();
        for (src, want) in given.iter().zip(params.iter().chain(&[VarType::String])) {
            let e = self.expr_src(node, "rules", src, *want)?;
            each.push(e.simplify());
        }
        let message = (each.len() > n).then(|| each.pop()).flatten();
        Ok(Rule::Ready {
            name,
            args: each,
            said,
            message,
        })
    }

    /// `signup.check_name`: `fn check_name(&self, name: &str) -> Option<String>`.
    fn method_rule(
        &self,
        node: XNode,
        store: usize,
        m: &rust::Method,
        ty: VarType,
    ) -> Result<Rule, Error> {
        let takes = match m.args.as_slice() {
            [a] => var_type(a).is_some_and(|(t, _)| t == ty),
            _ => false,
        };
        let says = match &m.ret {
            Some(RustTy::Option(t)) => matches!(**t, RustTy::Text { .. }),
            _ => false,
        };
        if !(m.public && m.mutable == Some(false) && takes && says) {
            let arg = match ty {
                VarType::F32 => "f32",
                VarType::Bool => "bool",
                _ => "&str",
            };
            return Err(self.err(node, format!("rules: {0}::{1} must be pub fn {1}(&self, value: {arg}) -> Option<String>, which says what is wrong", self.stores[store].ty, m.name)));
        }
        Ok(Rule::Method {
            store,
            name: m.name.clone(),
            owned: matches!(m.args[0], RustTy::Text { owned: true }),
        })
    }

    /// After a field with rules, whose boxes are those from `start` on: marks
    /// its control, and shows what is wrong once the keyboard leaves it.
    pub(super) fn field_done(
        &mut self,
        node: XNode,
        check: usize,
        start: usize,
        overlays: (usize, usize),
    ) -> Result<(), Error> {
        let popups: Vec<_> = self.overlays[overlays.0..]
            .iter()
            .map(|o| o.boxes)
            .collect();
        let own = |i: usize| !popups.iter().any(|&(a, b)| a <= i && i < b);
        let mut boxes = (start..self.boxes.len()).filter(|&i| own(i) && !self.boxes[i].copy);
        let text = boxes.clone().find(|&i| self.boxes[i].input.is_some());
        let click = |i: &usize| {
            let b = &self.boxes[*i];
            b.action.is_some() || b.drag.is_some()
        };
        let Some(control) = text.or_else(|| boxes.find(click)) else {
            return Err(self.err(node, "rules are for a component with something to type in or to click, which gets the keyboard when it is wrong"));
        };
        self.boxes[control].check = Some(check);
        let c = &self.checks[check];
        let Some((k, _)) = self.boxes[control].input.clone().filter(|_| !c.on_demand) else {
            return Ok(());
        };
        let show = format!("{}.shown = true", self.stores[c.store].name);
        let mut a = self.action(node, "rules", &show)?;
        if let Some(own) = self.inputs[k].blur.take() {
            a.steps.extend(own.steps);
            a.list = a.list.or(own.list);
            a.row |= own.row;
        }
        self.inputs[k].blur = Some(a);
        Ok(())
    }

    /// An element with `form`: until `form_done`, what is parsed is in it.
    pub(super) fn form(&mut self, node: XNode, id: Option<&str>) -> Result<Option<InForm>, Error> {
        let around = self.form;
        if !self.has(node, "form") {
            let mut only = FORM_ATTRS.iter().skip(1);
            return match only.find(|a| self.has(node, a)) {
                Some(a) => Err(self.err(node, format!("{a} only applies to a <form>"))),
                None => Ok(around),
            };
        }
        if around.is_some() {
            return Err(self.err(node, "a <form> can't be in another one"));
        }
        if self.in_virtual || self.for_virtual() {
            return Err(self.err(node, "a <form> can't be in a virtual list's rows, which show different items as you scroll"));
        }
        let event = |key: &str| {
            let given = self.raw(node, key);
            given.map(|a| self.event(node, key, &a)).transpose()
        };
        let (submit, reset) = (event("@submit")?, event("@reset")?);
        let success = event("@validation-success")?;
        let error = match self.raw(node, "@validation-error") {
            Some(a) => {
                let text = vec![ValTy::Is(VarType::String)];
                let h = self.handler(node, "@validation-error", &a, text)?;
                Some((h.values[0].n, h.action))
            }
            None => None,
        };
        self.forms.push(Form {
            id: id.map(str::to_string),
            list: self.alias.as_ref().map(|a| a.list),
            greedy: self.fixed_flag(node, "greedy")?,
            focus_error: !self.fixed_flag(node, "no-error-focus")?,
            focus: None,
            submit,
            reset,
            success,
            error,
        });
        self.form = Some(InForm {
            form: self.forms.len() - 1,
            popup: false,
        });
        Ok(around)
    }

    /// The end of it: `around` is what it is in.
    pub(super) fn form_done(
        &mut self,
        node: XNode,
        around: Option<InForm>,
        inputs: usize,
    ) -> Result<(), Error> {
        let Some(f) = self.form.filter(|_| self.has(node, "form")) else {
            return Ok(());
        };
        self.form = around;
        if !self.fixed_flag(node, "autofocus")? {
            return Ok(());
        }
        if self.forms[f.form].list.is_some() {
            return Err(self.err(node, "autofocus can't be on a <form> in v-for: each row has one; focus a row with ruvi::focus(\"store.list[0].field\")"));
        }
        // Not one of a list, or that opens above the form.
        let popups: Vec<usize> = self.overlays.iter().filter_map(|o| o.focus).collect();
        let mut fields = inputs..self.inputs.len();
        let first = fields.find(|&k| self.inputs[k].list.is_none() && !popups.contains(&k));
        self.autofocus = self.autofocus.or(first);
        if !self.fixed_flag(node, "no-reset-focus")? {
            self.forms[f.form].focus = self.autofocus;
        }
        Ok(())
    }

    /// `type="submit"` and `type="reset"`: what a click does in the form,
    /// after its own `@click`.
    pub(super) fn form_button(
        &self,
        node: XNode,
        action: Option<Action>,
    ) -> Result<Option<Action>, Error> {
        let kind = match self.raw(node, "type") {
            None => return Ok(action),
            Some(v) if binding(&v).is_some() => {
                match self.expr_of(node, "type", &v, VarType::String)? {
                    Expr::Str(s) => s,
                    _ => return Err(self.err(node, self.must_be_fixed("type", &v))),
                }
            }
            Some(v) => v,
        };
        let ask = match kind.trim() {
            "" | "button" => return Ok(action),
            "submit" => "Submit",
            "reset" => "Reset",
            v => return Err(self.err(node, format!("type is button, submit or reset, not '{v}'"))),
        };
        let Some(f) = self.form else {
            return Err(self.err(
                node,
                format!("type=\"{}\" is for a button in a <form>; from somewhere else, call ruvi::{0}(\"id\") in a store's action", kind.trim()),
            ));
        };
        Ok(Some(self.asks_form(action, f.form, ask)))
    }

    /// `action`, and then what form `form` is asked for.
    pub(super) fn asks_form(
        &self,
        action: Option<Action>,
        form: usize,
        ask: &'static str,
    ) -> Action {
        let list = self.forms[form].list;
        let mut a = action.unwrap_or(Action {
            id: String::new(),
            steps: Vec::new(),
            list: None,
            row: false,
        });
        a.steps.push(Step::Form(FormStep { form, list, ask }));
        a.id = self.handler_id();
        a.list = a.list.or(self.alias.as_ref().map(|a| a.list));
        a.row |= list.is_some();
        a
    }
}
