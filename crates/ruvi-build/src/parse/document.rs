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
                    "state" | "store" => Some("state lives in Rust now: write a struct with #[derive(ruvi::Store)] in an <rscript>"),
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
            if self.names[order[k]].starts_with("ruvi:") {
                continue;
            }
            for d in r.children().filter(XNode::is_element) {
                match d.tag_name().name() {
                    "style" => {
                        for t in d.children().filter(XNode::is_element) {
                            let kind = match t.tag_name().name() {
                                "class" => "class",
                                "font" => continue, // `title` is no color
                                _ => "token",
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
        let styles = decls("style");
        self.color_tokens(&styles)?;
        for node in styles {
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
        self.check_from(module_ok)?;
        for node in decls("style") {
            self.defaults(node, !module_ok)?;
        }

        let (title, width, height, min_width, min_height, resizable, background, focus_color);
        let (mut app_id, mut icon, mut frameless) = (None, None, false);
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
            frameless = match self.raw(root, "frameless").as_deref() {
                None | Some("false") => false,
                Some("" | "true") => true,
                Some(v) => {
                    return Err(
                        self.err(root, format!("frameless must be true or false, not '{v}'"))
                    )
                }
            };
            title = root.attribute("title").unwrap_or("ruvi").to_string();
            app_id = root.attribute("app-id").map(str::to_string);
            if let Some(id) = app_id.as_deref().filter(|id| !is_app_id(id)) {
                return Err(self.err(
                    root,
                    format!("app-id is letters, digits, '-', '_' and '.', like 'org.example.Notes', not '{id}'"),
                ));
            }
            if let Some(src) = root.attribute("icon") {
                icon = Some(self.picture(root, src)?.0);
            }
            background = match root.attribute("bg") {
                Some(v) => self.color(root, v)?,
                None => (self.palette).pair([0.973, 0.980, 0.988, 1.0], [0.059, 0.090, 0.165, 1.0]),
            };
            focus_color = match root.attribute("focus-color") {
                Some(v) => self.color(root, v)?,
                None => (self.palette).pair([0.310, 0.275, 0.898, 1.0], [0.506, 0.549, 0.973, 1.0]),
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
            self.check_routes()?;
        } else {
            (title, width, height, min_width, min_height) = (String::new(), 0.0, 0.0, 0.0, 0.0);
            (resizable, background, focus_color) = (true, [0.0; 4], [0.0; 4]);
        }

        Ok(Ui {
            source_name: self.names[0].clone(),
            files: Vec::new(),
            embeds: Vec::new(),
            title,
            app_id,
            icon,
            width,
            height,
            min_width,
            min_height,
            background,
            resizable,
            frameless,
            focus_color,
            no_effects,
            tokens: self.palette.all(),
            mode: self.mode.take(),
            fonts: self.fonts_to_keep(),
            icons: self.icons.take().into_iter().collect(),
            own_icons: OWN_ICONS
                .filter_map(char::from_u32)
                .zip(self.own_used.take())
                .map(|(c, (_, glyph))| (c, glyph))
                .collect(),
            icon_font: None,
            words: std::mem::take(&mut self.words),
            forms: std::mem::take(&mut self.forms),
            checks: std::mem::take(&mut self.checks),
            watches: std::mem::take(&mut self.watches),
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
            scrolls: {
                // An inner one after those around it.
                self.scrolls.sort_by_key(|a| a.index);
                std::mem::take(&mut self.scrolls)
            },
            clips: {
                // Around before inside.
                let mut clips = std::mem::take(&mut self.clips);
                clips.sort_unstable();
                clips
            },
        })
    }

    /// Reads every `<rscript>`, then makes stores of its `#[derive(ruvi::Store)]` structs.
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
                // `import "stores/notes.rs";` is `<rscript src="stores/notes.rs"/>`.
                let imports = raw.iter().flat_map(|r| &r.imports);
                for import in imports {
                    let Ok(want) = &import.what else { continue };
                    if want.src == crate::kit::ROUTE {
                        self.link_route(&mut codes);
                    } else if want.src.ends_with(".rs") {
                        self.link(d, &want.src, &mut codes)
                            .map_err(|message| Error::Schema {
                                file: self.names[d].clone(),
                                line: import.line,
                                col: import.col,
                                message,
                            })?;
                    }
                }
                match node.attribute("src") {
                    Some(src) => {
                        if !body.trim().is_empty() {
                            return Err(self.err(node, "an <rscript src=\"...\"> has no code of its own; put it in the file"));
                        }
                        self.link(d, src, &mut codes)
                            .map_err(|m| self.err(node, m))?;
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
                            message: late_import(&code, line).unwrap_or(message),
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
        let mut structs = rust::read(&sources).map_err(|(file, line, col, msg)| {
            let mut all = codes.iter().filter(|c| c.1 == file);
            let late = all.find_map(|c| late_import(&c.0, line));
            Error::Schema {
                file,
                line: line as u32,
                col: col as u32,
                message: late.unwrap_or(format!("Rust syntax: {msg}")),
            }
        })?;
        // The columns of a <data-table>, also after a `use ruvi::Column`.
        let column = rust::column();
        if !structs.iter().any(|s| s.name == "Column") {
            structs.push(rust::Struct {
                name: "Column".into(),
                ..column.clone()
            });
        }
        structs.push(column);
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

    /// Reads the Rust file `src` names, from file `d`. A store in its own
    /// file is shared, like a Pinia store: one, however many files use it.
    fn link(
        &mut self,
        d: usize,
        src: &str,
        codes: &mut Vec<(String, String, usize)>,
    ) -> Result<(), String> {
        let dir = self.paths[d].parent();
        let path = full(&locate(src, dir.unwrap_or(Path::new("")), self.load)?);
        if self.linked.contains(&path) {
            return Ok(());
        }
        let code = (self.load)(&path)
            .map_err(|e| format!("cannot read '{}': {e}", crate::shown(&path)))?;
        codes.push((code, crate::shown(&path), 1));
        self.scripts.push(Script::Linked(path.clone()));
        self.linked.push(path);
        Ok(())
    }

    /// The store of `import "ruvi:route";`, which the app shares too.
    fn link_route(&mut self, codes: &mut Vec<(String, String, usize)>) {
        let path = PathBuf::from(crate::kit::ROUTE);
        if self.linked.contains(&path) {
            return;
        }
        let code = crate::kit::ROUTE_CODE.to_string();
        codes.push((code.clone(), crate::kit::ROUTE.into(), 1));
        let name = "ruvi_kit_route.rs".to_string();
        self.scripts.push(Script::Inline { name, code });
        self.linked.push(path);
    }

    /// `#[derive(ruvi::Props)]` and `#[derive(ruvi::Emits)]` in a component's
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
                return Err(Self::rust_err(&st.file, st.line, format!("#[derive(ruvi::{what})] goes in a component's own <rscript>: written in a file whose <template> is a component, or in a <component>")));
            };
            let d = self.declared.entry(component.clone()).or_default();
            let twice = match &st.kind {
                rust::Kind::Emits(events) => {
                    // An item's struct may be in the app's files, which
                    // aren't there when a component is checked alone.
                    let carries =
                        |t: &RustTy| matches!(t, RustTy::Named(_)) || var_type(t).is_some();
                    if let Some(e) = events.iter().find(|e| !e.values.iter().all(carries)) {
                        return Err(Self::rust_err(&st.file, st.line, format!("event '{}' can carry numbers, bools, String, ruvi::Color and a list's items, like Picked(i32) or Moved(i32, i32)", e.name)));
                    }
                    d.emits.replace(events.clone()).is_some()
                }
                _ => d.props.replace(st.fields.clone()).is_some(),
            };
            if twice {
                return Err(Self::rust_err(
                    &st.file,
                    st.line,
                    format!("component '{component}' declares #[derive(ruvi::{what})] twice"),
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

    /// The `<gradient>` and `<shadow>` tokens of a `<style>`, its `<theme>`,
    /// `<font>`s and `<icons>`.
    pub(super) fn tokens(&mut self, node: XNode) -> Result<(), Error> {
        self.check_attrs(node, &[])?;
        self.check_stray_text(node)?;
        for t in node.children().filter(XNode::is_element) {
            let tag = t.tag_name().name();
            if tag == "class" {
                continue;
            }
            match tag {
                "color" | "defaults" => continue, // see `look.rs`
                "theme" => {
                    self.theme_mode(t)?;
                    continue;
                }
                "font" => {
                    self.font(t)?;
                    continue;
                }
                "icons" => {
                    self.icon_folder(t)?;
                    continue;
                }
                _ => {}
            }
            let name = self.token_name(t)?;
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
                        "<style> holds <color>, <gradient>, <shadow>, <class>, <theme>, <font>, <icons> and <defaults>, found <{other}>"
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
pub(super) fn camel(name: &str) -> String {
    let words = name.split(['-', '_', '.']);
    let each = words.map(|w| {
        let mut c = w.chars();
        let first = c.next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + c.as_str()
    });
    each.collect()
}

/// The message for an `import` under other code, where it isn't one.
fn late_import(code: &str, line: usize) -> Option<String> {
    let text = code.lines().nth(line.checked_sub(1)?)?.trim_start();
    text.starts_with("import ")
        .then(|| "imports go first in an <rscript>, above the rest of its code".to_string())
}

fn blank_lines(code: &str, (a, b): (usize, usize)) -> String {
    code.split('\n')
        .enumerate()
        .map(|(i, l)| if (a..=b).contains(&(i + 1)) { "" } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether Rust `code` derives `Props` or `Emits` (`ruvi::Props`, or `Props`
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

/// Whether `id` can name a `.desktop` file and a window.
fn is_app_id(id: &str) -> bool {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    !id.is_empty() && !id.starts_with('.') && id.chars().all(ok)
}
