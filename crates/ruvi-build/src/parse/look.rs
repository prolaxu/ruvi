//! An app's look, as a `<style>` sets it up: `<color>` tokens and what they
//! are in each mode, `<theme>`, `<font>`, `<icons>` and `<defaults>`; and the variants
//! `dark:` and `light:` of utilities.

use super::*;
use crate::theme;

/// What a `<theme>` can say.
const MODES: [&str; 3] = ["dark", "light", "auto"];

impl<'a, 'input> Ctx<'a, 'input> {
    /// The `<color>` tokens of all `<style>`s: together, as one can be named
    /// by another that is declared before it.
    pub(super) fn color_tokens(&mut self, styles: &[XNode<'a, 'input>]) -> Result<(), Error> {
        let mut all: HashMap<String, XNode> = HashMap::new();
        let mut order: Vec<String> = Vec::new();
        for t in styles.iter().flat_map(|s| s.children()) {
            if !t.has_tag_name("color") {
                continue;
            }
            self.check_attrs(t, &["name", "value", "light"])?;
            let name = self.token_name(t)?;
            if self.overridden(t, "token", &name) {
                continue;
            }
            if all.insert(name.clone(), t).is_some() {
                return Err(self.err(t, format!("token '${name}' is declared twice")));
            }
            let rust = const_name(&name);
            if order.iter().any(|n| const_name(n) == rust) {
                return Err(self.err(
                    t,
                    format!(
                        "color '${name}' clashes with another color's Rust name colors::{rust}"
                    ),
                ));
            }
            order.push(name);
        }
        for name in &order {
            self.color_token(name, &all, &mut Vec::new())?;
        }
        self.color_order = order;
        Ok(())
    }

    /// Adds the token `name`, after those that its values name. `open`: those
    /// that are being added.
    fn color_token(
        &mut self,
        name: &str,
        all: &HashMap<String, XNode<'a, 'input>>,
        open: &mut Vec<String>,
    ) -> Result<(), Error> {
        let Some(&t) = all.get(name) else {
            return Ok(()); // what names it says so
        };
        if self.colors.contains_key(name) {
            return Ok(());
        }
        if open.iter().any(|n| n == name) {
            return Err(self.err(
                t,
                format!("color '${name}' is made of itself: ${}", open.join(" -> $")),
            ));
        }
        open.push(name.to_string());
        let dark = self.required(t, "value")?;
        let light = t.attribute("light").unwrap_or(&dark);
        for v in [&*dark, light] {
            for part in v.split('$').skip(1) {
                let end = part.find(|c: char| !c.is_ascii_alphanumeric() && !"-_".contains(c));
                self.color_token(&part[..end.unwrap_or(part.len())], all, open)?;
            }
        }
        open.pop();
        let (dark, light) = (self.color(t, &dark)?, self.color(t, light)?);
        let c = self.palette.add(name, dark, light, 0.0);
        self.colors.insert(name.to_string(), c);
        Ok(())
    }

    /// The `name` of a token.
    pub(super) fn token_name(&self, t: XNode) -> Result<String, Error> {
        let name = self.required(t, "name")?;
        match is_token_name(&name) {
            true => Ok(name),
            false => Err(self.err(
                t,
                format!("token name '{name}' must start with a letter and use only letters, digits, - and _"),
            )),
        }
    }

    /// `<theme mode="auto">`.
    pub(super) fn theme_mode(&mut self, t: XNode) -> Result<(), Error> {
        self.check_attrs(t, &["mode"])?;
        let mode = self.required(t, "mode")?;
        if !MODES.contains(&&*mode) {
            return Err(self.err(t, format!("mode is dark, light or auto, not '{mode}'")));
        }
        if self.mode.replace(mode).is_some() {
            return Err(self.err(t, "<theme> is declared twice"));
        }
        Ok(())
    }

