//! Components: `<component>` definitions, files used as components, and each
//! use site (props, slots, events and its own state).

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `<template #header>` -> `header`.
    pub(super) fn slot_name(&self, node: XNode) -> Option<String> {
        node.attributes()
            .find_map(|a| a.name().strip_prefix(SLOT).map(str::to_string))
    }

    /// `<component name="stat" props="label value tone=$accent">`: one root
    /// element. Inside, props are used by name: `{{ label }}`, `:bg="tone"`.
    pub(super) fn component(&mut self, node: XNode<'a, 'input>) -> Result<(), Error> {
        self.check_attrs(node, &["name", "props", "emits"])?;
        let name = self.required(node, "name")?;
        self.component_def(node, name)
    }

    /// The component an imported file's `<template>` defines: the file's
    /// name, so `components/process-row.rui` gives `<process-row>`.
    pub(super) fn file_component(&self, node: XNode) -> String {
        let path = &self.paths[self.doc_of(node)];
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// A component from `node` (a `<component>` or a file's `<template>`):
    /// its `props` and its one root element.
    pub(super) fn component_def(
        &mut self,
        node: XNode<'a, 'input>,
        name: String,
    ) -> Result<(), Error> {
        if node.has_tag_name("template") {
            self.check_attrs(node, &["props", "emits"])?;
        }
        self.check_stray_text(node)?;
        let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
        if !ok {
            return Err(self.err(
                node,
                format!(
                    "component name '{name}' must be lowercase: a-z, 0-9, - and _{}",
                    if node.has_tag_name("template") {
                        " (it is the file's name)"
                    } else {
                        ""
                    }
                ),
            ));
        }
        if self.overridden(node, "component", &name) {
            return Ok(());
        }
        if BUILTIN_TAGS.contains(&name.as_str()) || ["state", "store"].contains(&name.as_str()) {
            return Err(self.err(
                node,
                format!("<{name}> is a built-in element; pick another component name"),
            ));
        }
        if self.components.contains_key(&name) {
            return Err(self.err(node, format!("component '{name}' is declared twice")));
        }
        let declared = self.declared.get(&name).cloned().unwrap_or_default();
        let mut props: Vec<(String, Option<String>)> = Vec::new();
        let mut types = HashMap::new();
        if let Some(fields) = &declared.props {
            if node.attribute("props").is_some() {
                return Err(self.err(node, format!("component '{name}' declares its props in #[derive(rui::Props)]; drop props=\"...\" here")));
            }
            for f in fields {
                // As in Vue, a bool prop without a default is false; but
                // `model` is what v-model binds, so it is always needed.
                let flag = f.ty == RustTy::Bool && f.name != "model";
                let default = f.default.clone().or(flag.then(|| "false".to_string()));
                props.push((f.name.clone(), default));
                types.insert(f.name.clone(), f.ty.clone());
            }
        }
        for p in node.attribute("props").unwrap_or("").split_whitespace() {
            let (n, d) = match p.split_once('=') {
                Some((n, d)) => (n, Some(d.to_string())),
                None => (p, None),
            };
            let n = n.replace('-', "_");
            if props.iter().any(|(x, _)| *x == n) {
                return Err(self.err(node, format!("prop '{n}' is listed twice")));
            }
            self.check_rust_name(node, &n, "prop")?;
            props.push((n, d));
        }
        let mut kids = node
            .children()
            .filter(|k| k.is_element() && !k.has_tag_name("rscript"));
        let (Some(root), None) = (kids.next(), kids.next()) else {
            return Err(self.err(
                node,
                format!("component '{name}' holds exactly one element: its root"),
            ));
        };
        // The old `{@prop}` spelling: say what to write now.
        for d in root.descendants() {
            let texts = d
                .attributes()
                .map(|a| a.value())
                .chain(d.is_text().then(|| d.text()).flatten());
            for t in texts {
                if t.contains("{@") || (t.contains('@') && t.contains('{') && !d.is_text()) {
                    let at = if d.is_text() {
                        d.parent().unwrap_or(d)
                    } else {
                        d
                    };
                    return Err(self.err(at, "props are used by name now: {{ label }} in text, :bg=\"tone\" in attributes"));
                }
            }
        }
        if declared.emits.is_some() && node.attribute("emits").is_some() {
            return Err(self.err(node, format!("component '{name}' declares its events in #[derive(rui::Emits)]; drop emits=\"...\" here")));
        }
        let emits = declared.emits.clone().unwrap_or_else(|| {
            node.attribute("emits")
                .unwrap_or("")
                .split_whitespace()
                .map(|e| rust::Event {
                    name: e.to_string(),
                    value: None,
                })
                .collect()
        });
        for e in emits.iter().map(|e| e.name.as_str()) {
            if !e
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                return Err(self.err(
                    node,
                    format!("event name '{e}' must be lowercase: a-z, 0-9 and -"),
                ));
            }
            if ["click", "submit", "change"].contains(&e) {
                return Err(self.err(
                    node,
                    format!(
                        "'{e}' is a built-in event; @{e} at the use site already goes on the root"
                    ),
                ));
            }
        }
        self.components.insert(
            name,
            ComponentDef {
                root,
                props,
                types,
                emits,
            },
        );
        Ok(())
    }

    /// A value written as text for a typed prop: `size="12"` for a number,
    /// `flat` / `flat="true"` for a bool.
    fn check_prop_value(
        &self,
        node: XNode,
        tag: &str,
        attr: &str,
        v: &str,
        ty: &RustTy,
    ) -> Result<(), Error> {
        let ok = match ty {
            RustTy::Num { .. } => v.parse::<f32>().is_ok(),
            RustTy::Bool => ["", "true", "false"].contains(&v),
            _ => true,
        };
        if ok {
            return Ok(());
        }
        let want = if matches!(ty, RustTy::Bool) {
            format!("true or false (or just `{attr}`)")
        } else {
            "a number".to_string()
        };
        Err(self.err(
            node,
            format!("<{tag}> prop '{attr}' takes {want}, not \"{v}\"; bind an expression with :{attr}=\"...\""),
        ))
    }

    /// `<stat label="CPU" :value="sys.cpu" @click="sys.reset">children</stat>`
    pub(super) fn use_component(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        let tag = node.tag_name().name();
        let Some(def) = self.components.get(tag) else {
            let hint = if DECL_TAGS.contains(&tag) || BUILTIN_TAGS.contains(&tag) {
                format!("<{tag}> cannot be used here")
            } else {
                format!("unknown element <{tag}>; expected row, col, box, text or a <component>")
            };
            return Err(self.err(node, hint));
        };
        let (root, declared, emits) = (def.root, def.props.clone(), def.emits.clone());
        let types = def.types.clone();
        let mut events = HashMap::new();
        if self.frames.len() >= MAX_DEPTH {
            return Err(self.err(
                node,
                format!(
                    "component '{tag}' is nested more than {MAX_DEPTH} deep; does it use itself?"
                ),
            ));
        }
        let mut props = HashMap::new();
        let mut fallthrough = Vec::new();
        for a in self.attrs(node) {
            let base = a.name.strip_prefix(':').unwrap_or(&a.name);
            if [
                "v-if",
                "v-else-if",
                "v-else",
                "v-show",
                "v-for",
                "virtual",
                "key",
                "no-ripple",
                "no-animation",
            ]
            .contains(&base)
            {
                continue; // the use site's own
            }
            let event = a.name.strip_prefix('@');
            if let Some(ev) = event.and_then(|e| emits.iter().find(|x| x.name == e)) {
                // Parsed here, where its names mean what the use site means.
                let value = if a.outer {
                    a.value.clone()
                } else {
                    self.sub(&a.value)
                };
                let payload = ev.value.as_ref().and_then(var_type).map(|(ty, _)| {
                    let n = self.handlers.get() + 1;
                    self.handlers.set(n);
                    Payload { n, ty }
                });
                let around = self.payload.replace(payload);
                let action = self.action(node, &a.name, &value);
                self.payload.set(around);
                let handler = Handler {
                    action: action?,
                    value: payload,
                };
                events.insert(ev.name.clone(), handler);
                continue;
            }
            // `v-model` binds the prop `model`; `v-model:title`, `title`.
            let named = base.strip_prefix("v-model:");
            let base = named.unwrap_or(base);
            let model = named.is_some() || base == "v-model";
            let prop = if base == "v-model" {
                "model".to_string()
            } else {
                base.replace('-', "_")
            };
            if !declared.iter().any(|(p, _)| *p == prop) {
                // Not a prop: it goes on the component's root element, as in Vue.
                if let Some(ev) = base.strip_prefix('@').filter(|_| !is_element_attr(base)) {
                    let events = if emits.is_empty() {
                        "it emits none".to_string()
                    } else {
                        format!("its events are: {}", event_names(&emits))
                    };
                    return Err(self.err(
                        node,
                        format!("component '{tag}' has no event '{ev}'; {events} (and @click goes on its root)"),
                    ));
                }
                if named.is_some() || !is_element_attr(base) {
                    let list: Vec<&str> = declared.iter().map(|(p, _)| p.as_str()).collect();
                    return Err(self.err(
                        node,
                        format!(
                            "component '{tag}' has no prop '{base}'; its props are: {}",
                            if list.is_empty() {
                                "(none)".into()
                            } else {
                                list.join(", ")
                            }
                        ),
                    ));
                }
                let dynamic = a.name.starts_with([':', '@']) || a.name.starts_with("v-");
                if !dynamic && !a.outer {
                    self.check_static(node, &a)?;
                }
                let value = if dynamic && !a.outer {
                    self.localize(&self.sub(&a.value))
                } else {
                    a.value.clone()
                };
                let action = match (&a.action, a.name.starts_with('@')) {
                    (Some(act), _) => Some(self.after_own(node, &a.name, act.clone())?),
                    (None, true) => Some(self.action(node, &a.name, &value)?),
                    (None, false) => None,
                };
                fallthrough.push(Attr {
                    name: a.name.clone(),
                    value,
                    outer: true,
                    action,
                });
                continue;
            }
            let p = if a.name.starts_with(':') || model {
                let expr = if a.outer {
                    a.value.clone()
                } else {
                    self.localize(&self.sub(&a.value))
                };
                // A number for a text prop is written out, as `{{ n }}` is.
                let text = !model && matches!(types.get(&prop), Some(RustTy::Text { .. }));
                let number = || {
                    let e = expr::parse(&expr, &Scope { cx: self });
                    matches!(e, Ok((_, VarType::F32)))
                };
                let expr = match text && number() {
                    true => format!("('' + ({expr}))"),
                    false => expr,
                };
                Prop { expr, text: None }
            } else {
                self.check_static(node, &a)?;
                let default = declared
                    .iter()
                    .find(|(p, _)| *p == prop)
                    .and_then(|(_, d)| d.as_deref());
                let v = a.value.trim();
                if let Some(ty) = types.get(&prop) {
                    self.check_prop_value(node, tag, &a.name, v, ty)?;
                }
                if v.is_empty() && matches!(default, Some("true" | "false")) {
                    // A bare flag, as in Quasar: <btn flat/>.
                    literal_prop("true")
                } else if COLOR_PROPS.contains(&prop.as_str()) && self.token_color(v).is_some() {
                    // color="primary": the token, without the $.
                    literal_prop(&format!("${v}"))
                } else {
                    literal_prop(&a.value)
                }
            };
            props.insert(prop, p);
        }
        for (p, d) in &declared {
            if !props.contains_key(p) {
                match d {
                    Some(d) => {
                        props.insert(p.clone(), literal_prop(d));
                    }
                    None => {
                        let how = if p == "model" {
                            "v-model=\"store.field\"".to_string()
                        } else {
                            format!("{p}=\"...\" or :{p}=\"...\"")
                        };
                        return Err(self.err(node, format!("component '{tag}' needs {how}")));
                    }
                }
            }
        }
        let local = match self.local_stores.get(tag).cloned() {
            None => None,
            Some(st) => {
                // Inside v-for: one copy of the state per row slot.
                let rows = match &self.alias {
                    None => None,
                    Some(a) => {
                        if self.in_virtual || self.for_node.is_some_and(|n| self.has(n, "virtual"))
                        {
                            return Err(self.err(node, format!("<{tag}> has its own state, so it can't be in a virtual list's rows (they show different items as you scroll); keep the state in the item")));
                        }
                        if st
                            .fields
                            .iter()
                            .any(|f| f.public && matches!(f.ty, RustTy::List(_)))
                        {
                            return Err(self.err(node, format!("<{tag}> has a list in its state, so v-for can't repeat it yet; keep the list in the item")));
                        }
                        let l = &self.lists[a.list];
                        let count = l.max * l.parent.map_or(1, |p| self.lists[p].max);
                        Some((a.list, count))
                    }
                };
                // Named by its id, so Rust can reach it (`ui.wifi`); else <tag>_<n>.
                let name = match node.attribute("id") {
                    Some(id) => id.to_string(),
                    None => {
                        let base = tag.replace('-', "_");
                        let n = self.instances.entry(base.clone()).or_insert(0);
                        *n += 1;
                        format!("{base}_{n}")
                    }
                };
                if self.stores.iter().any(|s| s.name == name) {
                    return Err(self.err(
                        node,
                        format!("'{name}' is already a store; give this <{tag}> another id"),
                    ));
                }
                for (p, _) in &declared {
                    if st.fields.iter().any(|f| f.name == *p)
                        || st.methods.iter().any(|m| m.name == *p)
                    {
                        return Err(self.err(node, format!("component '{tag}': prop '{p}' has the name of a member of {}; rename one", st.name)));
                    }
                }
                Some(self.instantiate(&st, name, rows).map_err(|e| match e {
                    Error::Schema { message, .. } => self.err(node, message),
                    e => e,
                })?)
            }
        };
        self.frames.push(Frame {
            props,
            site: node,
            // Nothing is drawn for an <overlay> itself: @click, class, ...
            // go on what it shows.
            root: match root.has_tag_name("overlay") {
                true => root.children().find(XNode::is_element).unwrap_or(root),
                false => root,
            },
            fallthrough,
            local,
            emits,
            events,
        });
        let before = self.overlays.len();
        let r = self.node(root, clip, flow).and_then(|mut n| {
            // The root's own v-if / v-show, with this use's props.
            for key in ["v-if", "v-show"] {
                if root.attribute(key).is_none() {
                    continue;
                }
                let c = self.cond(root, key)?;
                if c.fold() == Some(Expr::Bool(true)) {
                    continue;
                }
                if !root.has_tag_name("overlay") {
                    self.show_overlays(before, &c);
                }
                n.show = Some(match n.show.take() {
                    Some(inner) => and(c, inner),
                    None => c,
                });
            }
            if root.attribute("v-else").is_some() || root.attribute("v-else-if").is_some() {
                return Err(self.err(root, "a component's root can't have v-else; use v-if"));
            }
            Ok(n)
        });
        self.frames.pop();
        r
    }
}

