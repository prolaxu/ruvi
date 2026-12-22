//! Attributes and classes: reading, checking and expanding utilities, and
//! values (numbers, sizes, edges, colors, fills, shadows, borders).

use super::*;
use crate::expr::BinOp;

impl<'a, 'input> Ctx<'a, 'input> {
    /// Parses an expression whose props are already filled in.
    pub(super) fn parse_expr(
        &self,
        node: XNode,
        key: &str,
        src: &str,
    ) -> Result<(Expr, VarType), Error> {
        let scope = Scope { cx: self };
        let e = expr::parse(src, &scope).map_err(|m| self.err(node, format!("{key}: {m}")))?;
        if !matches!(key, "border" | "stroke") && e.0.has_border() {
            return Err(self.err(
                node,
                format!("{key}: text can't be joined to a color in '{{{src}}}'; only :border=\"'1 ' + color\" can"),
            ));
        }
        Ok(e)
    }

    /// Parses an expression and checks its type.
    pub(super) fn expr_src(
        &self,
        node: XNode,
        key: &str,
        src: &str,
        ty: VarType,
    ) -> Result<Expr, Error> {
        let (e, have) = self.parse_expr(node, key, src)?;
        if have != ty {
            return Err(self.err(
                node,
                format!(
                    "{key}: '{}' is a {} but this needs a {}",
                    src.trim(),
                    have.name(),
                    ty.name()
                ),
            ));
        }
        Ok(e)
    }

    /// An attribute value from `attr`: `{expr}` when bound.
    pub(super) fn expr_of(
        &self,
        node: XNode,
        key: &str,
        value: &str,
        ty: VarType,
    ) -> Result<Expr, Error> {
        let Some(src) = binding(value) else {
            return Err(self.err(
                node,
                format!("{key} must be bound, like :{key}=\"...\", not '{value}'"),
            ));
        };
        self.expr_src(node, key, src, ty)
    }

    /// The node's attributes, with names as written (`@click`, `:bg`), plus
    /// the use site's fallthrough attributes when it is a component's root.
    pub(super) fn attrs(&self, node: XNode) -> Vec<Attr> {
        let mut out = self.plain_attrs(node);
        if let Ok(extra) = self.dynamic_classes(node) {
            for e in extra {
                out.retain(|a| a.name.trim_start_matches(':') != e.name.trim_start_matches(':'));
                out.push(e);
            }
        }
        out
    }