    /// `<font name="sans" src="fonts/Inter.ttf">`.
    pub(super) fn font(&mut self, t: XNode) -> Result<(), Error> {
        self.check_attrs(t, &["name", "src"])?;
        let name = self.required(t, "name")?;
        if utility::is_weight(&name) {
            return Err(self.err(
                t,
                format!("a font can't be called '{name}': font-{name} is how bold a text is"),
            ));
        }
        if !is_token_name(&name) {
            return Err(self.err(
                t,
                format!("a font's name, for font-title and such, starts with a letter and has only letters, digits, - and _, not '{name}'"),
            ));
        }
        let src = self.required(t, "src")?;
        let (path, bytes) = self.embedded(t, &src)?;
        let kinds: [&[u8]; 4] = [b"\0\x01\0\0", b"OTTO", b"true", b"ttcf"];
        if !kinds.iter().any(|k| bytes.starts_with(k)) {
            return Err(self.err(
                t,
                format!("'{}' is not a TrueType or OpenType font", path.display()),
            ));
        }
        self.linked.push(path.clone());
        if !matches!(&*name, "sans" | "mono") && !self.font_names.contains(&name) {
            self.font_names.push(name.clone());
        }
        self.fonts.push((name, path));
        Ok(())
    }

    /// What `font="title"` adds to a text's weight.
    pub(super) fn font_adds(&mut self, node: XNode, name: &str) -> Result<u32, Error> {
        match name {
            "sans" => return Ok(0),
            "mono" => return Ok(MONO),
            _ if self.font_names.iter().any(|n| n == name) => {}
            _ => {
                let m = utility::no_font(name, &self.font_names);
                return Err(self.err(node, m));
            }
        }
        let used = self.fonts_used.iter().position(|n| n == name);
        let i = used.unwrap_or_else(|| {
            self.fonts_used.push(name.to_string());
            self.fonts_used.len() - 1
        });
        Ok(NAMED * (i as u32 + 1))
    }

    /// The `<font>`s for the binary: of those with a name of the app's, the
    /// ones that a text has.
    pub(super) fn fonts_to_keep(&mut self) -> Vec<Font> {
        let all = std::mem::take(&mut self.fonts).into_iter();
        all.filter_map(|(name, file)| {
            let adds = match &*name {
                "sans" => 0,
                "mono" => MONO,
                _ => NAMED * (self.fonts_used.iter().position(|n| *n == name)? as u32 + 1),
            };
            Some(Font { name, adds, file })
        })
        .collect()
    }

