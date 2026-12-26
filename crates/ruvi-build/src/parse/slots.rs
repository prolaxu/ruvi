//! Slots: what a use site puts in a component, with `<template #name>` or
//! as plain children, and `$slots.name`; and props that a component takes
//! from one around it, also through slots.

use super::*;

/// The slot a `<template>` fills: `#header` or `v-slot:header`. A bare
/// `v-slot` is the default one.
pub(super) fn slot_name(node: XNode) -> Option<String> {
    node.attributes().find_map(|a| {
        let name = decode(a.name());
        let name = match name.strip_prefix(V_SLOT) {
            Some("") => "default",
            Some(name) => name.strip_prefix(':')?,
            None => name.strip_prefix('#')?,
        };
        Some(name.to_string())
    })
}

/// `the slot 'header'`, for messages.
fn called(slot: &str) -> String {
    match slot {
        "default" => "the default slot".to_string(),
        name => format!("slot '{name}'"),
    }
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// The names of the `<slot>`s of component `tag`, and whether each
    /// `$slots.name` in it is one of them.
    pub(super) fn slots_of(
        &self,
        tag: &str,
        root: XNode<'a, 'input>,
    ) -> Result<Vec<String>, Error> {
        let mut slots: Vec<String> = Vec::new();
        for s in root.descendants().filter(|d| d.has_tag_name("slot")) {
            if s.attributes().any(|a| decode(a.name()) == ":name") {
                return Err(self.err(s, "a slot's name is fixed: write name=\"...\""));
            }
            let name = s.attribute("name").unwrap_or("default");
            let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
            if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || !name.chars().all(ok) {
                return Err(self.err(
                    s,
                    format!("slot name '{name}' must start with a letter and use only letters, digits, - and _"),
                ));
            }
            if !slots.iter().any(|s| s == name) {
                slots.push(name.to_string());
            }
        }
        for d in root.descendants() {
            let texts = d.attributes().map(|a| a.value());
            for text in texts.chain(d.is_text().then(|| d.text()).flatten()) {
                let asked = slot_uses(text).map(|(_, name)| name);
                let Some(name) = asked.into_iter().find(|n| !slots.iter().any(|s| s == n)) else {
                    continue;
                };
                let at = if d.is_text() {
                    d.parent_element()
                } else {
                    None
                };
                return Err(self.err(at.unwrap_or(d), no_slot(tag, name, &slots)));
            }
        }
        Ok(slots)
    }

    /// A `<slot>` in a component's layout has nothing but a name, what it
    /// gives to what fills it, and when it is shown.
    pub(super) fn check_slot(&self, node: XNode) -> Result<(), Error> {
        if self.frames.is_empty() {
            return Err(self.err(node, "<slot/> can only be used inside a <component>"));
        }
        if self.has(node, "v-for") {
            return Err(self.err(node, "v-for can't be on a <slot/>; wrap it in a <col>"));
        }
        for a in self.attrs(node) {
            let gives = a.name.starts_with(':');
            if !gives && !["name", "v-if", "v-else-if", "v-else", "v-show"].contains(&&*a.name) {
                return Err(self.err(
                    node,
                    format!("unknown attribute '{}' on <slot>; it takes name and v-if, and gives values to what fills it with :item=\"...\"", a.name),
                ));
            }
        }
        self.check_stray_text(node)
    }

    /// What `node`, a use of component `tag`, gives for each of its `slots`:
    /// the element whose children they are.
    pub(super) fn given_slots(
        &self,
        node: XNode<'a, 'input>,
        tag: &str,
        slots: &[String],
    ) -> Result<HashMap<String, XNode<'a, 'input>>, Error> {
        let mut out = HashMap::new();
        self.check_stray_text(node)?;
        let mut other = None;
        for c in node.children().filter(XNode::is_element) {
            let name = match c.has_tag_name("template") {
                true => slot_name(c),
                false => None,
            };
            let Some(name) = name else {
                other = other.or(Some(c));
                continue;
            };
            if !slots.contains(&name) {
                return Err(self.err(c, no_slot(tag, &name, slots)));
            }
            for a in self.attrs(c) {
                if a.name != "v-if" && !a.name.starts_with('#') && !a.name.starts_with(V_SLOT) {
                    return Err(self.err(
                        c,
                        format!(
                            "unknown attribute '{}' on <template #{name}>; put it on what is in it",
                            a.name
                        ),
                    ));
                }
            }
            self.check_stray_text(c)?;
            if self.has(c, "v-if") {
                match self.cond(c, "v-if")?.fold() {
                    Some(Expr::Bool(true)) => {}
                    Some(_) => continue,
                    None => return Err(self.err(c, format!("whether <{tag}> is given a slot can't change with state: it is settled when the app is built, by something like $slots.{name} or a fixed prop. Put the v-if on what is in the <template>"))),
                }
            }
            if out.insert(name.clone(), c).is_some() {
                return Err(self.err(c, format!("<{tag}> is given {} twice", called(&name))));
            }
        }
        if let Some(c) = other {
            if !slots.iter().any(|s| s == "default") {
                let names: Vec<String> = slots.iter().map(|s| format!("<template #{s}>")).collect();
                let has = match names.is_empty() {
                    true => "it has no <slot/>".to_string(),
                    false => format!("its slots are filled with {}", names.join(", ")),
                };
                return Err(self.err(c, format!("<{tag}> doesn't show what is put in it: {has}")));
            }
            if out.insert("default".to_string(), node).is_some() {
                return Err(self.err(
                    c,
                    format!("<{tag}> has a <template #default>, so the rest of its content goes in there"),
                ));
            }
        }
        Ok(out)
    }

    /// What a `<slot>` shows: what the use site gives it, or else its own
    /// children, as in Vue.
    pub(super) fn fill_slot(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Vec<Node>, Error> {
        let name = node.attribute("name").unwrap_or("default");
        let given = self.frames.last().and_then(|f| f.slots.get(name)).copied();
        let Some(from) = given else {
            return self.children(node, clip, flow);
        };
        let mut gives = HashMap::new();
        for a in self.attrs(node) {
            if let Some(n) = a.name.strip_prefix(':') {
                let value = self.localize(&self.sub(&a.value));
                gives.insert(n.replace('-', "_"), Prop::bound(value));
            }
        }
        // It means what it means at the use site.
        let frame = self.frames.pop();
        // A component can show the same in two places, one at a time, like a
        // drawer beside the page and over it. It has its state once.
        let place = (from.range().start, self.frames.last().map_or(0, |f| f.id));
        let place = (from.document() as *const _ as usize, place);
        let now = self.instances.clone();
        let again = match self.filled.get(&place) {
            Some(then) => {
                self.instances.clone_from(then);
                true
            }
            None => {
                self.filled.insert(place, now.clone());
                false
            }
        };
        self.again += usize::from(again);
        let r = self.taken(from, gives).and_then(|props| {
            let around = match self.frames.last() {
                Some(f) => f.props.clone(),
                None => self.slot_props.clone(),
            };
            let mut here = around.clone();
            here.extend(props);
            self.set_props(here);
            let r = self.children(from, clip, flow);
            self.set_props(around);
            r
        });
        if again {
            self.again -= 1;
            for (name, n) in now {
                let have = self.instances.entry(name).or_insert(0);
                *have = n.max(*have);
            }
        }
        self.frames.extend(frame);
        r
    }

    /// The state that a component has already, if a slot shows it for the
    /// second time, or a name for a new one. In the rows of another list it is
    /// another: a table's cell and the same one in a card count differently.
    pub(super) fn state_again(
        &self,
        name: String,
        rows: Option<(usize, usize)>,
    ) -> (String, Option<usize>) {
        if self.again == 0 {
            return (name, None);
        }
        let mut now = name.clone();
        for n in 2.. {
            let there = self.stores.iter().position(|s| s.name == now);
            let Some(s) = there else { break };
            if self.stores[s].rows.map(|r| r.0) == rows.map(|r| r.0) {
                return (now, Some(s));
            }
            now = format!("{name}_{n}");
        }
        (now, None)
    }

    /// `#row="{ item, index }"`: of what the slot `gives`, those by name; or
    /// `#row="r"`: all, as `r.item`.
    fn taken(
        &self,
        node: XNode,
        gives: HashMap<String, Prop>,
    ) -> Result<HashMap<String, Prop>, Error> {
        let names_it = |n: &str| !n.is_empty() && (n.starts_with('#') || n.starts_with(V_SLOT));
        let attrs = node.attributes().filter(|_| node.has_tag_name("template"));
        let mut wants = attrs
            .filter(|a| names_it(&decode(a.name())))
            .map(|a| a.value().trim());
        let Some(wants) = wants.next_back().filter(|w| !w.is_empty()) else {
            return Ok(HashMap::new());
        };
        let Some(names) = wants.strip_prefix('{').and_then(|w| w.strip_suffix('}')) else {
            return Err(self.err(
                node,
                format!("name what you take from the slot in braces: {{ item }}, not '{wants}'"),
            ));
        };
        let mut out = HashMap::new();
        for n in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let Some(p) = gives.get(n) else {
                let mut have: Vec<&str> = gives.keys().map(String::as_str).collect();
                have.sort_unstable();
                return Err(self.err(
                    node,
                    match have.as_slice() {
                        [] => format!("this slot gives no '{n}': it gives nothing"),
                        _ => format!("this slot gives no '{n}'; it gives: {}", have.join(", ")),
                    },
                ));
            };
            out.insert(n.to_string(), p.clone());
        }
        Ok(out)
    }
}

