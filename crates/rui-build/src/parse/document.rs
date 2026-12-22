//! A file's top-level sections: `<template>`, `<rscript>`, `<style>` and its tokens.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    pub(super) fn document(&mut self, order: &[usize], module_ok: bool) -> Result<Ui, Error> {
        let roots: Vec<XNode<'a, 'input>> =
            order.iter().map(|&i| self.docs[i].root_element()).collect();
        // The window: the main file's <template> (when checking a single
        // file, one with `props` is a component instead).
        let mut window = None;
        for (k, r) in roots.iter().enumerate() {
            let main = order[k] == 0;
            let mut templates = 0;
            for c in r.children().filter(XNode::is_element) {
                let tag = c.tag_name().name();
                let fix = match tag {
                    "ui" => Some("<ui> is gone: write the layout in <template title=\"...\" width=\"...\">, with <rscript>, <style> and <import> beside it, as in a Vue file"),
                    "module" => Some("<module> is gone: a file is just its sections, <import>, <rscript>, <style>, <component> and <template>"),
                    "tokens" | "styles" => Some("<tokens> and <styles> are now one <style> section: put <color>, <gradient>, <shadow> and <class> in it"),
                    "script" => Some("Rust goes in <rscript> ... </rscript>, or <rscript src=\"store.rs\"/>"),
                    "state" | "store" => Some("state lives in Rust now: write a struct with #[derive(rui::Store)] in an <rscript>"),
                    _ => None,
                };
                if let Some(m) = fix {
                    return Err(self.err(c, m));
                }
                if !DECL_TAGS.contains(&tag) {
                    return Err(self.err(
                        c,
                        format!("<{tag}> can't be at the top of a file; layout goes inside <template>. A file holds <import>, <rscript>, <style>, <component> and <template>"),
                    ));
                }
                if tag == "template" {
                    templates += 1;
                    if templates > 1 {
                        return Err(self.err(c, "a file has one <template>; put more parts in <component>s or other files"));
                    }
                    let declares = c.attribute("props").is_some()
                        || c.attribute("emits").is_some()
                        || self.raw_scripts[0].iter().any(|s| declares_api(&s.code));
                    if main && module_ok && declares {
                        self.main_component = true;
                    } else if main {
                        window = Some(c);
                    }
                }
            }
            self.check_stray_text(*r)?;
        }
        if window.is_none() && !module_ok {
            return Err(self.err(
                roots[roots.len() - 1],
                "the app needs a <template> with its layout",
            ));
        }

        // Declarations first, so everything below can refer to anything in any order.
        let decls = |tag: &'static str| {
            roots
                .iter()
                .flat_map(move |r| r.children().filter(move |n| n.has_tag_name(tag)))
                .collect::<Vec<_>>()
        };
        for (k, r) in roots.iter().enumerate() {
            if self.names[order[k]].starts_with("rui:") {
                continue;
            }
            for d in r.children().filter(XNode::is_element) {
                match d.tag_name().name() {
                    "style" => {
                        for t in d.children().filter(XNode::is_element) {
                            let kind = if t.has_tag_name("class") {
                                "class"
                            } else {
                                "token"
                            };
                            if let Some(n) = t.attribute("name") {
                                self.overrides.insert((kind, n.to_string()));
                            }
                        }
                    }
                    "component" => {
                        if let Some(n) = d.attribute("name") {
                            self.overrides.insert(("component", n.to_string()));
                        }
                    }
                    "template" if Some(d) != window => {
                        self.overrides.insert(("component", self.file_component(d)));
                    }
                    _ => {}
                }
            }
        }
        for node in decls("style") {
            self.tokens(node)?;
        }
        self.scripts(&roots)?;
        // Checking a page on its own: its store is its own state, by bare
        // name, as it is in the app. (The app's window has a title or size.)
        if module_ok && window.is_some_and(|w| w.attributes().len() == 0) {
            let own = |s: &rust::Struct| {
                matches!(s.kind, rust::Kind::Store(_)) && s.file == self.names[0]
            };
            let own = self.structs.iter().find(|s| own(s));
            self.root_local = own.and_then(|st| self.stores.iter().position(|s| s.ty == st.name));
        }
        for node in decls("style") {
            self.styles(node)?;
        }
        for node in decls("component") {
            self.component(node)?;
        }
        for node in decls("template") {
            if Some(node) != window {
                let name = self.file_component(node);
                self.component_def(node, name)?;
            }
        }

        let (title, width, height, min_width, min_height, resizable, background, focus_color);
        let mut nodes = Vec::new();
        let mut no_effects = [Expr::Bool(false), Expr::Bool(false)];
        if let Some(root) = window {
            self.check_attrs(root, UI_ATTRS)?;
            width = self.number_attr(root, "width")?.unwrap_or(900.0);
            height = self.number_attr(root, "height")?.unwrap_or(600.0);
            min_width = self.number_attr(root, "min-width")?.unwrap_or(320.0);
            min_height = self.number_attr(root, "min-height")?.unwrap_or(240.0);
            resizable = match root.attribute("resizable") {
                None | Some("true") => true,
                Some("false") => false,
                Some(v) => {
                    return Err(
                        self.err(root, format!("resizable must be true or false, not '{v}'"))
                    )
                }
            };
            title = root.attribute("title").unwrap_or("rui").to_string();
            background = match root.attribute("bg") {
                Some(v) => self.color(root, v)?,
                None => [0.059, 0.090, 0.165, 1.0],
            };
            focus_color = match root.attribute("focus-color") {
                Some(v) => self.color(root, v)?,
                None => [0.506, 0.549, 0.973, 1.0],
            };
            let off = |key: &str| match self.raw(root, key).as_deref() {
                None | Some("false") => Ok(Expr::Bool(false)),
                Some("" | "true") => Ok(Expr::Bool(true)),
                Some(v) => self.expr_of(root, key, v, VarType::Bool),
            };
            no_effects = [off("no-ripple")?, off("no-animation")?];
            let flow = Flow::PLAIN;
            nodes = self.children(root, None, flow)?;
            self.check_stray_text(root)?;
        } else {
            (title, width, height, min_width, min_height) = (String::new(), 0.0, 0.0, 0.0, 0.0);
            (resizable, background, focus_color) = (true, [0.0; 4], [0.0; 4]);
        }

        Ok(Ui {
            source_name: self.names[0].clone(),
            files: Vec::new(),
            title,
            width,
            height,
            min_width,
            min_height,
            background,
            resizable,
            focus_color,
            no_effects,
            colors: self
                .color_order
                .iter()
                .map(|n| (n.clone(), self.colors[n]))
                .collect(),
            stores: std::mem::take(&mut self.stores),
            scripts: std::mem::take(&mut self.scripts),
            autofocus: self.autofocus,
            vars: std::mem::take(&mut self.vars),
            lists: std::mem::take(&mut self.lists),
            getters: std::mem::take(&mut self.getters),
            inputs: std::mem::take(&mut self.inputs),
            origins: std::mem::take(&mut self.origins),
            boxes: std::mem::take(&mut self.boxes),
            texts: std::mem::take(&mut self.texts),
            root: nodes,
            overlays: {
                // In document order: an overlay before the ones inside it, so
                // those are laid out against it and drawn above it.
                let mut overlays = std::mem::take(&mut self.overlays);
                overlays.sort_by_key(|o| o.backdrop);
                overlays
            },
            scrolls: std::mem::take(&mut self.scrolls),
            clips: {
                // Around before inside.
                let mut clips = std::mem::take(&mut self.clips);
                clips.sort_unstable();
                clips
            },
        })
    }

    /// Reads every `<rscript>`, then makes stores of its `#[derive(rui::Store)]` structs.
    pub(super) fn scripts(&mut self, roots: &[XNode<'a, 'input>]) -> Result<(), Error> {
        // Code, file, first line.
        let mut codes: Vec<(String, String, usize)> = Vec::new();
        // Scripts written in components (file, first and last line,
        // component): their store is that component's own state, made once
        // per use.
        let mut local: Vec<(String, usize, usize, String)> = Vec::new();
        // The file of each inline script in `self.scripts`.
        let mut inline_files: Vec<(usize, String)> = Vec::new();
        // The window's own script has `ref`s.
        let mut setup = false;
        for r in roots {
            let d = self.doc_of(*r);
            let file_component = (d != 0 || self.main_component)
                .then(|| r.children().find(|n| n.has_tag_name("template")))
                .flatten()
                .map(|t| self.file_component(t));
            // In document order, as the preprocessor cut them out.
            for (k, node) in r
                .descendants()
                .filter(|n| n.has_tag_name("rscript"))
                .enumerate()
            {
                self.check_attrs(node, &["src"])?;
                let parent = node.parent().filter(|p| p.is_element());
                let component =
                    match parent {
                        Some(p) if p == *r => file_component.clone(),
                        Some(p) if p.has_tag_name("component") && p.parent() == Some(*r) => {
                            Some(p.attribute("name").unwrap_or_default().to_string())
                        }
                        _ => return Err(self.err(
                            node,
                            "<rscript> goes at the top of the file, or first inside a <component>",
                        )),
                    };
                // The app has a component of this name: the kit's isn't used,
                // so neither are its props, events and state.
                if component
                    .as_ref()
                    .is_some_and(|c| self.overridden(node, "component", c))
                {
                    continue;
                }
                let raw = self.raw_scripts[d].get(k).cloned();
                let body = raw.as_ref().map_or("", |r| r.code.as_str());
                match node.attribute("src") {
                    Some(src) => {
                        if !body.trim().is_empty() {
                            return Err(self.err(node, "an <rscript src=\"...\"> has no code of its own; put it in the file"));
                        }
                        let dir = self.paths[d]
                            .parent()
                            .map(Path::to_path_buf)
                            .unwrap_or_default();
                        let path = normalize(&dir.join(src));
                        let path = std::path::absolute(&path).unwrap_or(path);
                        // A store in its own file is shared, like a Pinia
                        // store: one, however many files use it.
                        if self.linked.contains(&path) {
                            continue;
                        }
                        let code = (self.load)(&path).map_err(|e| {
                            self.err(node, format!("cannot read '{}': {e}", path.display()))
                        })?;
                        codes.push((code, path.display().to_string(), 1));
                        self.scripts.push(Script::Linked(path.clone()));
                        self.linked.push(path);
                    }
                    None => {
                        let Some(raw) = raw else { continue };
                        if raw.code.trim().is_empty() {
                            continue;
                        }
                        // Pad so rustc's line numbers are the .rui file's.
                        let mut code = "\n".repeat(raw.line - 1);
                        code.push_str(&" ".repeat(raw.col - 1));
                        code.push_str(&raw.code);
                        code.push('\n');
                        let (ty, store) = match &component {
                            Some(c) => {
                                (format!("{}Setup", camel(c)), crate::rust::snake(&camel(c)))
                            }
                            None => ("Setup".to_string(), "setup".to_string()),
                        };
                        let expanded = crate::setup::expand(&code, &ty, &store);
                        let expanded = expanded.map_err(|(line, col, message)| Error::Schema {
                            file: self.names[d].clone(),
                            line: line as u32,
                            col: col as u32,
                            message,
                        })?;
                        if let Some(rust) = expanded {
                            code = rust;
                            setup = component.is_none() && d == 0;
                        }
                        let base: String = self.names[d]
                            .chars()
                            .map(|c| {
                                if c.is_ascii_alphanumeric() || c == '.' {
                                    c
                                } else {
                                    '_'
                                }
                            })
                            .collect();
                        let name = format!("{base}.{k}.rs");
                        if let Some(c) = &component {
                            let end = raw.line + raw.code.lines().count();
                            local.push((self.names[d].clone(), raw.line, end, c.clone()));
                        }
                        codes.push((code.clone(), self.names[d].clone(), 1));
                        inline_files.push((self.scripts.len(), self.names[d].clone()));
                        self.scripts.push(Script::Inline { name, code });
                    }
                }
            }
        }
        let sources: Vec<rust::Source> = codes
            .iter()
            .map(|(code, file, line)| rust::Source {
                code,
                file,
                line: *line,
            })
            .collect();
        let structs = rust::read(&sources).map_err(|(file, line, col, msg)| Error::Schema {
            file,
            line: line as u32,
            col: col as u32,
            message: format!("Rust syntax: {msg}"),
        })?;
        self.declared_api(&structs, &local, &inline_files)?;
        // Most components only declare props: nothing is left to compile.
        self.scripts
            .retain(|s| !matches!(s, Script::Inline { code, .. } if code.trim().is_empty()));
        self.stores_from(&structs, &local)?;
        if setup {
            self.root_local = self.stores.iter().position(|s| s.ty == "Setup");
        }
        Ok(())
    }

    /// `#[derive(rui::Props)]` and `#[derive(rui::Emits)]` in a component's
    /// `<rscript>`: kept for the component, and taken out of the Rust that is
    /// compiled (line numbers stay), since props are filled in at build time.
    fn declared_api(
        &mut self,
        structs: &[rust::Struct],
        local: &[(String, usize, usize, String)],
        inline_files: &[(usize, String)],
    ) -> Result<(), Error> {
        for st in structs {
            let what = match &st.kind {
                rust::Kind::Props => "Props",
                rust::Kind::Emits(_) => "Emits",
                _ => continue,
            };
            let Some(component) = local
                .iter()
                .find(|(f, a, b, _)| *f == st.file && (*a..=*b).contains(&st.line))
                .map(|l| l.3.clone())
            else {
                return Err(Self::rust_err(&st.file, st.line, format!("#[derive(rui::{what})] goes in a component's own <rscript>: written in a file whose <template> is a component, or in a <component>")));
            };
            let d = self.declared.entry(component.clone()).or_default();
            let twice = match &st.kind {
                rust::Kind::Emits(events) => {
                    if let Some(e) = events
                        .iter()
                        .find(|e| e.value.as_ref().is_some_and(|t| var_type(t).is_none()))
                    {
                        return Err(Self::rust_err(&st.file, st.line, format!("event '{}' can carry one value: a number, bool, String or rui::Color, like Picked(i32)", e.name)));
                    }
                    d.emits.replace(events.clone()).is_some()
                }
                _ => d.props.replace(st.fields.clone()).is_some(),
            };
            if twice {
                return Err(Self::rust_err(
                    &st.file,
                    st.line,
                    format!("component '{component}' declares #[derive(rui::{what})] twice"),
                ));
            }
            for (k, file) in inline_files {
                if *file != st.file {
                    continue;
                }
                if let Some(Script::Inline { code, .. }) = self.scripts.get_mut(*k) {
                    *code = blank_lines(code, st.lines);
                }
            }
        }
        Ok(())
    }

    /// The `<color>`, `<gradient>` and `<shadow>` tokens of a `<style>`.
    pub(super) fn tokens(&mut self, node: XNode) -> Result<(), Error> {
        self.check_attrs(node, &[])?;
        self.check_stray_text(node)?;
        for t in node.children().filter(XNode::is_element) {
            let tag = t.tag_name().name();
            if tag == "class" {
                continue;
            }
            let name = self.required(t, "name")?;
            if !is_token_name(&name) {
                return Err(self.err(
                    t,
                    format!("token name '{name}' must start with a letter and use only letters, digits, - and _"),
                ));
            }
            if self.overridden(t, "token", &name) {
                continue;
            }
            if self.colors.contains_key(&name)
                || self.grads.contains_key(&name)
                || self.shadows.contains_key(&name)
            {
                return Err(self.err(t, format!("token '${name}' is declared twice")));
            }
            match tag {
                "color" => {
                    self.check_attrs(t, &["name", "value"])?;
                    let c = self.hex(t, &self.required(t, "value")?)?;
                    if self
                        .color_order
                        .iter()
                        .any(|n| const_name(n) == const_name(&name))
                    {
                        return Err(self.err(
                            t,
                            format!(
                                "color '${name}' clashes with another color's Rust name colors::{}",
                                const_name(&name)
                            ),
                        ));
                    }
                    self.colors.insert(name.clone(), c);
                    self.color_order.push(name);
                }
                "gradient" => {
                    self.check_attrs(t, &["name", "from", "to"])?;
                    let from = self.color(t, &self.required(t, "from")?)?;
                    let to = self.color(t, &self.required(t, "to")?)?;
                    self.grads.insert(name, (from, to));
                }
                "shadow" => {
                    self.check_attrs(t, &["name", "x", "y", "blur", "color"])?;
                    let shadow = Shadow {
                        x: self.number_attr(t, "x")?.unwrap_or(0.0),
                        y: self.number_attr(t, "y")?.unwrap_or(0.0),
                        blur: self.number_attr(t, "blur")?.unwrap_or(0.0),
                        color: match t.attribute("color") {
                            Some(c) => self.color(t, c)?,
                            None => [0.0, 0.0, 0.0, 0.4],
                        },
                    };
                    self.shadows.insert(name, shadow);
                }
                other => {
                    return Err(self.err(
                        t,
                        format!(
                        "<style> holds <color>, <gradient>, <shadow> and <class>, found <{other}>"
                    ),
                    ))
                }
            }
        }
        Ok(())
    }

    /// The `<class>`es of a `<style>`.
    pub(super) fn styles(&mut self, node: XNode) -> Result<(), Error> {
        for c in node.children().filter(XNode::is_element) {
            if c.tag_name().name() != "class" {
                continue;
            }
            for a in c.attributes() {
                let n = a.name();
                if n.starts_with([EVENT, BIND]) {
                    return Err(self.err(
                        c,
                        "a <class> is static: it can't bind (:) or handle events (@)",
                    ));
                }
                if n != "name"
                    && n != "apply"
                    && !STYLE_ATTRS.contains(&n)
                    && !TEXT_STYLE_ATTRS.contains(&n)
                {
                    return Err(self.err(c, format!("unknown attribute '{n}' on <class>")));
                }
            }
            let name = self.required(c, "name")?;
            if self.overridden(c, "class", &name) {
                continue;
            }
            if self.classes.contains_key(&name) {
                return Err(self.err(c, format!("class '{name}' is declared twice")));
            }
            // `apply="p-4 rounded-xl"`: utilities first, its own attributes win.
            let mut attrs = match c.attribute("apply") {
                Some(list) => {
                    let names: Vec<String> = list.split_whitespace().map(str::to_string).collect();
                    if let Some(n) = names.iter().find(|n| self.classes.contains_key(*n)) {
                        return Err(self.err(c, format!("apply takes utilities; '{n}' is a class")));
                    }
                    self.expand_classes(&names).map_err(|m| self.err(c, m))?.0
                }
                None => HashMap::new(),
            };
            for a in c
                .attributes()
                .filter(|a| a.name() != "name" && a.name() != "apply")
            {
                attrs.insert(a.name().to_string(), a.value().to_string());
            }
            self.classes.insert(name, attrs);
        }
        Ok(())
    }
}

/// `code` with lines `a..=b` (1-based) emptied, so the lines after keep
/// their numbers.
/// `todo-item` -> `TodoItem`.
fn camel(name: &str) -> String {
    let words = name.split(['-', '_', '.']);
    let each = words.map(|w| {
        let mut c = w.chars();
        let first = c.next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + c.as_str()
    });
    each.collect()
}

fn blank_lines(code: &str, (a, b): (usize, usize)) -> String {
    code.split('\n')
        .enumerate()
        .map(|(i, l)| if (a..=b).contains(&(i + 1)) { "" } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether Rust `code` derives `Props` or `Emits` (`rui::Props`, or `Props`
/// after a `use`): then its file is a component.
fn declares_api(code: &str) -> bool {
    code.split("derive(").skip(1).any(|rest| {
        rest.split(')')
            .next()
            .unwrap_or("")
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|w| w == "Props" || w == "Emits")
    })
}
