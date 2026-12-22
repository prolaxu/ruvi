//! Before parsing: turns `.rui` source into XML roxmltree can read (Vue shorthands,
//! `{{ }}` text, attribute names XML can't hold) and loads imported files.

use super::*;

/// `{ 'bg-accent p-2': on, 'bg-surface': !on }` -> (utilities, condition) pairs.
pub(super) fn class_object(src: &str) -> Result<Vec<(String, String)>, String> {
    let s = src.trim();
    let Some(body) = s.strip_prefix('{').and_then(|b| b.strip_suffix('}')) else {
        return Err(format!(
            ":class takes an object of utilities and conditions, like :class=\"{{ 'bg-accent': on }}\", not '{s}'"
        ));
    };
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut parts = Vec::new();
    for (i, c) in body.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    for p in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
        let q = p.chars().next().unwrap_or(' ');
        let rest = if q == '\'' || q == '"' { &p[1..] } else { "" };
        let Some((names, cond)) = rest
            .split_once(q)
            .and_then(|(n, r)| Some((n, r.trim().strip_prefix(':')?)))
        else {
            return Err(format!(
                ":class entries are 'utilities': condition, not '{p}'"
            ));
        };
        out.push((names.trim().to_string(), cond.trim().to_string()));
    }
    Ok(out)
}

/// `~3~p-2` (a fixed `:class` entry, see `class_names`) -> (Some(3), "p-2").
pub(super) fn unmark(n: &str) -> (Option<usize>, &str) {
    n.strip_prefix('~')
        .and_then(|r| r.split_once('~'))
        .and_then(|(k, u)| Some((Some(k.parse().ok()?), u)))
        .unwrap_or((None, n))
}

/// `$emit('close')` -> `close`.
pub(super) fn emitted(stmt: &str) -> Option<(&str, Option<&str>)> {
    let inner = stmt.strip_prefix("$emit(")?.strip_suffix(')')?;
    let (inner, value) = match split_top(inner, ',')[..] {
        [name] => (name.trim(), None),
        [name, ..] => (name.trim(), Some(inner[name.len() + 1..].trim())),
        [] => return None,
    };
    let name = inner
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| inner.strip_prefix('"').and_then(|s| s.strip_suffix('"')))?;
    Some((name, value))
}

/// Splits `s` at `sep` outside quotes and brackets.
pub(super) fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut out = Vec::new();
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, c) if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// `count += 1` -> ("count", "+=", "1"); `n++` -> ("n", "+=", "1").
/// `None` for anything else (a method call).
pub(super) fn assignment(stmt: &str) -> Option<(&str, String, String)> {
    if let Some(l) = stmt.strip_suffix("++") {
        return Some((l, "+=".into(), "1".into()));
    }
    if let Some(l) = stmt.strip_suffix("--") {
        return Some((l, "-=".into(), "1".into()));
    }
    let b = stmt.as_bytes();
    let mut quote = None;
    for i in 0..b.len() {
        let c = b[i] as char;
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => continue,
            None if c == '\'' || c == '"' => quote = Some(c),
            _ => {}
        }
        if quote.is_some() || c != '=' {
            continue;
        }
        let next = b.get(i + 1).copied();
        let prev = if i > 0 { b[i - 1] as char } else { ' ' };
        if next == Some(b'=') || prev == '=' || prev == '!' {
            continue; // == or !=
        }
        let (lhs_end, op) = match prev {
            '+' | '-' | '*' | '/' => (i - 1, format!("{prev}=")),
            _ => (i, "=".to_string()),
        };
        // `<=` and `>=` arrive as stand-ins or '>'; not assignments.
        if prev == '>' || stmt[..i].ends_with(crate::expr::LT) {
            continue;
        }
        let lhs = stmt[..lhs_end].trim();
        let ok = !lhs.is_empty()
            && lhs
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
        return ok.then(|| (lhs, op, stmt[i + 1..].trim().to_string()));
    }
    None
}