/// Why component `tag` has no slot `name`.
fn no_slot(tag: &str, name: &str, slots: &[String]) -> String {
    let hint = utility::closest(name, slots.iter().map(String::as_str))
        .map(|c| format!("; did you mean '{c}'?"))
        .unwrap_or_default();
    match slots {
        [] => format!("component '{tag}' has no slot '{name}': it has none"),
        _ => format!(
            "component '{tag}' has no slot '{name}'{hint}; its slots are: {}",
            slots.join(", ")
        ),
    }
}

/// Where `s` has `$slots.name` (or `$slots['name']`) outside strings, and
/// the name.
fn slot_uses(s: &str) -> impl Iterator<Item = ((usize, usize), &str)> {
    const SLOTS: &str = "$slots";
    let mut quoted = false;
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = s[i..].chars().next() {
        let rest = &s[i..];
        if c == '\'' {
            quoted = !quoted;
        }
        if quoted && c == '\\' {
            i += 1 + rest[1..].chars().next().map_or(0, char::len_utf8);
            continue;
        }
        if quoted || !rest.starts_with(SLOTS) {
            i += c.len_utf8();
            continue;
        }
        let after = &rest[SLOTS.len()..];
        let found = match after.strip_prefix("['") {
            Some(name) => name.split_once("']").map(|(n, _)| (n, n.len() + 4)),
            None => after.strip_prefix('.').map(|name| {
                let word = |c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_');
                let n = &name[..name.find(word).unwrap_or(name.len())];
                (n, n.len() + 1)
            }),
        };
        let len = SLOTS.len() + found.map_or(0, |(_, len)| len);
        if let Some((name, _)) = found.filter(|(n, _)| !n.is_empty()) {
            out.push(((i, i + len), name));
        }
        i += len;
    }
    out.into_iter()
}