    /// `<icons src="icons" prefix="my-" />`: the drawings in a folder.
    pub(super) fn icon_folder(&mut self, t: XNode) -> Result<(), Error> {
        self.check_attrs(t, &["src", "prefix"])?;
        let src = self.required(t, "src")?;
        let prefix = t.attribute("prefix").unwrap_or_default().trim();
        let dir = self.paths[self.doc_of(t)].parent().unwrap_or(Path::new(""));
        let dir = normalize(&dir.join(src.trim()));
        let shown = crate::shown(&dir);
        let files = std::fs::read_dir(full(&dir))
            .map_err(|e| self.err(t, format!("cannot read the folder '{shown}': {e}")))?;
        let files = files.flatten().map(|f| PathBuf::from(f.file_name()));
        let mut files: Vec<PathBuf> = files
            .filter(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")))
            .collect();
        if files.is_empty() {
            return Err(self.err(t, format!("there is no .svg file in '{shown}'")));
        }
        files.sort();
        for file in files {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let name = format!("{prefix}{stem}");
            let path = dir.join(&file);
            // A theme that several files import is there once, but a page may
            // name the folder again.
            let other = self.own_icons.get(&name).filter(|p| full(p) != full(&path));
            if let Some(other) = other {
                let other = crate::shown(other);
                return Err(self.err(
                    t,
                    format!("the icon '{name}' is in '{shown}' and is '{other}' too: give one of the <icons> a prefix, like prefix=\"my-\""),
                ));
            }
            self.own_icons.insert(name, path);
        }
        self.linked.push(dir);
        Ok(())
    }

    /// The character that shows the icon `name`: one of the app's own, or else
    /// a built-in one. `node` is what asks for it.
    pub(super) fn icon_char(&self, node: XNode, name: &str) -> Result<char, Error> {
        let Some(path) = self.own_icons.get(name) else {
            let built_in = crate::icons::get(name).ok_or_else(|| {
                let own = self.own_icons.keys().map(String::as_str);
                let all = own.chain(crate::icons::ICONS.iter().map(|(n, _)| *n));
                self.err(
                    node,
                    format!("unknown icon '{name}'{}", utility::hint(name, all)),
                )
            })?;
            self.icons.borrow_mut().insert(built_in);
            return Ok(built_in);
        };
        let mut used = self.own_used.borrow_mut();
        let i = match used.iter().position(|(n, _)| n == name) {
            Some(i) => i,
            None => {
                let text = std::fs::read_to_string(full(path)).map_err(|source| Error::Io {
                    path: path.clone(),
                    source,
                })?;
                let glyph = crate::svg::read(&text).map_err(|e| Error::Schema {
                    file: crate::shown(path),
                    line: e.line,
                    col: e.col,
                    message: format!("{} (for the icon '{name}')", e.message),
                })?;
                used.push((name.to_string(), glyph));
                used.len() - 1
            }
        };
        let c = OWN_ICONS.clone().nth(i).and_then(char::from_u32);
        c.ok_or_else(|| {
            self.err(
                node,
                format!("an app can show {} icons of its own", OWN_ICONS.len()),
            )
        })
    }

    /// `<defaults for="notify" position="top">`: what the app's `<notify>`s
    /// have that don't say. `app`: all of its components are known.
    pub(super) fn defaults(&mut self, style: XNode, app: bool) -> Result<(), Error> {
        for t in style.children().filter(|c| c.has_tag_name("defaults")) {
            let tag = self.required(t, "for")?;
            if tag == "words" {
                self.default_words(t)?;
                continue;
            }
            let Some(def) = self.components.get(&tag) else {
                if !app || crate::kit::component("ruvi:kit", &tag).is_some() {
                    continue; // not in this file, or not used
                }
                let known = self.components.keys().map(String::as_str);
                let hint = utility::hint(&tag, known);
                return Err(self.err(t, format!("there is no component <{tag}>{hint}")));
            };
            let mut given = HashMap::new();
            for a in t.attributes().filter(|a| a.name() != "for") {
                let prop = a.name().replace('-', "_");
                let known = def.props.iter().any(|(p, _)| *p == prop);
                if !known || prop == "model" {
                    let names = def.props.iter().map(|(p, _)| p.as_str());
                    let hint = utility::hint(&prop, names);
                    return Err(self.err(t, format!("<{tag}> has no prop '{}'{hint}", a.name())));
                }
                let ty = def.types.get(&prop);
                if let Some(ty) = ty {
                    self.check_prop_value(t, &tag, a.name(), a.value(), given_type(ty))?;
                }
                let on = a.value().is_empty() && ty.map(given_type) == Some(&RustTy::Bool);
                given.insert(
                    prop,
                    if on {
                        "true".into()
                    } else {
                        a.value().to_string()
                    },
                );
            }
            if self.defaults.insert(tag.clone(), given).is_some() {
                return Err(self.err(t, format!("the defaults of <{tag}> are declared twice")));
            }
        }
        Ok(())
    }

    /// `<defaults for="words" cancel="Abbrechen" />`.
    fn default_words(&mut self, node: XNode) -> Result<(), Error> {
        for a in node.attributes().filter(|a| a.name() != "for") {
            let name = a.name().replace('-', "_");
            let Some(&(_, holes)) = crate::words::WORDS.iter().find(|w| w.0 == name) else {
                let hint = utility::hint(&name, crate::words::WORDS.iter().map(|w| w.0));
                return Err(self.err(node, format!("the kit has no word '{}'{hint}", a.name())));
            };
            if a.value().matches("{}").count() > holes {
                return Err(self.err(
                    node,
                    format!(
                        "the word '{}' has more {{}} than the {holes} values it is given",
                        a.name()
                    ),
                ));
            }
            if self.words.iter().any(|w| w.0 == name) {
                return Err(self.err(node, format!("the word '{}' is declared twice", a.name())));
            }
            self.words.push((name, a.value().to_string()));
        }
        Ok(())
    }

    /// `light-dark(#fff, $line)`, without its name and the last bracket.
    pub(super) fn light_dark(&self, node: XNode, inner: &str) -> Result<[f32; 4], Error> {
        match split_top(inner, ',')[..] {
            [light, dark] => {
                let (light, dark) = (self.color(node, light)?, self.color(node, dark)?);
                Ok(self.palette.pair(light, dark))
            }
            _ => Err(self.err(
                node,
                format!("light-dark() takes two colors, like light-dark(#ffffff, #0b1020), not '{inner}'"),
            )),
        }
    }

    /// What `names` set, see `expand_mode`, with `dark:` and `light:`. These
    /// only change colors, so what they give is a color for each mode.
    pub(super) fn expand_classes(&self, names: &[String]) -> Result<ClassAttrs, String> {
        let split: Vec<(Option<&str>, String)> = names.iter().map(|n| only_in(n)).collect();
        if split.iter().all(|(mode, _)| mode.is_none()) {
            let names: Vec<_> = names.iter().map(|n| (false, n.clone())).collect();
            return self.expand_mode(&names);
        }
        for (mode, n) in &split {
            let (Some(mode), u) = (mode, unmark(n).1) else {
                continue;
            };
            if self.classes.contains_key(u) {
                return Err(format!(
                    "'{mode}:{u}': {mode}: works with utilities, not the class '{u}'"
                ));
            }
            if u.starts_with("focus:") || u.starts_with("disabled:") {
                return Err(format!("'{mode}:{u}': there a color for each mode has to be a token's, like <color name=\"field\" value=\"#1a2236\" light=\"#ffffff\"/>"));
            }
        }
        let of = |mode: &str| {
            let on = split.iter().filter(|(m, _)| m.is_none_or(|m| m == mode));
            let names: Vec<_> = on.map(|(m, n)| (m.is_some(), n.clone())).collect();
            self.expand_mode(&names)
        };
        let ((light, light_from), (dark, dark_from)) = (of("light")?, of("dark")?);
        let (mut out, mut from) = (HashMap::new(), light_from);
        from.extend(dark_from);
        for k in from.keys() {
            let v = match (light.get(k), dark.get(k)) {
                (Some(l), Some(d)) if l == d => l.clone(),
                _ => self.two_modes(k, &light, &dark).ok_or_else(|| {
                    let only = split.iter().find(|(m, _)| m.is_some());
                    let (mode, u) = only.map_or(("dark", ""), |(m, n)| (m.unwrap_or("dark"), unmark(n).1));
                    let when = if mode == "dark" { "is_dark()" } else { "!is_dark()" };
                    format!("'{mode}:' only changes colors, and here {k} would change too; for that write :class=\"{{ '{u}': {when} }}\", or v-if=\"{when}\"")
                })?,
            };
            out.insert(k.clone(), v);
        }
        Ok((out, from))
    }

    /// Attribute `key` where it isn't the same in both modes.
    fn two_modes(
        &self,
        key: &str,
        light: &HashMap<String, String>,
        dark: &HashMap<String, String>,
    ) -> Option<String> {
        let clear = "transparent".to_string();
        let sides = [light, dark];
        let given = |k: &str| sides.map(|s| s.get(k).cloned());
        let pair = |[l, d]: [Color; 2]| theme::text(self.palette.pair(l, d));
        // A side without it has what it is over, or what is there anyway.
        let or = |k: &str, else_: &dyn Fn(usize) -> String| {
            let [l, d] = given(k);
            [l.unwrap_or_else(|| else_(0)), d.unwrap_or_else(|| else_(1))]
        };
        let own = |k: &'static str, base: &str| {
            let base = base.to_string();
            move |i: usize| sides[i].get(k).cloned().unwrap_or_else(|| base.clone())
        };
        match key {
            "bg" | "hover-bg" | "press-bg" => {
                let [l, d] = or(key, &own("bg", &clear));
                let ((l_way, l), (d_way, d)) = (self.ends(&l)?, self.ends(&d)?);
                let way = match (l_way, d_way) {
                    (None, None) => return Some(pair([l.0, d.0])),
                    (Some(a), Some(b)) if a != b => return None,
                    (a, b) => a.or(b)?,
                };
                let (from, to) = (pair([l.0, d.0]), pair([l.1, d.1]));
                Some(format!("linear(to {way}, {from}, {to})"))
            }
            "color" | "hover-text" => {
                let [l, d] = or(key, &own("color", &self.default_text()));
                Some(pair([self.color_of(&l)?, self.color_of(&d)?]))
            }
            "ripple" => {
                let [l, d] = or(key, &|_| clear.clone());
                Some(pair([self.color_of(&l)?, self.color_of(&d)?]))
            }
            "hover-border" => {
                let line = |i: usize| {
                    let line = sides[i].get("border").and_then(|b| b.split_once(' '));
                    line.map_or(clear.clone(), |(_, c)| c.to_string())
                };
                let [l, d] = or(key, &line);
                Some(pair([self.color_of(&l)?, self.color_of(&d)?]))
            }
            "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
                let line = |v: Option<String>| match v.as_deref() {
                    None | Some("none") => Some((None, [0.0; 4])),
                    Some(v) => {
                        let (w, c) = v.split_once(' ')?;
                        Some((Some(w.to_string()), self.color_of(c)?))
                    }
                };
                let [l, d] = given(key);
                let ((l_width, l), (d_width, d)) = (line(l)?, line(d)?);
                match (l_width, d_width) {
                    (Some(a), Some(b)) if a != b => None,
                    (a, b) => Some(format!("{} {}", a.or(b)?, pair([l, d]))),
                }
            }
            "shadow" | "hover-shadow" => {
                let shadow = |v: Option<String>| match v.as_deref() {
                    None | Some("none") => Some(None),
                    Some(v) => match v.strip_prefix('$') {
                        Some(n) => {
                            let own = self.shadows.get(n).copied();
                            own.or_else(|| utility::builtin_shadow(n)).map(Some)
                        }
                        None => None,
                    },
                };
                let [l, d] = given(key);
                let (l, d) = (shadow(l)?, shadow(d)?);
                let one = l.or(d)?;
                let place = |s: Option<Shadow>| s.map(|s| (s.x, s.y, s.blur));
                if l.is_some() && d.is_some() && place(l) != place(d) {
                    return None;
                }
                let of = |s: Option<Shadow>| s.map_or([0.0; 4], |s| s.color);
                let c = pair([of(l), of(d)]);
                Some(format!("{} {} {} {c}", one.x, one.y, one.blur))
            }
            _ => None,
        }
    }

    /// The color that a class gives as `s`.
    fn color_of(&self, s: &str) -> Option<Color> {
        match (s, s.strip_prefix('$')) {
            ("transparent" | "none", _) => Some([0.0; 4]),
            (_, Some(name)) => self.token_color(name),
            _ => parse_hex(s),
        }
    }

    /// The two ends of the fill that a class gives as `s`, and which way it
    /// goes if it is a gradient.
    fn ends(&self, s: &str) -> Option<(Option<String>, (Color, Color))> {
        if let Some(ends) = s.strip_prefix('$').and_then(|n| self.grads.get(n)) {
            return Some((Some("bottom".into()), *ends));
        }
        let Some(inner) = s
            .strip_prefix("linear(to ")
            .and_then(|r| r.strip_suffix(')'))
        else {
            let c = self.color_of(s)?;
            return Some((None, (c, c)));
        };
        match split_top(inner, ',')[..] {
            [way, a, b] => Some((
                Some(way.to_string()),
                (self.color_of(a.trim())?, self.color_of(b.trim())?),
            )),
            _ => None,
        }
    }

    /// A text's color when nothing says one.
    pub(super) fn default_text(&self) -> String {
        theme::text(self.palette.pair(DEFAULT_TEXT_LIGHT, DEFAULT_TEXT_COLOR))
    }
}

type Color = [f32; 4];

/// `dark:md:bg-line` and `md:dark:bg-line` -> (Some("dark"), "md:bg-line").
pub(super) fn only_in(name: &str) -> (Option<&str>, String) {
    let (_, u) = unmark(name);
    let mark = &name[..name.len() - u.len()];
    let mut at = 0;
    while let Some(end) = u[at..].find(':') {
        let part = &u[at..at + end];
        if part == "dark" || part == "light" {
            let rest = format!("{mark}{}{}", &u[..at], &u[at + end + 1..]);
            return (Some(part), rest);
        }
        at += end + 1;
    }
    (None, name.to_string())
}

#[cfg(test)]
mod tests {
    use super::only_in;

    #[test]
    fn a_mode_goes_before_or_after_a_width() {
        let is = |n: &'static str| only_in(n);
        assert_eq!(is("dark:md:p-4"), (Some("dark"), "md:p-4".into()));
        assert_eq!(is("~3~md:light:bg-x"), (Some("light"), "~3~md:bg-x".into()));
        assert_eq!(is("hover:bg-dark"), (None, "hover:bg-dark".into()));
        assert_eq!(is("dark"), (None, "dark".into()));
    }
}