/// `a/./b/../c` -> `a/c`, without touching the file system.
pub(super) fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if out.file_name().is_some() => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// Turns `.rui` text into XML roxmltree accepts, keeping every line and
/// column where it was:
///
/// - `<rscript>` bodies are cut out (blanked) and returned;
/// - `@event` and `:prop` attribute names get XML-safe first characters;
/// - `<` and `&&` inside attribute values and `{{ }}` become stand-ins the
///   expression parser reads back.
pub(super) fn prepare(src: &str) -> (String, Vec<RawScript>) {
    let c: Vec<char> = src.chars().collect();
    let at = |i: usize, s: &str| {
        s.chars()
            .enumerate()
            .all(|(k, ch)| c.get(i + k) == Some(&ch))
    };
    let mut out = String::with_capacity(src.len());
    let mut scripts = Vec::new();
    let (mut line, mut col) = (1usize, 1usize);
    let mut i = 0;
    // Copies c[i] and keeps the position up to date.
    macro_rules! put {
        ($ch:expr) => {{
            let ch: char = $ch;
            out.push(ch);
            if c[i] == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
        }};
    }
    let escape = |out: &mut String, c: &[char], i: usize| -> usize {
        // Returns how many characters were consumed (0: none special).
        if c[i] == '<' {
            out.push(crate::expr::LT);
            1
        } else if c[i] == '&' && c.get(i + 1) == Some(&'&') {
            out.push(crate::expr::AMP);
            out.push(crate::expr::AMP);
            2
        } else {
            0
        }
    };
    while i < c.len() {
        if at(i, "<!--") {
            while i < c.len() && !at(i, "-->") {
                put!(c[i]);
            }
            for _ in 0..3.min(c.len() - i) {
                put!(c[i]);
            }
            continue;
        }
        if at(i, "{{") {
            put!('{');
            put!('{');
            let (mut depth, mut quote) = (0i32, None::<char>);
            while i < c.len() {
                let ch = c[i];
                if quote.is_none() && depth == 0 && at(i, "}}") {
                    break;
                }
                // Unclosed: leave the rest as it is, for the text parser to report.
                if quote.is_none() && at(i, "</") {
                    break;
                }
                match (quote, ch) {
                    (Some(q), _) if ch == q => quote = None,
                    (None, '\'' | '"') => quote = Some(ch),
                    (None, '{') => depth += 1,
                    (None, '}') => depth -= 1,
                    _ => {}
                }
                let n = escape(&mut out, &c, i);
                if n > 0 {
                    i += n;
                    col += n;
                } else {
                    put!(ch);
                }
            }
            continue;
        }
        let tag_start = c[i] == '<' && c.get(i + 1).is_some_and(|n| n.is_alphabetic());
        if !tag_start {
            put!(c[i]);
            continue;
        }
        // An opening tag: its name, then attributes up to '>'.
        put!('<');
        let name_start = i;
        while i < c.len() && !c[i].is_whitespace() && c[i] != '>' && c[i] != '/' {
            put!(c[i]);
        }
        let name: String = c[name_start..i].iter().collect();
        let mut name_next = false;
        let mut self_closing = false;
        while i < c.len() && c[i] != '>' {
            let ch = c[i];
            if ch == '"' || ch == '\'' {
                put!(ch);
                while i < c.len() && c[i] != ch {
                    let n = escape(&mut out, &c, i);
                    if n > 0 {
                        i += n;
                        col += n;
                    } else {
                        put!(c[i]);
                    }
                }
                if i < c.len() {
                    put!(ch);
                }
                name_next = false;
                continue;
            }
            if ch.is_whitespace() {
                name_next = true;
                put!(ch);
                continue;
            }
            self_closing = ch == '/';
            if name_next && ch != '/' {
                // An attribute name; a bare one (`autofocus`) gets `=""`.
                let mapped = match ch {
                    '@' => EVENT,
                    ':' => BIND,
                    '#' => SLOT,
                    _ => ch,
                };
                put!(mapped);
                while i < c.len() && !c[i].is_whitespace() && !"=>/".contains(c[i]) {
                    // `v-model:title`: XML would take a `:` as a namespace.
                    put!(if c[i] == ':' { BIND } else { c[i] });
                }
                let mut k = i;
                while k < c.len() && c[k].is_whitespace() {
                    k += 1;
                }
                if c.get(k) != Some(&'=') {
                    out.push_str("=\"\"");
                }
                name_next = false;
                continue;
            }
            name_next = false;
            put!(ch);
        }
        if i < c.len() {
            put!('>');
        }
        if name == "rscript" && self_closing {
            // `<rscript src="..." />`: no body, but it keeps its place among
            // the file's scripts.
            scripts.push(RawScript {
                code: String::new(),
                line,
                col,
            });
        } else if name == "rscript" {
            let (l, k) = (line, col);
            let start = i;
            while i < c.len() && !at(i, "</rscript") {
                i += 1;
            }
            let body: String = c[start..i].iter().collect();
            for ch in body.chars() {
                if ch == '\n' {
                    out.push('\n');
                    line += 1;
                    col = 1;
                } else {
                    out.push(' ');
                    col += 1;
                }
            }
            scripts.push(RawScript {
                code: body,
                line: l,
                col: k,
            });
        }
    }
    (format!("{WRAP}{out}</rui-file>"), scripts)
}