/// `$slots.header`: `true` or `false`, known now.
pub(super) fn slot_tests<V>(s: &str, given: &HashMap<String, V>) -> String {
    if !s.contains("$slots") {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut from = 0;
    for ((start, end), name) in slot_uses(s) {
        out.push_str(&s[from..start]);
        out.push_str(if given.contains_key(name) {
            "true"
        } else {
            "false"
        });
        from = end;
    }
    out + &s[from..]
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// `#[ruvi(from = "table")]`: what the nearest of the components `tags`
    /// around has for its own prop `name` of the same type.
    pub(super) fn taken_from_around(
        &self,
        name: &str,
        tags: &[String],
        ty: Option<&RustTy>,
    ) -> Option<Prop> {
        let mut around = self.around.iter().rev();
        let (tag, props) = around.find(|(tag, _)| tags.contains(tag))?;
        let same = self.components.get(tag)?.types.get(name) == ty;
        let p = props
            .get(name)
            .filter(|p| same && p.missing != Some(true))?;
        // Only the value: it is the other's to change.
        Some(Prop {
            writer: None,
            ..p.clone()
        })
    }

    /// Once all components are known: whether what is in the props'
    /// `#[ruvi(...)]` is right, and those they come `from` have them.
    pub(super) fn check_from(&self, alone: bool) -> Result<(), Error> {
        let mut all: Vec<(&String, &ComponentDef)> = self.components.iter().collect();
        all.sort_by_key(|(name, _)| *name);
        for (name, def) in all {
            let fields = self.declared.get(name).and_then(|d| d.props.as_ref());
            for f in fields.into_iter().flatten() {
                let default = f.default.as_deref().unwrap_or_default().trim();
                let fits = match given_type(&f.ty) {
                    _ if default.is_empty() => true,
                    RustTy::Num { .. } => default.parse::<f32>().is_ok(),
                    RustTy::Bool => ["true", "false"].contains(&default),
                    _ => true,
                };
                let wrong = f.wrong.clone().or_else(|| {
                    (!fits).then(|| format!("its default, '{default}', isn't of its type"))
                });
                if let Some(m) = wrong {
                    let m = format!("prop '{}' of <{name}>: {m}", f.name);
                    return Err(self.prop_err(def.root, f, m));
                }
                for tag in &f.from {
                    self.check_from_one(name, def, f, tag, alone)?;
                }
            }
        }
        Ok(())
    }

    fn check_from_one(
        &self,
        name: &str,
        def: &ComponentDef,
        f: &rust::Field,
        tag: &str,
        alone: bool,
    ) -> Result<(), Error> {
        let file = self.doc_of(def.root);
        let kit = |d: usize| self.names[d].starts_with("ruvi:");
        let fail = |m: String| {
            let m = format!("prop '{}' of <{name}>: {m}", f.name);
            Err(self.prop_err(def.root, f, m))
        };
        let Some(other) = self.components.get(tag) else {
            // One that this app doesn't use, or an editor checks this alone.
            let beside = self.paths[file].with_file_name(format!("{tag}.rui"));
            // The kit's can also be a part of another of its files.
            let known = kit(file)
                || crate::kit::component("ruvi:kit", tag).is_some()
                || alone
                || (self.load)(&beside).is_ok();
            if known {
                return Ok(());
            }
            let names = self.components.keys().map(String::as_str);
            let hint = utility::closest(tag, names)
                .map(|c| format!("; did you mean '{c}'?"))
                .unwrap_or_default();
            return fail(format!(
                "from = \"{tag}\": there is no component '{tag}'{hint}"
            ));
        };
        if kit(file) && !kit(self.doc_of(other.root)) {
            return Ok(()); // the app's own in place of the kit's
        }
        if !other.props.iter().any(|(p, _)| *p == f.name) {
            return fail(format!(
                "from = \"{tag}\": <{tag}> has no prop '{}'",
                f.name
            ));
        }
        if other.types.get(&f.name) != Some(&f.ty) {
            return fail(format!(
                "from = \"{tag}\": <{tag}>'s '{}' has another type",
                f.name
            ));
        }
        Ok(())
    }

    /// An error about the declaration of a component's prop, whose element
    /// is in the same file.
    pub(super) fn prop_err(&self, node: XNode, f: &rust::Field, message: String) -> Error {
        Self::rust_err(&self.names[self.doc_of(node)], f.line, message)
    }
}