/// `saved, value-changed`, for messages.
pub(super) fn event_names(events: &[rust::Event]) -> String {
    let names: Vec<&str> = events.iter().map(|e| e.name.as_str()).collect();
    names.join(", ")
}

/// A prop given as text: a literal expression for it.
pub(super) fn literal_prop(t: &str) -> Prop {
    let s = t.trim();
    let literal = s.strip_prefix('$').is_some_and(is_token_name)
        || parse_hex(s).is_some()
        || (!s.starts_with('+') && s.parse::<f32>().is_ok_and(f32::is_finite))
        || s == "true"
        || s == "false";
    let expr = if literal {
        s.to_string()
    } else {
        format!("'{}'", t.replace('\\', "\\\\").replace('\'', "\\'"))
    };
    Prop {
        expr,
        text: Some(t.to_string()),
    }
}

/// Where `}}` closes `{{`, in `s` (just after the `{{`): outside strings
/// and braces of its own.
pub(super) fn close_of(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let (mut depth, mut quoted, mut i) = (0i32, false, 0);
    while i < b.len() {
        match b[i] {
            b'\\' if quoted => i += 1,
            b'\'' => quoted = !quoted,
            b'{' if !quoted => depth += 1,
            b'}' if !quoted && depth > 0 => depth -= 1,
            b'}' if !quoted && b.get(i + 1) == Some(&b'}') => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Replaces the props named in an expression with their values: a name on
/// its own (not after `.`, `$` or `#`, not called) becomes the value, in
/// parentheses unless it is a plain path.
pub(super) fn subst_props(s: &str, props: &HashMap<String, Prop>) -> String {
    subst_words(s, props, false)
}

/// Like `subst_props`; with `calls`, a word followed by `(` is replaced too
/// (a component's own methods).
pub(super) fn subst_words(s: &str, props: &HashMap<String, Prop>, calls: bool) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'\'' {
            let start = i;
            i += 1;
            while i < b.len() && b[i] != b'\'' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            out.push_str(&s[start..i]);
            continue;
        }
        if c == b'$' || c == b'#' {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-' || b[i] == b'_') {
                i += 1;
            }
            out.push_str(&s[start..i]);
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                i += 1;
            }
            out.push_str(&s[start..i]);
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &s[start..i];
            let after_dot = s[..start].trim_end().ends_with('.');
            let called = s[i..].trim_start().starts_with('(');
            match props.get(word) {
                Some(p) if !after_dot && (calls || !called) => {
                    let path = !p.expr.is_empty()
                        && p.expr
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.');
                    if path {
                        out.push_str(&p.expr);
                    } else {
                        out.push('(');
                        out.push_str(&p.expr);
                        out.push(')');
                    }
                }
                _ => out.push_str(word),
            }
            continue;
        }
        let ch = s[i..].chars().next().expect("in bounds");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