/// A position in the wrapped text, as a position in the file.
pub(super) fn place(row: u32, col: u32) -> (u32, u32) {
    if row == 1 {
        (row, col.saturating_sub(WRAP.len() as u32).max(1))
    } else {
        (row, col)
    }
}

/// Loads the files `sources[i]` imports, depth first. `order` gets every file
/// after the files it imports, so declarations come before their uses.
pub(super) fn load_imports(
    i: usize,
    sources: &mut Vec<Source>,
    order: &mut Vec<usize>,
    stack: &mut Vec<usize>,
    load: Loader,
) -> Result<(), Error> {
    stack.push(i);
    let text = sources[i].text.clone();
    let name = sources[i].name.clone();
    let doc = Document::parse(&text).map_err(|e| xml_error(&e, &name))?;
    let dir = sources[i]
        .path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let at = |node: XNode, message: String| {
        let pos = doc.text_pos_at(node.range().start);
        let (line, col) = place(pos.row, pos.col);
        Error::Schema {
            file: name.clone(),
            line,
            col,
            message,
        }
    };
    for node in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("import"))
    {
        for a in node.attributes() {
            if a.name() != "src" {
                return Err(at(
                    node,
                    format!("unknown attribute '{}' on <import>; expected src", a.name()),
                ));
            }
        }
        let Some(src) = node.attribute("src") else {
            return Err(at(node, "<import> needs a 'src' attribute".into()));
        };
        let builtin = src.starts_with("rui:");
        let path = if builtin {
            PathBuf::from(src)
        } else {
            normalize(&dir.join(src))
        };
        if let Some(j) = sources.iter().position(|s| s.path == path) {
            if stack.contains(&j) {
                return Err(at(
                    node,
                    format!("'{src}' imports this file back: imports cannot form a cycle"),
                ));
            }
            continue; // already loaded through another import
        }
        let text = if builtin {
            match crate::kit::source(src) {
                Some(t) => t.to_string(),
                None => {
                    return Err(at(
                        node,
                        format!(
                            "unknown built-in module '{src}'; expected one of {}",
                            crate::kit::names().collect::<Vec<_>>().join(", ")
                        ),
                    ))
                }
            }
        } else {
            load(&path).map_err(|e| at(node, format!("cannot read '{}': {e}", path.display())))?
        };
        let (text, scripts) = prepare(&text);
        sources.push(Source {
            name: path.display().to_string(),
            path,
            text,
            scripts,
        });
        load_imports(sources.len() - 1, sources, order, stack, load)?;
    }
    stack.pop();
    order.push(i);
    Ok(())
}
