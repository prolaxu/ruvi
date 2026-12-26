//! `v-model` boxes: text fields.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `v-model="store.field"` (with `@submit`, `@change`, `@focus`, `@blur`,
    /// `maxlength`, `autofocus`, `readonly`, `accept`, `mask` and `debounce`):
    /// makes the box a text field editing that `String` field.
    /// Returns its index in `inputs`. In `v-for`, each row's box is its own.
    pub(super) fn input(
        &mut self,
        node: XNode,
        id: Option<&str>,
        clicks: bool,
    ) -> Result<Option<usize>, Error> {
        let Some(path) = self.raw(node, "v-model") else {
            for a in [
                "@submit",
                "@change",
                "@focus",
                "@blur",
                "maxlength",
                "autofocus",
                "multiline",
                "caret",
                "readonly",
                "accept",
                "debounce",
                "mask",
                "fill-mask",
                "reverse-fill-mask",
                "unmasked-value",
            ] {
                let forms = ["@submit", "autofocus"].contains(&a) && self.has(node, "form");
                if self.has(node, a) && !forms {
                    return Err(self.err(
                        node,
                        format!("{a} only applies to a box with v-model=\"...\""),
                    ));
                }
            }
            return Ok(None);
        };
        if self.cur_input.is_some() {
            return Err(self.err(node, "a box with v-model can't contain another one"));
        }
        if clicks {
            return Err(self.err(
                node,
                "a box with v-model can't also have @click; clicking it focuses it",
            ));
        }
        let given = self.attrs(node).into_iter().rev();
        let trim = given.filter(|a| a.name == "v-model").any(|a| a.trim);
        let (w, read) = match marked(&path) {
            Some((_, name)) => {
                let (w, read) = self.writer(node, "v-model", &path)?;
                let (_, ty) = self.parse_expr(node, "v-model", &read)?;
                if ty != VarType::String {
                    return Err(self.err(
                        node,
                        format!("v-model needs a String field; '{name}' is a {}", ty.name()),
                    ));
                }
                if w.target.as_ref().is_some_and(|t| !t.editable) {
                    return Err(self.err(
                        node,
                        format!("v-model needs a String field; '{read}' is &str or Cow in Rust"),
                    ));
                }
                (w, read)
            }
            None => {
                let path = self.local(path.trim());
                let w = Writer {
                    target: Some(self.text_target(node, &path)?),
                    ..Writer::default()
                };
                (w, path)
            }
        };
        let (value, _) = self.parse_expr(node, "v-model", &read)?;
        let mut path = match &w.target {
            Some(t) => self.path_of(t),
            None => read,
        };
        if self.inputs.iter().any(|i| i.path == path) {
            // A slot shown in two places, like a table's cell in its card,
            // shows one of the two.
            if w.target.is_some() && self.again == 0 {
                return Err(self.err(node, format!("'{path}' already has a v-model box")));
            }
            path = format!("{path}#{}", self.inputs.len());
        }
        let id = id.map_or_else(|| format!("input.{path}"), str::to_string);
        let event = |key: &str| {
            let given = self.raw(node, key);
            given.map(|a| self.event(node, key, &a)).transpose()
        };
        let (mut submit, change) = (event("@submit")?, event("@change")?);
        // Enter submits the form, unless the use site has something else to do.
        let own = self.attrs(node);
        let own = own.iter().any(|a| a.name == "@submit" && a.outer);
        if let Some(f) = self.form.filter(|f| !f.popup && !own) {
            submit = Some(self.asks_form(submit, f.form, "Submit"));
        }
        let (focus, blur) = (event("@focus")?, event("@blur")?);
        let max = match self.attr_number(node, "maxlength")? {
            Some(n) if n >= 0.0 && n.fract() == 0.0 => n as usize,
            Some(_) => {
                return Err(self.err(node, "maxlength must be a whole number, or 0 for no limit"))
            }
            None => 0,
        };
        let readonly = match self.has(node, "readonly") {
            false => Expr::Bool(false),
            true => self.condition(node, "readonly")?,
        };
        let accept = match self.raw(node, "accept") {
            // Settled by a component's prop.
            Some(v) if binding(&v).is_some() => {
                match self.expr_of(node, "accept", &v, VarType::String)? {
                    Expr::Str(s) => Some(s),
                    _ => return Err(self.err(node, self.must_be_fixed("accept", &v))),
                }
            }
            v => v,
        };
        let digits = match accept.as_deref().map(str::trim) {
            None | Some("text" | "") => false,
            Some("number") => true,
            Some(v) => return Err(self.err(node, format!("accept is text or number, not '{v}'"))),
        };
        let debounce = self.attr_number(node, "debounce")?.unwrap_or_default();
        let multiline = match self.raw(node, "multiline").as_deref() {
            None | Some("false") => false,
            Some("" | "true") => true,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("multiline takes no value (or true/false), not '{v}'"),
                ))
            }
        };
        let mask = self.mask(node)?;
        if mask.is_some() && (digits || multiline) {
            let what = if multiline { "multiline" } else { "a number" };
            return Err(self.err(
                node,
                format!("a box with a mask can't be {what}: the mask says what goes in it"),
            ));
        }
        let caret = match self.raw(node, "caret") {
            None => None,
            Some(_) if mask.is_some() => {
                return Err(self.err(
                    node,
                    "caret can't follow a box with a mask: it shows its text in another form",
                ))
            }
            Some(_) if self.alias.is_some() => {
                return Err(self.err(node, "caret can't follow a box in v-for: each row has one"))
            }
            Some(c) => {
                let c = self.local(c.trim());
                let of = self.split_store(&c);
                let field = of.filter(|&(s, f)| self.stores[s].rows.is_none() && valid_name(f));
                if field.is_none() {
                    return Err(self.err(
                        node,
                        format!("caret is a store's ruvi::Sel field, like store.caret, not '{c}'"),
                    ));
                }
                Some(c)
            }
        };
        let k = self.inputs.len();
        match self.raw(node, "autofocus").as_deref() {
            None | Some("false") => {}
            Some("" | "true") => {
                // In an overlay there is one for all rows.
                if self.is_copied() {
                    return Err(self.err(node, "autofocus can't be on a box in v-for: each row has one; focus a row with ruvi::focus(\"store.list[0].field\")"));
                }
                if self.autofocus.is_some() {
                    return Err(self.err(node, "only one box can have autofocus"));
                }
                self.autofocus = Some(k);
            }
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("autofocus takes no value (or true/false), not '{v}'"),
                ))
            }
        }
        self.inputs.push(Input {
            target: w.target,
            value,
            updates: w
                .updates
                .into_iter()
                .map(|h| (h.values[0].n, h.action))
                .collect(),
            trim: trim || w.trim,
            list: self.alias.as_ref().map(|a| a.list),
            path,
            id,
            max,
            submit,
            change,
            focus,
            blur,
            readonly,
            digits,
            mask,
            debounce,
            multiline,
            caret,
            label: None,
        });
        Ok(Some(k))
    }

    /// `mask`, `fill-mask`, `reverse-fill-mask` and `unmasked-value`.
    fn mask(&self, node: XNode) -> Result<Option<Mask>, Error> {
        // `fill-mask` alone, not a `:fill-mask` that is empty.
        let bare = self.attrs(node).iter().any(|a| a.name == "fill-mask");
        let text = |key: &str| match self.raw(node, key) {
            None => Ok(Expr::Str(String::new())),
            Some(v) if binding(&v).is_some() => {
                let e = self.expr_of(node, key, &v, VarType::String)?;
                Ok(e.simplify())
            }
            Some(v) => Ok(Expr::Str(v)),
        };
        let on = |key: &str| match self.has(node, key) {
            true => Ok(self.condition(node, key)?.simplify()),
            false => Ok(Expr::Bool(false)),
        };
        let mut mask = Mask {
            mask: text("mask")?,
            fill: text("fill-mask")?,
            reverse: on("reverse-fill-mask")?,
            unmasked: on("unmasked-value")?,
        };
        if bare && mask.fill == Expr::Str(String::new()) {
            mask.fill = Expr::Str("_".into());
        }
        if let Expr::Str(m) = &mask.mask {
            if m.is_empty() {
                let none = Expr::Str(String::new());
                let more = [
                    ("fill-mask", mask.fill != none),
                    ("reverse-fill-mask", mask.reverse != Expr::Bool(false)),
                    ("unmasked-value", mask.unmasked != Expr::Bool(false)),
                ];
                return match more.iter().find(|m| m.1) {
                    Some((key, _)) => Err(self.err(node, format!("{key} needs a mask=\"...\""))),
                    None => Ok(None),
                };
            }
            let named = ["date", "datetime", "time", "fulltime", "phone", "card"];
            let mut escaped = false;
            let place = |c: char| {
                let is = !escaped && "#SNAaXx".contains(c);
                escaped = !escaped && c == '\\';
                is
            };
            if !named.contains(&m.as_str()) && !m.chars().any(place) {
                return Err(self.err(
                    node,
                    format!("the mask '{m}' has no place to type in: # is a digit, S a letter, N either, A and a a capital and a small letter, X and x the same or a digit; or it is one of {}", named.join(", ")),
                ));
            }
        }
        if matches!(&mask.fill, Expr::Str(f) if f.chars().count() > 1) {
            return Err(self.err(node, "fill-mask is one character, like fill-mask=\"_\""));
        }
        Ok(Some(mask))
    }

    /// The `String` field at `path`, for a text box to edit.
    fn text_target(&self, node: XNode, path: &str) -> Result<Target, Error> {
        let needs = |m: String| Err(self.err(node, format!("v-model needs a {m}")));
        let sym = match (Scope { cx: self }).path(path) {
            Err(e) => return Err(self.err(node, format!("v-model: {e}"))),
            Ok((_, ty)) if ty != VarType::String => {
                return needs(format!("String field; '{path}' is a {}", ty.name()))
            }
            Ok((sym, _)) => sym,
        };
        if matches!(sym, Sym::Getter(_) | Sym::Item { call: true, .. }) {
            return needs(format!("pub String field, not a getter: '{path}'"));
        }
        let target = self.target(node, "v-model", path)?;
        if !target.editable {
            return needs(format!("String field; '{path}' is &str or Cow in Rust"));
        }
        Ok(target)
    }

    /// How a field is named to `ruvi::focus`: `notes.title`, and with `[]`
    /// for each row it is in, `board.cols[].name`.
    fn path_of(&self, t: &Target) -> String {
        match &t.sym {
            Sym::Var(v) => {
                let v = &self.vars[*v];
                let store = &self.stores[v.store];
                let row = if store.rows.is_some() { "[]" } else { "" };
                format!("{}{row}.{}", store.name, v.name)
            }
            Sym::Item { list, field, .. } => {
                let (mut l, mut path) = (&self.lists[*list], String::new());
                loop {
                    path = format!("{}[].{path}", l.name);
                    let Some(p) = l.parent else { break };
                    l = &self.lists[p];
                }
                let store = &self.stores[l.store];
                let row = if store.rows.is_some() { "[]" } else { "" };
                format!("{}{row}.{path}{field}", store.name)
            }
            _ => unreachable!("a target is a field"),
        }
    }
}
