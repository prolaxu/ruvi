//! Components: `<component>` definitions, files used as components, and each
//! use site (props, events and its own state). What fills its slots is in
//! `slots`.

use super::document::camel;
use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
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
                return Err(self.err(node, format!("component '{name}' declares its props in #[derive(ruvi::Props)]; drop props=\"...\" here")));
            }
            for f in fields {
                // As in Vue, a bool prop without a default is false; but
                // `model` is what v-model binds, so it is always needed.
                let flag = f.ty == RustTy::Bool && f.name != "model";
                let empty = match &f.ty {
                    RustTy::Option(t) => Some(empty_value(t).to_string()),
                    _ => flag.then(|| "false".to_string()),
                };
                let default = f.default.clone().or(empty);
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
            return Err(self.err(node, format!("component '{name}' declares its events in #[derive(ruvi::Emits)]; drop emits=\"...\" here")));
        }
        let emits = declared.emits.clone().unwrap_or_else(|| {
            node.attribute("emits")
                .unwrap_or("")
                .split_whitespace()
                .map(|e| rust::Event {
                    name: e.to_string(),
                    values: Vec::new(),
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
            // `@change` is an event of a text box; a slider sends its own.
            let mut attrs = node.children().flat_map(|root| root.attributes());
            let mut edits = || attrs.any(|a| decode(a.name()).starts_with("v-model"));
            if e == "click" || ["submit", "change"].contains(&e) && edits() {
                return Err(self.err(
                    node,
                    format!(
                        "'{e}' is a built-in event; @{e} at the use site already goes on the root"
                    ),
                ));
            }
        }
        for (p, ty) in &types {
            let RustTy::Option(inner) = ty else { continue };
            if var_type(inner).is_none() && !matches!(**inner, RustTy::List(_)) {
                return Err(self.err(node, format!("component '{name}': prop '{p}' can be an Option of a number, bool, String, ruvi::Color or a Vec")));
            }
        }
        let sets = sets(root, &props);
        let slots = self.slots_of(&name, root)?;
        let mut from = HashMap::new();
        for f in declared
            .props
            .iter()
            .flatten()
            .filter(|f| !f.from.is_empty())
        {
            if sets.contains(&f.name) {
                return Err(self.prop_err(node, f, format!("component '{name}' changes its prop '{}', so it can't take it from another", f.name)));
            }
            from.insert(f.name.clone(), f.from.clone());
        }
        let fields = declared.props.iter().flatten();
        let each = fields.filter_map(|f| Some((f.name.clone(), f.each.clone()?)));
        let each = each.collect();
        let starts = declared.props.iter().flatten().filter(|f| f.start);
        let starts = starts.map(|f| f.name.clone()).collect();
        self.components.insert(
            name,
            ComponentDef {
                root,
                props,
                types,
                emits,
                sets,
                slots,
                from,
                each,
                starts,
            },
        );
        Ok(())
    }

    /// A value written as text for a typed prop: `size="12"` for a number,
    /// `flat` / `flat="true"` for a bool.
    pub(super) fn check_prop_value(
        &self,
        node: XNode,
        tag: &str,
        attr: &str,
        v: &str,
        ty: &RustTy,
    ) -> Result<(), Error> {
        if matches!(ty, RustTy::Color) {
            let fixed = v.starts_with(['$', '#'])
                || v.starts_with("linear(")
                || v.starts_with(expr::LIGHT_DARK);
            if fixed || ["", "transparent"].contains(&v) || self.token_color(v).is_some() {
                return Ok(());
            }
            let hint = utility::hint(v, self.colors.keys().map(String::as_str));
            return Err(self.err(
                node,
                format!("<{tag}> prop '{attr}' takes a color, like #ff8800 or the name of a color token, not \"{v}\"{hint}"),
            ));
        }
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

    /// Prop `name` written as text. For a color, a token needs no `$`:
    /// `color="primary"`.
    fn given_text(&self, name: &str, ty: Option<&RustTy>, text: &str) -> Prop {
        let color = matches!(ty.map(given_type), Some(RustTy::Color));
        match text.trim() {
            t if (color || COLOR_PROPS.contains(&name)) && self.token_color(t).is_some() => {
                literal_prop(&format!("${t}"))
            }
            // `value="1"` for a String is the text 1.
            t if matches!(ty.map(given_type), Some(RustTy::Text { .. }))
                && !t.starts_with(['$', '#']) =>
            {
                Prop {
                    text: Some(text.to_string()),
                    ..Prop::bound(quoted(text))
                }
            }
            _ => literal_prop(text),
        }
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
            } else if crate::kit::component("ruvi:kit", tag).is_some() {
                format!("<{tag}> is in ruvi's kit: import {{ {tag} }} from \"ruvi:kit\"; at the top of an <rscript>")
            } else {
                let known = self.components.keys().map(String::as_str);
                let hint = utility::hint(tag, known.chain(BUILTIN_TAGS.iter().copied()));
                format!(
                    "unknown element <{tag}>; expected row, col, box, text or a <component>{hint}"
                )
            };
            return Err(self.err(node, hint));
        };
        let (root, mut declared, emits) = (def.root, def.props.clone(), def.emits.clone());
        let app = self.defaults.get(tag).cloned().unwrap_or_default();
        for (p, d) in &mut declared {
            if let Some(v) = app.get(p) {
                *d = Some(v.clone());
            }
        }
        let types = def.types.clone();
        let sets = def.sets.clone();
        let from = def.from.clone();
        let each = def.each.clone();
        let slots = self.given_slots(node, tag, &def.slots)?;
        let mut events = HashMap::new();
        // `@update:title` handlers: the attribute, the prop and the source.
        let mut updates: Vec<(String, String, String)> = Vec::new();
        if self.frames.len() >= MAX_DEPTH {
            return Err(self.err(
                node,
                format!(
                    "component '{tag}' is nested more than {MAX_DEPTH} deep; does it use itself?"
                ),
            ));
        }
        let unknown = |e: &&rust::Event| e.values.iter().any(|t| self.val_type(t).is_none());
        if let Some(e) = emits.iter().find(unknown) {
            return Err(self.err(node, format!("<{tag}>'s event '{}' can't carry that; its values are numbers, bools, String, ruvi::Color or a list's items, like Picked(i32)", e.name)));
        }
        let mut props = HashMap::new();
        let mut fallthrough = Vec::new();
        // `rules` and `lazy-rules`.
        let (mut rules, mut lazy) = (None, String::from("false"));
        // `rules="$rules"`: there may be none.
        let mut handed = false;
        // A `:class` as it is: it adds up with the root's own.
        for a in self.plain_attrs(node) {
            let base = a.name.strip_prefix(':').unwrap_or(&a.name);
            if [
                "v-if",
                "v-else-if",
                "v-else",
                "v-show",
                "v-for",
                "virtual",
                "v-by",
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
                let types = ev.values.iter().filter_map(|t| self.val_type(t));
                let types = types.collect();
                let handler = self.handler(node, &a.name, &value, types)?;
                events.insert(ev.name.clone(), handler);
                continue;
            }
            if let Some(name) = event.and_then(|e| e.strip_prefix("update:")) {
                let prop = name.replace('-', "_");
                if declared.iter().any(|(p, _)| *p == prop) {
                    updates.push((a.name.clone(), prop, self.sub(&a.value)));
                    continue;
                }
                return Err(self.err(
                    node,
                    format!(
                        "component '{tag}' has no prop '{name}' for {} to follow{}",
                        a.name,
                        utility::hint(&prop, declared.iter().map(|(p, _)| p.as_str()))
                    ),
                ));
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
            let is_prop = declared.iter().any(|(p, _)| *p == prop);
            if base == "rules" && !is_prop && !a.outer && a.value.trim() == "$rules" {
                let Some(f) = self.frames.last() else {
                    return Err(self.err(
                        node,
                        "$rules are those that a component is given; here is none around",
                    ));
                };
                handed = true;
                if let Some((r, l)) = f.rules.clone() {
                    (rules, lazy) = (Some(r), l);
                }
                continue;
            }
            if base == "rules" && !is_prop {
                rules = Some(match a.outer {
                    true => a.value.clone(),
                    false => self.rules_given(&a.value),
                });
                continue;
            }
            if base == "lazy-rules" && !is_prop {
                lazy = match a.value.trim().trim_matches('\'') {
                    "" | "true" => "true".into(),
                    v @ ("false" | "ondemand") => v.into(),
                    v => {
                        return Err(self.err(
                            node,
                            format!("lazy-rules takes no value, or ondemand, not '{v}'"),
                        ))
                    }
                };
                continue;
            }
            if !is_prop {
                // Not a prop: it goes on the component's root element, as in Vue.
                if let Some(ev) = base.strip_prefix('@').filter(|_| !is_element_attr(base)) {
                    let own = INTERACTION_ATTRS.iter().chain(WATCH_ATTRS);
                    let own = own.chain(GESTURE_ATTRS);
                    let own = own.filter_map(|a| a.strip_prefix('@'));
                    let hint = utility::hint(ev, emits.iter().map(|e| e.name.as_str()).chain(own));
                    let events = if emits.is_empty() {
                        "it emits none".to_string()
                    } else {
                        format!("its events are: {}", event_names(&emits))
                    };
                    return Err(self.err(
                        node,
                        format!("component '{tag}' has no event '{ev}'; {events} (and @click goes on its root){hint}"),
                    ));
                }
                if named.is_some() || !is_element_attr(base) {
                    // As they are written here: `icon-right`.
                    let list: Vec<String> =
                        declared.iter().map(|(p, _)| p.replace('_', "-")).collect();
                    let attrs = element_attrs().filter(|_| named.is_none());
                    let mut names: Vec<&str> = list.iter().map(String::as_str).collect();
                    for a in attrs {
                        names.push(a);
                    }
                    let hint = utility::hint(base, names);
                    return Err(self.err(
                        node,
                        format!(
                            "component '{tag}' has no prop '{base}'; its props are: {}{hint}",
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
                let value = match dynamic && !a.outer {
                    true if model => self.localize(&self.sub_model(&a.value)),
                    true => self.localize(&self.sub(&a.value)),
                    false => a.value.clone(),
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
                    trim: a.trim,
                    action,
                });
                continue;
            }
            let p = if model {
                let src = match a.outer {
                    true => a.value.clone(),
                    false => self.localize(&self.sub_model(&a.value)),
                };
                let (mut writer, expr) = self.writer(node, &a.name, &src)?;
                writer.trim |= a.trim;
                let bound = self.check_bound(node, tag, &a, types.get(&prop), &expr, true)?;
                if writer.trim && self.type_of(&expr) != Some(VarType::String) {
                    return Err(self.err(node, format!("{}.trim is for text", a.name)));
                }
                Prop {
                    writer: Some(writer),
                    ..Prop::bound(bound)
                }
            } else if a.name.starts_with(':') {
                // An optional prop passed on without a value: not given here
                // either.
                let own = self.frames.last().filter(|_| !a.outer);
                if own
                    .and_then(|f| f.props.get(a.value.trim()))
                    .is_some_and(|p| p.missing == Some(true))
                    && declared.iter().any(|(p, d)| *p == prop && d.is_some())
                {
                    continue;
                }
                let expr = if a.outer {
                    a.value.clone()
                } else {
                    self.localize(&self.sub(&a.value))
                };
                Prop::bound(self.check_bound(node, tag, &a, types.get(&prop), &expr, false)?)
            } else {
                self.check_static(node, &a)?;
                let default = declared
                    .iter()
                    .find(|(p, _)| *p == prop)
                    .and_then(|(_, d)| d.as_deref());
                let v = a.value.trim();
                if let Some(ty) = types.get(&prop) {
                    self.check_prop_value(node, tag, &a.name, v, given_type(ty))?;
                }
                if v.is_empty() && matches!(default, Some("true" | "false")) {
                    // A bare flag, as in Quasar: <btn flat/>.
                    literal_prop("true")
                } else {
                    self.given_text(&prop, types.get(&prop), &a.value)
                }
            };
            let optional = matches!(types.get(&prop), Some(RustTy::Option(_)));
            props.insert(
                prop,
                Prop {
                    missing: optional.then_some(false),
                    ..p
                },
            );
        }
        for (p, (of, attr)) in &each {
            if !props.contains_key(p) {
                let text = self.each_given(slots.get("default").copied(), of, attr)?;
                props.insert(p.clone(), Prop::bound(text));
            }
        }
        for (p, tags) in &from {
            if !props.contains_key(p) {
                props.extend(
                    self.taken_from_around(p, tags, types.get(p))
                        .map(|v| (p.clone(), v)),
                );
            }
        }
        self.own_props(node, tag, &declared, &types, &sets, &mut props)?;
        for (p, d) in &declared {
            if !props.contains_key(p) {
                match d {
                    Some(d) => {
                        // One from the app's `<defaults>` is as good as given.
                        let optional = matches!(types.get(p), Some(RustTy::Option(_)));
                        let given = Prop {
                            missing: optional.then_some(!app.contains_key(p)),
                            ..self.given_text(p, types.get(p), d)
                        };
                        props.insert(p.clone(), given);
                    }
                    None => {
                        let how = if p == "model" {
                            "v-model=\"store.field\"".to_string()
                        } else {
                            let p = p.replace('_', "-");
                            format!("{p}=\"...\" or :{p}=\"...\"")
                        };
                        return Err(self.err(node, format!("component '{tag}' needs {how}")));
                    }
                }
            }
        }
        // As in Vue: each change of the prop goes to its `@update:` handler.
        for (attr, prop, src) in updates {
            let p = props.get_mut(&prop).expect("a declared prop");
            let Some(ty) = self.type_of(&p.expr) else {
                return Err(self.err(
                    node,
                    format!(
                        "{attr}: '{prop}' is a list or an item, which a component can't replace"
                    ),
                ));
            };
            let h = self.handler(node, &attr, &src, vec![ValTy::Is(ty)])?;
            p.writer.get_or_insert_default().updates.push(h);
        }
        let mut check = None;
        if rules.is_none() && lazy != "false" && !handed {
            return Err(self.err(
                node,
                "lazy-rules says when the rules are looked at; there are none: rules=\"required\"",
            ));
        }
        let handed_on = |d: XNode| {
            let mut all = d.attributes().map(|a| (decode(a.name()), a.value().trim()));
            all.any(|(n, v)| n.trim_start_matches(':') == "rules" && v == "$rules")
        };
        let mut passed = None;
        if rules.is_some() && root.descendants().any(handed_on) {
            passed = rules.take().map(|r| (r, lazy.clone()));
        }
        if let Some(rules) = rules {
            let has = |p: &str| declared.iter().any(|(d, _)| *d == p);
            let holds = has("model") || has("files"); // <uploader>
            if holds && has("error") && has("error_message") {
                check = Some(self.rules(node, tag, &rules, &lazy, &mut props, &mut events)?);
            } else if self.components.contains_key(root.tag_name().name()) {
                // For the field it is made of.
                let mut pass = |name: &str, value: String| {
                    fallthrough.push(Attr {
                        name: name.into(),
                        value,
                        outer: true,
                        trim: false,
                        action: None,
                    });
                };
                pass(":rules", rules);
                pass(":lazy-rules", lazy);
            } else {
                return Err(self.err(node, format!("<{tag}> can't have rules: it has no props model, error and error_message to show what is wrong with")));
            }
        }
        let local = match self.local_stores.get(tag).cloned() {
            None => None,
            Some(st) => {
                // Inside v-for: one copy of the state per row slot.
                let rows = match &self.alias {
                    None => None,
                    Some(a) => {
                        if self.in_virtual || self.for_virtual() {
                            return Err(self.err(node, format!("<{tag}> has its own state, so it can't be in a virtual list's rows (they show different items as you scroll); keep the state in the item")));
                        }
                        Some((a.list, self.rows_of(a.list)))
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
                let taken = self.stores.iter().any(|s| s.name == name);
                if taken && self.again == 0 {
                    return Err(self.err(
                        node,
                        format!("'{name}' is already a store; give this <{tag}> another id"),
                    ));
                }
                if st.methods.iter().any(|m| m.name == name) {
                    return Err(self.err(
                        node,
                        format!("<{tag}> has something called '{name}' itself; give it another id"),
                    ));
                }
                for (p, _) in &declared {
                    if st.fields.iter().any(|f| f.name == *p)
                        || st.methods.iter().any(|m| m.name == *p)
                    {
                        return Err(self.err(node, format!("component '{tag}': prop '{p}' has the name of a member of {}; rename one", st.name)));
                    }
                }
                let (name, there) = self.state_again(name, rows);
                match there {
                    Some(s) => Some(s),
                    None => Some(self.instantiate(&st, name, rows).map_err(|e| match e {
                        Error::Schema { message, .. } => self.err(node, message),
                        e => e,
                    })?),
                }
            }
        };
        self.used += 1;
        // For `#[ruvi(from = "...")]` in what it holds: its state too.
        let mut gives = HashMap::new();
        if let Some(s) = local {
            self.members(s, &mut gives);
        }
        gives.extend(props.clone());
        self.around.push((tag.to_string(), gives));
        self.frames.push(Frame {
            slots,
            rules: passed,
            id: self.used,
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
        let before = self.overlays_so_far();
        let first_box = self.boxes.len();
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
        self.around.pop();
        if let (Some(k), true) = (check, r.is_ok()) {
            self.field_done(node, k, first_box, before)?;
        }
        r
    }
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// A use site's handler `attr` of an event that carries `types`. Parsed
    /// here, where its names mean what the use site means.
    pub(super) fn handler(
        &self,
        node: XNode,
        attr: &str,
        src: &str,
        types: Vec<ValTy>,
    ) -> Result<Handler, Error> {
        let number = |ty| {
            let n = self.handlers.get() + 1;
            self.handlers.set(n);
            Payload { n, ty }
        };
        let values: Vec<Payload> = types.into_iter().map(number).collect();
        let around = self.payload.replace(values.clone());
        let action = self.action(node, attr, src);
        self.payload.replace(around);
        Ok(Handler {
            action: action?,
            values,
        })
    }

    fn type_of(&self, src: &str) -> Option<VarType> {
        Some(expr::parse(src, &Scope { cx: self }).ok()?.1)
    }

    /// Checks what `:title="expr"` or (`model`) `v-model:title` gives a prop
    /// against its declared type. The value: a number for a text prop is
    /// written out, as `{{ n }}` is.
    fn check_bound(
        &self,
        node: XNode,
        tag: &str,
        a: &Attr,
        ty: Option<&RustTy>,
        src: &str,
        model: bool,
    ) -> Result<String, Error> {
        let Some(ty) = ty.map(given_type) else {
            return Ok(src.to_string());
        };
        let (name, written) = (&a.name, a.value.trim());
        // In a message, a prop of the component around stays its name.
        let fail = |m: String| Err(self.err(node, format!("<{tag}> {name}: {m}")));
        let (item, list) = match ty {
            RustTy::List(item) => (item, true),
            RustTy::Named(item) => (item, false),
            _ => {
                let Some((want, _)) = var_type(ty) else {
                    return fail("this prop's type can't be used; a prop is a number, bool, String, ruvi::Color, a list's item or a Vec of them".into());
                };
                let token = src.trim().strip_prefix('$');
                if want == VarType::Color && token.is_some_and(|t| self.grads.contains_key(t)) {
                    return Ok(src.to_string());
                }
                return match expr::parse(src, &Scope { cx: self }) {
                    Err(m) => fail(m),
                    Ok((_, have)) if have == want => Ok(src.to_string()),
                    Ok((_, VarType::F32)) if want == VarType::String && !model => {
                        Ok(format!("('' + ({src}))"))
                    }
                    Ok((_, have)) => fail(format!(
                        "this prop is a {}, but '{written}' is a {}",
                        want.name(),
                        have.name()
                    )),
                };
            }
        };
        if list && item == "_" {
            return match self.list_items(src) {
                Some(_) => Ok(src.to_string()),
                None => fail(format!(
                    "this prop takes a list, like store.items, not '{written}'"
                )),
            };
        }
        if !self.structs.iter().any(|s| s.name == *item) {
            return fail(format!("this prop is a {item}, and no <rscript> has a struct of that name; a prop is a number, bool, String, ruvi::Color, a list's item or a Vec of them"));
        }
        let (have, eg) = match list {
            true => (self.list_items(src), "a list, like store.items"),
            false => (
                self.item_value(src).map(|(_, item)| item),
                "the item of a v-for",
            ),
        };
        let of = if list { "a Vec of " } else { "a " };
        match have {
            Some(have) if have == *item => Ok(src.to_string()),
            Some(have) => fail(format!(
                "this prop is {of}{item}, but '{written}' is {of}{have}"
            )),
            None => fail(format!(
                "this prop is {of}{item}: it takes {eg}, not '{written}'"
            )),
        }
    }

    /// The struct of the items of the list that `path` names.
    fn list_items(&self, path: &str) -> Option<String> {
        let path = path.trim();
        let (head, name) = path.split_once('.')?;
        if let Some((a, RowName::Item)) = self.row_named(head) {
            let mut subs = self.lists[a.list].subs.iter();
            return subs.find(|x| x.0 == name).map(|x| x.1.clone());
        }
        let (s, name) = self.split_store(path)?;
        Some(self.lists[self.store_list(s, name)?].item.clone())
    }

    /// Props that the component changes and this use doesn't give: as with
    /// Vue's `defineModel`, they are its own state then, one per use, and
    /// start as the default.
    fn own_props(
        &mut self,
        node: XNode,
        tag: &str,
        declared: &[(String, Option<String>)],
        types: &HashMap<String, RustTy>,
        sets: &HashSet<String>,
        props: &mut HashMap<String, Prop>,
    ) -> Result<(), Error> {
        let own = |p: &String, d: &Option<String>| {
            d.is_some() && sets.contains(p) && !matches!(types.get(p), Some(RustTy::Option(_)))
        };
        // `#[ruvi(start)]`, given as text: where this one begins.
        let starts = self.components.get(tag).map(|c| c.starts.clone());
        let starts = starts.unwrap_or_default();
        let mut begins: Vec<(String, String)> = Vec::new();
        for (p, d) in declared {
            let given = props.get(p).filter(|g| g.writer.is_none());
            if starts.contains(p) && own(p, d) {
                if let Some(text) = given.and_then(|g| g.text.clone()) {
                    begins.push((p.clone(), text));
                    props.remove(p);
                }
            }
        }
        let needs = declared
            .iter()
            .any(|(p, d)| own(p, d) && !props.contains_key(p));
        // A virtual list's rows show different items as you scroll.
        if !needs || self.in_virtual || self.for_virtual() {
            return Ok(());
        }
        let n = self.instances.entry(format!("{tag} own")).or_insert(0);
        *n += 1;
        let n = *n;
        let mut fields = String::new();
        for (p, d) in declared.iter().filter(|(p, d)| own(p, d)) {
            let begins = begins.iter().find(|(b, _)| b == p);
            let text = begins.map_or(d.as_deref().unwrap_or_default(), |(_, t)| t);
            let value = self.given_text(p, types.get(p), text);
            let ty = types.get(p).and_then(var_type).map(|t| t.0);
            let (ty, start) = match ty.or_else(|| self.type_of(&value.expr)) {
                Some(VarType::F32) => ("f32", value.expr),
                Some(VarType::Bool) => ("bool", value.expr),
                Some(VarType::Color) => {
                    let c = self.color(node, value.text.as_deref().unwrap_or_default())?;
                    ("[f32; 4]", format!("{c:?}"))
                }
                _ => ("String", format!("{:?}", value.text.unwrap_or_default())),
            };
            fields += &format!("    #[ruvi(default = {start})]\n    pub {p}: {ty},\n");
        }
        // One struct for all that begin with the same, also in the other
        // windows of the app: their files are in one folder.
        let hash = fields.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        let kind = format!("{tag}-{:08x}", hash as u32);
        let st = match self.owned.get(&kind) {
            Some(st) => st.clone(),
            None => {
                let name = format!("RuviOwn{}", camel(&kind));
                let code = format!("#[derive(::ruvi::Store)]\npub struct {name} {{\n{fields}}}\n");
                let file = format!("<{tag}>'s own props");
                let source = rust::Source {
                    code: &code,
                    file: &file,
                    line: 1,
                };
                let read = rust::read(&[source])
                    .map_err(|(_, _, _, m)| self.err(node, format!("<{tag}>: {m}")))?;
                let st = read.into_iter().next().expect("one struct");
                self.scripts.push(Script::Inline {
                    name: format!("own.{kind}.rs"),
                    code,
                });
                self.owned.insert(kind, st.clone());
                st
            }
        };
        let list = self.alias.as_ref().map(|a| a.list);
        let rows = list.map(|l| (l, self.rows_of(l)));
        let store = format!("{}_own_{n}", tag.replace('-', "_"));
        let (store, there) = self.state_again(store, rows);
        if there.is_none() {
            self.instantiate(&st, store.clone(), rows)?;
        }
        for (p, _) in declared.iter().filter(|(p, d)| own(p, d)) {
            if props.contains_key(p) {
                continue;
            }
            let path = format!("{store}.{p}");
            let writer = Writer {
                target: Some(self.target(node, p, &path)?),
                ..Writer::default()
            };
            let prop = Prop {
                writer: Some(writer),
                ..Prop::bound(path)
            };
            props.insert(p.clone(), prop);
        }
        Ok(())
    }
}

/// `Option<T>` is given as a `T`.
pub(super) fn given_type(ty: &RustTy) -> &RustTy {
    match ty {
        RustTy::Option(t) => t,
        t => t,
    }
}

/// What an optional prop that wasn't given is, where it is shown anyway.
fn empty_value(ty: &RustTy) -> &'static str {
    match ty {
        RustTy::Num { .. } => "0",
        RustTy::Bool => "false",
        RustTy::Color => "#00000000",
        _ => "",
    }
}

/// The props that the component with this root changes.
fn sets(root: XNode, props: &[(String, Option<String>)]) -> HashSet<String> {
    let is = |name: &str| props.iter().any(|(p, _)| p == name);
    let mut out = HashSet::new();
    for a in root.descendants().flat_map(|d| d.attributes()) {
        let (name, value) = (decode(a.name()), a.value());
        if name.starts_with('@') || name == "v-watch" {
            let set = split_top(value, ';');
            let set = set.iter().map(|s| guarded(s.trim()).1);
            let set = set.filter_map(|s| Some(assignment(s)?.0));
            out.extend(set.filter(|s| is(s)).map(str::to_string));
        } else if name.starts_with("v-model") && is(value.trim()) {
            out.insert(value.trim().to_string());
        }
    }
    out
}

/// Stands for prop `name` of the component at `frame`, where it is changed:
/// what that means depends on what the use site bound to it.
pub(super) fn prop_mark(frame: usize, name: &str) -> String {
    format!("{}{frame}_{name}", expr::PROP)
}

/// The frame and the prop of a `prop_mark`.
pub(super) fn marked(src: &str) -> Option<(usize, &str)> {
    let (frame, name) = src.trim().strip_prefix(expr::PROP)?.split_once('_')?;
    Some((frame.parse().ok()?, name))
}

/// Whether what follows a name in a handler changes it: `= 1`, `+= 1`, `++`.
fn is_set(rest: &str) -> bool {
    let rest = rest.trim_start();
    if let Some(end) = rest.strip_prefix("++").or_else(|| rest.strip_prefix("--")) {
        let end = end.trim_start();
        return end.is_empty() || end.starts_with(';');
    }
    let rest = rest.strip_prefix(['+', '-', '*', '/']).unwrap_or(rest);
    let after = rest.strip_prefix('=');
    after.is_some_and(|r| !r.starts_with(['=', '>']))
}

/// `saved, value-changed`, for messages.
pub(super) fn event_names(events: &[rust::Event]) -> String {
    let names: Vec<&str> = events.iter().map(|e| e.name.as_str()).collect();
    names.join(", ")
}

/// `text` as a string in an expression.
pub(super) fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// A prop given as text: a literal expression for it.
pub(super) fn literal_prop(t: &str) -> Prop {
    let s = t.trim();
    let token = |n: &str| is_token_name(n.split_once('/').map_or(n, |(n, _)| n));
    let literal = s.strip_prefix('$').is_some_and(token)
        || s.starts_with(expr::LIGHT_DARK)
        || parse_hex(s).is_some()
        || (!s.starts_with('+') && s.parse::<f32>().is_ok_and(f32::is_finite))
        || s == "true"
        || s == "false";
    let expr = if literal { s.to_string() } else { quoted(t) };
    Prop {
        text: Some(t.to_string()),
        ..Prop::bound(expr)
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
/// parentheses unless it is a plain path. With `calls`, a word followed by
/// `(` is replaced too (a component's own methods). With `frame`, the names
/// are props of the component there: one that is changed is only marked, and
/// `label.is_some()` is known.
pub(super) fn subst_words(
    s: &str,
    props: &HashMap<String, Prop>,
    calls: bool,
    frame: Option<usize>,
) -> String {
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
        // A mark and the name after it: settled already.
        if s[i..].starts_with([expr::PROP, expr::ROW]) {
            let mark = expr::PROP.len_utf8();
            let len = s[i + mark..]
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            let end = i + mark + len;
            out.push_str(&s[i..end]);
            i = end;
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
                Some(_) if !after_dot && frame.is_some() && is_set(&s[i..]) => {
                    out.push_str(&prop_mark(frame.unwrap_or(0), word));
                }
                Some(Prop {
                    missing: Some(missing),
                    ..
                }) if !after_dot && optional_test(&s[i..]).is_some() => {
                    let (some, len) = optional_test(&s[i..]).expect("tested");
                    out.push_str(if some != *missing { "true" } else { "false" });
                    i += len;
                }
                // No list is given: it has no items.
                Some(Prop {
                    missing: Some(true),
                    ..
                }) if !after_dot && no_items(&s[i..]) => {
                    out.push('0');
                    i += ".len".len();
                }
                Some(p) if !after_dot && (calls || !called) => {
                    let path = !p.expr.is_empty()
                        && p.expr
                            .trim_start_matches(expr::ROW)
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

/// `.len` comes right after a prop.
fn no_items(rest: &str) -> bool {
    let after = rest.strip_prefix(".len");
    after.is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// `.is_some()` or `.is_none()` right after an optional prop: which one, and
/// its length.
fn optional_test(rest: &str) -> Option<(bool, usize)> {
    [(".is_some()", true), (".is_none()", false)]
        .iter()
        .find(|(t, _)| rest.starts_with(t))
        .map(|(t, some)| (*some, t.len()))
}