    /// `:class="{ 'bg-accent': on }"` and `focus:bg-surface`, as bound
    /// attributes: `:bg="on ? $accent : <the static bg>"`. Only what can be
    /// bound (`bg`, `border`, `radius`, text `color`) can change this way.
    pub(super) fn dynamic_classes(&self, node: XNode) -> Result<Vec<Attr>, String> {
        let plain = self.plain_attrs(node);
        // (utilities, condition), in order: later ones win.
        let mut entries: Vec<(String, String)> = Vec::new();
        for n in self.class_names(node) {
            if let Some(u) = n.strip_prefix("focus:") {
                entries.push((u.to_string(), "focused".into()));
            }
            if let Some(u) = n.strip_prefix("disabled:") {
                let off = plain
                    .iter()
                    .find(|a| a.name.trim_start_matches(':') == "disabled");
                let off = off
                    .ok_or_else(|| format!("'{n}' needs :disabled=\"...\" on the same element"))?;
                let cond = match (off.name.starts_with(':'), off.outer) {
                    (false, _) => "true".to_string(),
                    (true, true) => off.value.clone(),
                    (true, false) => self.sub(&off.value),
                };
                entries.push((u.to_string(), cond));
            }
        }
        if let Some(a) = plain.iter().find(|a| a.name == ":class") {
            let src = if a.outer {
                a.value.clone()
            } else {
                self.sub(&a.value)
            };
            entries.extend(
                class_object(&src)?
                    .into_iter()
                    .filter(|(_, c)| self.const_cond(c).is_none()),
            );
        }
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        let classes = self
            .expand_classes(
                &self
                    .class_names(node)
                    .into_iter()
                    .filter(|n| !n.starts_with("focus:") && !n.starts_with("disabled:"))
                    .collect::<Vec<_>>(),
            )?
            .0;
        // Each attribute: its static value, then (condition, value) pairs.
        let mut by_key: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let t = self.tokens_ref();
        for (utils, cond) in &entries {
            let mut ex = utility::Expanded::default();
            for u in utils.split_whitespace() {
                if self.classes.contains_key(u) {
                    return Err(format!(
                        "'{u}' is a <class>; :class switches utilities like 'bg-accent'"
                    ));
                }
                if !utility::add(&mut ex, u, &t)? {
                    return Err(format!("unknown utility '{u}' in :class"));
                }
            }
            for (k, v) in ex.finish(&classes) {
                let key = match (node.tag_name().name(), k.as_str()) {
                    ("text", "color") => "color",
                    ("text" | "icon", _) if k != "bg" => {
                        return Err(self.not_dynamic(utils, &k, cond))
                    }
                    (_, "bg") => "bg",
                    (_, "border") => "border",
                    (_, "radius") => "radius",
                    (_, "opacity") => "opacity",
                    _ => return Err(self.not_dynamic(utils, &k, cond)),
                };
                if v.starts_with("linear(") {
                    return Err(format!(
                        "'{utils}': a gradient can't change with state; pick between two elements with v-if"
                    ));
                }
                match by_key.iter_mut().find(|(k2, _)| k2 == key) {
                    Some((_, v2)) => v2.push((cond.clone(), v)),
                    None => by_key.push((key.to_string(), vec![(cond.clone(), v)])),
                }
            }
        }
        let mut out = Vec::new();
        for (key, cases) in by_key {
            if plain.iter().any(|a| a.name == format!(":{key}")) {
                return Err(format!(":{key} and :class both set {key}; use one"));
            }
            let base = plain
                .iter()
                .find(|a| a.name == key)
                .map(|a| a.value.clone())
                .or_else(|| classes.get(&key).cloned())
                .unwrap_or_else(|| match key.as_str() {
                    "color" => utility::hex_of(DEFAULT_TEXT_COLOR),
                    "border" => "none".into(),
                    "radius" => "0".into(),
                    "opacity" => "1".into(),
                    _ => "transparent".into(),
                });
            if base.starts_with('$') && self.grads.contains_key(&base[1..]) {
                return Err(format!(
                    "{key} is a gradient, which can't change with state"
                ));
            }
            // A border is text: a width and a color.
            let value = |v: String| match key.as_str() {
                "border" => format!("'{v}'"),
                _ => v,
            };
            let mut e = value(base);
            for (cond, v) in cases {
                let v = value(v);
                e = format!("({cond}) ? {v} : {e}");
            }
            out.push(Attr {
                name: format!(":{key}"),
                value: e,
                outer: true,
                action: None,
            });
        }
        Ok(out)
    }

    /// The attributes as written (and fallen through), before `:class`.
    pub(super) fn plain_attrs(&self, node: XNode) -> Vec<Attr> {
        let mut out: Vec<Attr> = node
            .attributes()
            .map(|a| Attr {
                name: decode(a.name()),
                value: a.value().to_string(),
                outer: false,
                action: None,
            })
            .collect();
        if let Some(f) = self.frames.last() {
            if f.root == node {
                for fa in &f.fallthrough {
                    let base = fa.name.trim_start_matches(':');
                    if base == "class" {
                        // Classes add up, as in Vue.
                        out.push(fa.clone());
                        continue;
                    }
                    out.retain(|a| a.name.trim_start_matches(':') != base);
                    out.push(fa.clone());
                }
            }
        }
        out
    }

    /// Whether the node has the attribute, under any spelling.
    pub(super) fn has(&self, node: XNode, key: &str) -> bool {
        self.attrs(node)
            .iter()
            .any(|a| a.name == key || a.name.strip_prefix(':') == Some(key))
    }

    /// Fills in the current component's props in an expression: a prop's
    /// name becomes its value.
    pub(super) fn sub(&self, s: &str) -> String {
        match self.frames.last() {
            Some(f) if !f.props.is_empty() => subst_props(s, &f.props),
            _ => s.to_string(),
        }
    }

    /// The node's own (or fallthrough) attribute. A bound one (`:key`)
    /// comes back as `{expr}`, or as plain text when its value is known at
    /// build time; events and directives come back with props filled in.
    pub(super) fn raw(&self, node: XNode, key: &str) -> Option<String> {
        let attrs = self.attrs(node);
        let a = attrs
            .iter()
            .rev()
            .find(|a| a.name == key || a.name.strip_prefix(':') == Some(key))?;
        let dynamic = a.name.starts_with([':', '@']) || a.name.starts_with("v-");
        if !dynamic {
            return Some(a.value.clone());
        }
        // `:bg="tone"` with `tone="$card-grad"` given as text: that text.
        if a.name.starts_with(':') && !a.outer {
            if let Some(p) = self.frames.last().and_then(|f| f.props.get(a.value.trim())) {
                if let Some(t) = &p.text {
                    return Some(t.clone());
                }
            }
        }
        let src = if a.outer {
            a.value.clone()
        } else {
            self.sub(&a.value)
        };
        if !a.name.starts_with(':') {
            return Some(src);
        }
        let scope = Scope { cx: self };
        match expr::parse(&src, &scope) {
            Ok((e, _)) => match e.fold().and_then(|v| v.text()) {
                Some(t) => Some(t),
                None => Some(format!("{{{src}}}")),
            },
            // `:border="1 color"` in a component: not an expression, but the
            // props filled in give a fixed value.
            Err(_) if TEXT_BOUND.contains(&key) => Some(src),
            Err(_) => Some(format!("{{{src}}}")),
        }
    }

    /// The names of the node's classes, its own and fallen through.
    pub(super) fn class_names(&self, node: XNode) -> Vec<String> {
        let mut out: Vec<String> = self
            .plain_attrs(node)
            .iter()
            .filter(|a| a.name == "class")
            .flat_map(|a| {
                a.value
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect();
        // `:class` entries whose condition is known at build time (a fixed
        // prop, like `flat` on <btn flat>) are plain classes: any utility works.
        // Each is a tier of its own (marked `~k~`), over the plain classes.
        for (k, (utils, cond)) in self.class_entries(node).into_iter().enumerate() {
            if self.const_cond(&cond) == Some(true) {
                out.extend(utils.split_whitespace().map(|u| format!("~{k}~{u}")));
            }
        }
        out
    }

    /// The `:class="{ ... }"` entries, with props filled in.
    pub(super) fn class_entries(&self, node: XNode) -> Vec<(String, String)> {
        let plain = self.plain_attrs(node);
        let Some(a) = plain.iter().find(|a| a.name == ":class") else {
            return Vec::new();
        };
        let src = if a.outer {
            a.value.clone()
        } else {
            self.sub(&a.value)
        };
        class_object(&src).unwrap_or_default()
    }

    /// A condition's value when it is fixed at build time.
    pub(super) fn const_cond(&self, cond: &str) -> Option<bool> {
        match expr::parse(cond, &Scope { cx: self }).ok()?.0.fold()? {
            Expr::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The node's own attribute, else what its classes set.
    pub(super) fn attr(&self, node: XNode, key: &str) -> Option<String> {
        self.raw(node, key)
            .or_else(|| self.class_attrs(node).ok()?.0.remove(key))
    }

    pub(super) fn tokens_ref(&self) -> utility::Tokens<'_> {
        utility::Tokens {
            colors: &self.colors,
            grads: &self.grads,
            shadows: &self.shadows,
        }
    }

    /// What `names` set: named `<class>`es in order, then utilities
    /// (`p-4`, `bg-surface`, ...) on top. Also, for each attribute, the
    /// class or utility that set it.
    pub(super) fn expand_classes(&self, names: &[String]) -> Result<ClassAttrs, String> {
        let mut base = HashMap::new();
        let mut from = HashMap::new();
        for n in names {
            if let Some(m) = self.classes.get(n) {
                for (k, v) in m {
                    base.insert(k.clone(), v.clone());
                    from.insert(k.clone(), format!("class '{n}'"));
                }
            }
        }
        // Tiers of utilities: unprefixed first, then each breakpoint up to
        // the one being laid out (`self.bp`), each overriding the last.
        let bp = self.bp.get();
        let mut tiers: Vec<(f32, Vec<&str>)> = vec![(0.0, Vec::new())];
        for n in names
            .iter()
            .filter(|n| !self.classes.contains_key(*n))
            .filter(|n| !n.starts_with("focus:") && !n.starts_with("disabled:"))
        {
            // A fixed `:class` entry: after the plain utilities of its breakpoint.
            let (extra, n) = match unmark(n) {
                (Some(k), u) => ((k + 1) as f32 * 0.001, u),
                (None, u) => (0.0, u),
            };
            if self.classes.contains_key(n) {
                return Err(format!(
                    "'{n}' is a <class>; :class switches utilities like 'bg-accent'"
                ));
            }
            let (w, u) = match utility::breakpoint(n) {
                Some((w, u)) => {
                    if self.classes.contains_key(u) {
                        return Err(format!(
                            "'{n}': breakpoints work with utilities, not the class '{u}'"
                        ));
                    }
                    (w, u)
                }
                None => (0.0, n),
            };
            if w > bp {
                continue;
            }
            let w = w + extra;
            match tiers.iter_mut().find(|(t, _)| *t == w) {
                Some((_, v)) => v.push(u),
                None => tiers.push((w, vec![u])),
            }
        }
        tiers.sort_by(|a, b| a.0.total_cmp(&b.0));
        let t = self.tokens_ref();
        for (_, tier) in tiers {
            let mut ex = utility::Expanded::default();
            for n in tier {
                let hint = || {
                    let options = utility::suggestions(&t);
                    let named = self.classes.keys().map(String::as_str);
                    utility::closest(n, named.chain(options.iter().map(String::as_str)))
                        .filter(|c| *c != n)
                        .map(|c| format!("; did you mean '{c}'?"))
                        .unwrap_or_default()
                };
                match utility::add(&mut ex, n, &t) {
                    Ok(true) => {}
                    Ok(false) => {
                        return Err(format!(
                            "unknown class '{n}': not a <class> or a utility{}",
                            hint()
                        ))
                    }
                    Err(m) => return Err(format!("{m}{}", hint())),
                }
            }
            for (k, v) in ex.finish(&base) {
                from.insert(k.clone(), "its utilities".into());
                base.insert(k, v);
            }
        }
        Ok((base, from))
    }

    /// The breakpoints the node's classes use (`md:` -> 768), ascending.
    pub(super) fn breakpoints(&self, node: XNode) -> Vec<f32> {
        let mut v: Vec<f32> = self
            .class_names(node)
            .iter()
            .filter_map(|n| utility::breakpoint(unmark(n).1).map(|(w, _)| w))
            .collect();
        v.sort_by(f32::total_cmp);
        v.dedup();
        v
    }

    pub(super) fn class_attrs(&self, node: XNode) -> Result<ClassAttrs, String> {
        self.expand_classes(&self.class_names(node))
    }

    pub(super) fn check_class(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        self.dynamic_classes(node).map_err(|m| self.err(node, m))?;
        for bp in self.breakpoints(node) {
            self.bp.set(bp);
            let r = self.check_class_at(node, allowed);
            self.bp.set(0.0);
            r?;
        }
        self.check_class_at(node, allowed)
    }

    pub(super) fn check_class_at(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        let (attrs, from) = self.class_attrs(node).map_err(|m| self.err(node, m))?;
        let mut keys: Vec<&String> = attrs.keys().collect();
        keys.sort();
        if let Some(bad) = keys.into_iter().find(|k| !allowed.contains(&k.as_str())) {
            return Err(self.err(
                node,
                format!(
                    "{} sets '{bad}', which <{}> does not take",
                    from[bad],
                    node.tag_name().name()
                ),
            ));
        }
        Ok(())
    }

    /// A static attribute must not look like a binding.
    pub(super) fn check_static(&self, node: XNode, a: &Attr) -> Result<(), Error> {
        let v = a.value.trim();
        if v.starts_with('{') && v.ends_with('}') || v.contains("{{") {
            let inner = v.trim_start_matches('{').trim_end_matches('}').trim();
            return Err(self.err(
                node,
                format!("to bind {0} to state write :{0}=\"{inner}\"", a.name),
            ));
        }
        Ok(())
    }

    pub(super) fn check_attrs(&self, node: XNode, allowed: &[&str]) -> Result<(), Error> {
        let tag = node.tag_name().name();
        for a in self.attrs(node) {
            let name = a.name.as_str();
            let base = name.strip_prefix(':').unwrap_or(name);
            let known = allowed.contains(&base)
                || (base.starts_with("@keydown.") && allowed.contains(&"@click"));
            if !known {
                let old = match base {
                    "@keydown" => Some("say which key: @keydown.enter=\"store.action\""),
                    "on-click" => Some("write @click=\"store.action\""),
                    "on-submit" => Some("write @submit=\"store.action\""),
                    "on-change" => Some("write @change=\"store.action\""),
                    "show" => Some("write v-if=\"...\""),
                    "input" => Some("write v-model=\"store.field\""),
                    "max-chars" => Some("write maxlength=\"...\""),
                    _ => None,
                };
                let hint = match old {
                    Some(h) if base == "@keydown" => h.to_string(),
                    Some(h) => format!("that's the old syntax; {h}"),
                    None if allowed.is_empty() => format!("<{tag}> takes no attributes"),
                    None => format!("expected one of: {}", allowed.join(", ")),
                };
                return Err(self.err(
                    node,
                    format!("unknown attribute '{name}' on <{tag}>; {hint}"),
                ));
            }
            if name.starts_with(':') {
                if base.starts_with("v-") || base == "id" {
                    return Err(
                        self.err(node, format!("{base} can't be bound; write {base}=\"...\""))
                    );
                }
            } else if !name.starts_with('@') && !name.starts_with("v-") && !a.outer {
                self.check_static(node, &a)?;
            }
        }
        Ok(())
    }
    pub(super) fn check_stray_text(&self, node: XNode) -> Result<(), Error> {
        for c in node.children().filter(|c| c.is_text()) {
            if c.text().is_some_and(|t| !t.trim().is_empty()) {
                let tag = node.tag_name().name();
                return Err(self.err(
                    node,
                    format!("<{tag}> cannot hold text directly; wrap it in <text>"),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn required(&self, node: XNode, key: &str) -> Result<String, Error> {
        self.raw(node, key).ok_or_else(|| {
            self.err(
                node,
                format!("<{}> needs a '{key}' attribute", node.tag_name().name()),
            )
        })
    }

    pub(super) fn id(&mut self, node: XNode) -> Result<Option<String>, Error> {
        let Some(id) = self.raw(node, "id") else {
            return Ok(None);
        };
        self.check_rust_name(node, &id, "id")?;
        if !self.ids.insert(id.clone()) {
            return Err(self.err(node, format!("id '{id}' is used twice")));
        }
        Ok(Some(id))
    }

    pub(super) fn check_rust_name(&self, node: XNode, name: &str, what: &str) -> Result<(), Error> {
        let mut chars = name.chars();
        let ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && name != "_";
        if !ok {
            return Err(self.err(
                node,
                format!("{what} '{name}' must be snake_case: a-z, 0-9 and _"),
            ));
        }
        if RESERVED.contains(&name) || name.starts_with("rui_") {
            return Err(self.err(
                node,
                format!("{what} '{name}' is reserved; pick another name"),
            ));
        }
        Ok(())
    }

    pub(super) fn number(&self, node: XNode, key: &str, s: &str) -> Result<f32, Error> {
        match s.trim().parse::<f32>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => Err(self.err(node, format!("{key} must be a number, not '{s}'"))),
        }
    }

    /// A number from the node itself (not its class).
    pub(super) fn number_attr(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        self.raw(node, key)
            .map(|s| self.number(node, key, &s))
            .transpose()
    }

    /// A place across what the element is in, which can follow state: a
    /// number of pixels, or with `%`, part of its width or height. Gives the
    /// number, and whether it is a percentage.
    pub(super) fn length(&self, node: XNode, key: &str) -> Result<Option<(Expr, bool)>, Error> {
        let Some(v) = self.attr(node, key) else {
            return Ok(None);
        };
        let Some(src) = binding(&v) else {
            let (n, percent) = match v.trim().strip_suffix('%') {
                Some(n) => (n, true),
                None => (v.trim(), false),
            };
            return Ok(Some((Expr::Num(self.number(node, key, n)?), percent)));
        };
        let percent = src.trim_end().strip_suffix("'%'");
        let percent = percent.and_then(|s| s.trim_end().strip_suffix('+'));
        let e = self.expr_src(node, key, percent.unwrap_or(src), VarType::F32)?;
        Ok(Some((e, percent.is_some())))
    }

    /// `length` in pixels; `axis` 0 is across, 1 is down.
    pub(super) fn pixels((e, percent): (Expr, bool), axis: u8) -> Expr {
        if !percent {
            return e;
        }
        let part = Expr::Bin(BinOp::Div, Box::new(e), Box::new(Expr::Num(100.0)));
        let space = Expr::Ref(expr::Sym::Space(axis));
        Expr::Bin(BinOp::Mul, Box::new(part.simplify()), Box::new(space))
    }

    /// A number from the node or its class, which may be negative.
    pub(super) fn signed_attr(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        let Some(s) = self.attr(node, key) else {
            return Ok(None);
        };
        if binding(&s).is_some() {
            return Err(self.err(node, self.must_be_fixed(key, &s)));
        }
        self.number(node, key, &s).map(Some)
    }

    /// A non-negative number from the node or its class.
    pub(super) fn attr_number(&self, node: XNode, key: &str) -> Result<Option<f32>, Error> {
        let v = self.signed_attr(node, key)?;
        if v.is_some_and(|v| v < 0.0) {
            return Err(self.err(node, format!("{key} cannot be negative")));
        }
        Ok(v)
    }

    pub(super) fn width(&self, node: XNode) -> Result<Width, Error> {
        let Some(s) = self.attr(node, "width") else {
            return Ok(Width::Auto);
        };
        let t = s.trim();
        if t == "fill" || t == "auto" {
            return Ok(Width::Auto);
        }
        if t == "fit" {
            return Ok(Width::Fit);
        }
        // `:width="pct + '%'"`: a percentage that follows state.
        if let Some(pct) = binding(t)
            .and_then(|src| src.trim_end().strip_suffix("'%'"))
            .and_then(|src| src.trim_end().strip_suffix('+'))
        {
            return Ok(Width::ExprPercent(self.expr_src(
                node,
                "width",
                pct,
                VarType::F32,
            )?));
        }
        if binding(t).is_some() {
            return Ok(Width::Expr(self.expr_of(node, "width", t, VarType::F32)?));
        }
        if let Some(p) = t.strip_suffix('%') {
            let v = self.number(node, "width", p)?;
            if v < 0.0 {
                return Err(self.err(node, "width cannot be negative"));
            }
            return Ok(Width::Percent(v));
        }
        Ok(Width::Px(
            self.attr_number(node, "width")?.expect("present"),
        ))
    }

    pub(super) fn height(&self, node: XNode) -> Result<Height, Error> {
        let Some(s) = self.attr(node, "height") else {
            return Ok(Height::Auto);
        };
        let t = s.trim();
        if t == "fill" {
            return Ok(Height::Fill);
        }
        if t == "screen" {
            return Ok(Height::Screen);
        }
        if t == "auto" {
            return Ok(Height::Auto);
        }
        if binding(t).is_some() {
            return Ok(Height::Expr(self.expr_of(
                node,
                "height",
                t,
                VarType::F32,
            )?));
        }
        Ok(Height::Px(
            self.attr_number(node, "height")?.expect("present"),
        ))
    }

    pub(super) fn edges(&self, node: XNode, key: &str) -> Result<Edges, Error> {
        let Some(s) = self.attr(node, key) else {
            return Ok(Edges::default());
        };
        let vals = s
            .split_whitespace()
            .map(|v| self.number(node, key, v))
            .collect::<Result<Vec<_>, _>>()?;
        // A negative margin pulls it over what is next to it.
        if key != "margin" && vals.iter().any(|v| *v < 0.0) {
            return Err(self.err(node, format!("{key} cannot be negative")));
        }
        Ok(match vals.as_slice() {
            [a] => Edges {
                top: *a,
                right: *a,
                bottom: *a,
                left: *a,
            },
            [v, h] => Edges {
                top: *v,
                right: *h,
                bottom: *v,
                left: *h,
            },
            [t, h, b] => Edges {
                top: *t,
                right: *h,
                bottom: *b,
                left: *h,
            },
            [t, r, b, l] => Edges {
                top: *t,
                right: *r,
                bottom: *b,
                left: *l,
            },
            _ => {
                return Err(self.err(
                    node,
                    format!("{key} takes 1 to 4 numbers, like CSS, not '{s}'"),
                ))
            }
        })
    }

    pub(super) fn hex(&self, node: XNode, s: &str) -> Result<[f32; 4], Error> {
        parse_hex(s).ok_or_else(|| {
            self.err(
                node,
                format!("invalid color '{s}'; use #rgb, #rgba, #rrggbb or #rrggbbaa"),
            )
        })
    }

    /// A color token, or one of Tailwind's colors.
    pub(super) fn token_color(&self, name: &str) -> Option<[f32; 4]> {
        let own = self.colors.get(name).copied();
        own.or_else(|| crate::palette::get(name))
    }

    /// A hex color or a `$color` token.
    pub(super) fn color(&self, node: XNode, s: &str) -> Result<[f32; 4], Error> {
        match s.trim().strip_prefix('$') {
            Some(name) => self
                .token_color(name)
                .ok_or_else(|| self.err(node, format!("undefined color token '${name}'"))),
            None => self.hex(node, s),
        }
    }

    pub(super) fn fill(&self, node: XNode, s: &str) -> Result<Fill, Error> {
        let v = s.trim();
        if v == "transparent" || v == "none" {
            return Ok(Fill::Solid([0.0; 4]));
        }
        if let Some(name) = v.strip_prefix('$') {
            if let Some(c) = self.token_color(name) {
                return Ok(Fill::Solid(c));
            }
            if let Some((a, b)) = self.grads.get(name) {
                return Ok(Fill::Gradient(*a, *b));
            }
            return Err(self.err(node, format!("undefined color or gradient token '${name}'")));
        }
        if let Some(inner) = v.strip_prefix("linear(").and_then(|r| r.strip_suffix(')')) {
            let mut parts: Vec<&str> = inner.split(',').collect();
            let (_, back) = gradient_way(v);
            if parts[0].trim().starts_with("to ") {
                parts.remove(0);
            }
            if let [a, b] = parts.as_slice() {
                let (a, b) = (self.color(node, a)?, self.color(node, b)?);
                return Ok(match back {
                    true => Fill::Gradient(b, a),
                    false => Fill::Gradient(a, b),
                });
            }
            return Err(self.err(
                node,
                format!("linear() takes two colors, like linear(#4f46e5, #7c3aed) or linear(to right, $accent, $info), not '{v}'"),
            ));
        }
        Ok(Fill::Solid(self.hex(node, v)?))
    }

    pub(super) fn shadow(&self, node: XNode, s: &str) -> Result<Shadow, Error> {
        let v = s.trim();
        if v == "none" {
            return Ok(Shadow::default());
        }
        if let Some(name) = v.strip_prefix('$') {
            return self
                .shadows
                .get(name)
                .copied()
                .or_else(|| utility::builtin_shadow(name))
                .ok_or_else(|| self.err(node, format!("undefined shadow token '${name}'")));
        }
        match v.split_whitespace().collect::<Vec<_>>().as_slice() {
            [x, y, blur, color] => Ok(Shadow {
                x: self.number(node, "shadow", x)?,
                y: self.number(node, "shadow", y)?,
                blur: self.number(node, "shadow", blur)?,
                color: self.color(node, color)?,
            }),
            _ => Err(self.err(
                node,
                format!("shadow must be 'none', a $token or 'x y blur color', not '{v}'"),
            )),
        }
    }

    /// A `:border`'s width and color, each following state on its own.
    pub(super) fn border_expr(
        &self,
        node: XNode,
        e: Expr,
        src: &str,
    ) -> Result<(Expr, Expr), Error> {
        Ok(match e {
            Expr::Str(s) => {
                let (w, c) = self.border(node, &s)?;
                (Expr::Num(w), Expr::Color(c))
            }
            Expr::Call(expr::Func::Border, mut args) => {
                let color = args.pop().expect("a width and a color");
                match args.pop() {
                    Some(Expr::Str(w)) => (Expr::Num(self.number(node, "border", &w)?), color),
                    _ => return Err(self.err(node, "a border's width must be written out, like '1 ' + color")),
                }
            }
            Expr::If(c, a, b) => {
                let (aw, ac) = self.border_expr(node, *a, src)?;
                let (bw, bc) = self.border_expr(node, *b, src)?;
                let pick = |a, b| Expr::If(c.clone(), Box::new(a), Box::new(b)).simplify();
                (pick(aw, bw), pick(ac, bc))
            }
            _ => return Err(self.err(
                node,
                format!("border must be 'none' or 'width color', like '1 #334155', or pick between those, not '{src}'"),
            )),
        })
    }

    /// The component and prop, as the app wrote them, whose bound value
    /// ended up in `src`.
    pub(super) fn bound_prop(&self, src: &str) -> Option<(String, String)> {
        let scope = Scope { cx: self };
        self.frames.iter().find_map(|f| {
            let follows = |p: &Prop| {
                src.contains(&p.expr)
                    && expr::parse(&p.expr, &scope).is_ok_and(|(e, _)| !e.is_const())
            };
            let (name, _) = f
                .props
                .iter()
                .filter(|(_, p)| follows(p))
                .max_by_key(|(n, p)| (p.expr.len(), std::cmp::Reverse(n.as_str())))?;
            Some((f.site.tag_name().name().to_string(), name.replace('_', "-")))
        })
    }

    /// Why `key` can't take the bound value `src`.
    pub(super) fn must_be_fixed(&self, key: &str, src: &str) -> String {
        match self.bound_prop(src) {
            Some((tag, prop)) => fixed_prop(&tag, &prop),
            None => format!("{key} can't follow state; only width, height, bg, border, radius, opacity, color, places, v-if and text can"),
        }
    }

    fn not_dynamic(&self, utils: &str, key: &str, cond: &str) -> String {
        match self.bound_prop(cond) {
            Some((tag, prop)) => fixed_prop(&tag, &prop),
            None => format!("'{utils}' sets {key}, which can't change with state; only bg, border, radius, opacity and text color can (use v-if for the rest)"),
        }
    }

    pub(super) fn border(&self, node: XNode, s: &str) -> Result<(f32, [f32; 4]), Error> {
        let v = s.trim();
        if v == "none" {
            return Ok((0.0, [0.0; 4]));
        }
        match v.split_whitespace().collect::<Vec<_>>().as_slice() {
            [w, color] => {
                let w = self.number(node, "border", w)?;
                if w < 0.0 {
                    return Err(self.err(node, "border width cannot be negative"));
                }
                Ok((w, self.color(node, color)?))
            }
            _ => Err(self.err(
                node,
                format!("border must be 'none' or 'width color', like '1 #334155', not '{v}'"),
            )),
        }
    }
}

/// For a prop that decides the shape of a component, given a value that changes.
fn fixed_prop(tag: &str, prop: &str) -> String {
    format!("<{tag}>'s '{prop}' can't change with state: it is settled when the app is built. Write a fixed value, or switch between two <{tag}>s with v-if and v-else")
}

/// Which way `linear(to right, a, b)` goes, as the renderer wants it, and
/// whether that is from `b` to `a`.
pub(super) fn gradient_way(fill: &str) -> (f32, bool) {
    let inner = fill.trim().strip_prefix("linear(").unwrap_or("");
    let to = inner.split(',').next().unwrap_or("").trim();
    // `bottom right` or `br`.
    let to = to.strip_prefix("to ").unwrap_or("b").trim();
    let short: String = match to.len() {
        1 | 2 => to.into(),
        _ => to
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .collect(),
    };
    match short.as_str() {
        "t" => (0.0, true),
        "r" => (6.0, false),
        "l" => (6.0, true),
        "br" => (7.0, false),
        "tl" => (7.0, true),
        "bl" => (8.0, false),
        "tr" => (8.0, true),
        _ => (0.0, false),
    }
}

/// `!e`.
pub(super) fn not(e: Expr) -> Expr {
    Expr::Not(Box::new(e))
}

/// `a && b`.
pub(super) fn and(a: Expr, b: Expr) -> Expr {
    Expr::Bin(expr::BinOp::And, Box::new(a), Box::new(b))
}

/// An attribute name as written: `@click`, `:bg`.
pub(super) fn decode(name: &str) -> String {
    let mut c = name.chars();
    let first = match c.next() {
        Some(EVENT) => "@",
        Some(BIND) => ":",
        Some(SLOT) => "#",
        _ => return name.replace(BIND, ":"),
    };
    first.to_string() + &c.as_str().replace(BIND, ":")
}

/// Whether a layout element takes this attribute (so it can fall through).
pub(super) fn is_element_attr(name: &str) -> bool {
    STYLE_ATTRS.contains(&name)
        || TEXT_STYLE_ATTRS.contains(&name)
        || ELEMENT_ATTRS.contains(&name)
        || INPUT_ATTRS.contains(&name)
        || INTERACTION_ATTRS.contains(&name)
        || name.starts_with("@keydown.")
}

/// `shift.ctrl.s` as the runtime names it: `ctrl.shift.s`.
pub(super) fn key_name(src: &str) -> Result<String, String> {
    let mut parts: Vec<&str> = src.split('.').collect();
    let base = parts.pop().unwrap_or_default();
    let one = base.len() == 1 && base.bytes().all(|b| b.is_ascii_alphanumeric());
    if !one && !KEYS.contains(&base) {
        return Err(format!(
            "'{base}' is not a key; the keys are a-z, 0-9, {}",
            KEYS.join(", ")
        ));
    }
    let known = ["ctrl", "alt", "shift"];
    if let Some(m) = parts.iter().find(|m| !known.contains(m)) {
        return Err(format!("'{m}' is not one of ctrl, alt and shift"));
    }
    let mut out = String::new();
    for m in known.iter().filter(|m| parts.contains(m)) {
        out.push_str(m);
        out.push('.');
    }
    Ok(out + &base.to_lowercase())
}

/// snake_case: a-z, 0-9 and _.
pub(super) fn valid_name(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && n != "_"
}

pub(super) fn fill_pair(f: Fill) -> ([f32; 4], [f32; 4]) {
    match f {
        Fill::Solid(c) => (c, c),
        Fill::Gradient(a, b) => (a, b),
    }
}

pub(super) fn binding(s: &str) -> Option<&str> {
    s.trim().strip_prefix('{').and_then(|r| r.strip_suffix('}'))
}

pub(super) fn is_token_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// `surface-2` -> `SURFACE_2`.
pub fn const_name(s: &str) -> String {
    s.to_ascii_uppercase().replace('-', "_")
}

/// Parses `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` into sRGB floats.
pub fn parse_hex(s: &str) -> Option<[f32; 4]> {
    let h = s.trim().strip_prefix('#')?;
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let nib = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|v| v * 17);
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let rgba = match h.len() {
        3 => [nib(0)?, nib(1)?, nib(2)?, 255],
        4 => [nib(0)?, nib(1)?, nib(2)?, nib(3)?],
        6 => [byte(0)?, byte(2)?, byte(4)?, 255],
        8 => [byte(0)?, byte(2)?, byte(4)?, byte(6)?],
        _ => return None,
    };
    Some(rgba.map(|v| v as f32 / 255.0))
}
