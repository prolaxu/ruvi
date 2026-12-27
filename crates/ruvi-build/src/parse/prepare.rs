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

/// `$emit('moved', from, to)` -> `moved`, `[from, to]`.
pub(super) fn emitted(stmt: &str) -> Option<(&str, Vec<&str>)> {
    let inner = stmt.strip_prefix("$emit(")?.strip_suffix(')')?;
    let mut parts = split_top(inner, ',').into_iter().map(str::trim);
    let inner = parts.next()?;
    let values = parts.filter(|v| !v.is_empty()).collect();
    let name = inner
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| inner.strip_prefix('"').and_then(|s| s.strip_suffix('"')))?;
    Some((name, values))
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
        // `item['done']`: a field that a prop names.
        let path = lhs.strip_suffix(']').and_then(|l| l.split_once('['));
        let ok = !lhs.is_empty()
            && path.map_or(lhs, |(item, _)| item).chars().all(|c| {
                c.is_alphanumeric() || c == '_' || c == '.' || c == expr::PROP || c == expr::ROW
            });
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
                imports: Vec::new(),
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
            let (code, imports) = take_imports(&body, (l, k));
            scripts.push(RawScript {
                code,
                line: l,
                col: k,
                imports,
            });
        }
    }
    (format!("{WRAP}{out}</ruvi-file>"), scripts)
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
    let doc = xml(&text, &name)?;
    let dir = sources[i]
        .path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let fail = |line, col, message: String| Error::Schema {
        file: name.clone(),
        line,
        col,
        message: as_written(&message),
    };
    let tags = doc.root_element().children();
    let tags = tags.filter(|n| n.has_tag_name("import")).map(|node| {
        let pos = doc.text_pos_at(node.range().start);
        let (line, col) = place(pos.row, pos.col);
        let other = node.attributes().find(|a| a.name() != "src");
        let what = match (other, node.attribute("src")) {
            (Some(a), _) => Err(format!(
                "unknown attribute '{}' on <import>; expected src",
                a.name()
            )),
            (None, None) => Err("<import> needs a 'src' attribute".to_string()),
            (None, Some(src)) => Ok(Wanted {
                src: src.to_string(),
                names: Vec::new(),
                braces: false,
            }),
        };
        Import { line, col, what }
    });
    let mut imports: Vec<Import> = tags.collect();
    let scripts = sources[i].scripts.iter();
    imports.extend(scripts.flat_map(|s| s.imports.iter().cloned()));
    for Import { line, col, what } in imports {
        let at = |message: String| fail(line, col, message);
        let want = what.map_err(at)?;
        if want.src.ends_with(".rs") || want.src == crate::kit::ROUTE {
            continue; // Rust: see `scripts`
        }
        for (path, component) in files_of(&want, &dir, load).map_err(at)? {
            let src = crate::shown(&path);
            let found = sources.iter().position(|s| full(&s.path) == full(&path));
            let j = match found {
                Some(j) if stack.contains(&j) => {
                    return Err(at(format!(
                        "'{}' imports this file back: imports cannot form a cycle",
                        want.src
                    )))
                }
                Some(j) => j, // already loaded through another import
                None => {
                    let text = if src.starts_with("ruvi:") {
                        let text = crate::kit::source(&src).map(str::to_string);
                        text.ok_or_else(|| {
                            at(format!(
                                "unknown built-in module '{src}'; expected one of {}",
                                crate::kit::names().collect::<Vec<_>>().join(", ")
                            ))
                        })?
                    } else {
                        load(&path).map_err(|e| at(format!("cannot read '{src}': {e}")))?
                    };
                    let (text, scripts) = prepare(&text);
                    sources.push(Source {
                        name: src.clone(),
                        path,
                        text,
                        scripts,
                    });
                    let j = sources.len() - 1;
                    load_imports(j, sources, order, stack, load)?;
                    j
                }
            };
            let Some(component) = component else { continue };
            let has = components_in(&sources[j]);
            if !has.contains(&component) {
                return Err(at(match has.as_slice() {
                    [] => format!("'{src}' has no component: it needs a <template>"),
                    [one] => format!("'{src}' is the component <{one}>, not <{component}>: a component has the name of its file"),
                    all => format!("'{src}' has no component '{component}'; it has: {}", all.join(", ")),
                }));
            }
        }
    }
    stack.pop();
    order.push(i);
    Ok(())
}

/// The files an import loads, each with the component wanted from it.
fn files_of(
    want: &Wanted,
    dir: &Path,
    load: Loader,
) -> Result<Vec<(PathBuf, Option<String>)>, String> {
    let src = want.src.as_str();
    if let Some(module) = src.strip_prefix("rui:") {
        return Err(format!(
            "'{src}' is called 'ruvi:{module}' since version 0.2"
        ));
    }
    let mut names = want.names.iter();
    if src.starts_with("ruvi:") {
        if !want.braces {
            return Ok(vec![(PathBuf::from(src), names.next().cloned())]);
        }
        let each = names.map(|n| match crate::kit::component(src, n) {
            Some(module) => Ok((PathBuf::from(module), Some(n.clone()))),
            None => Err(format!("'{src}' has no component '{n}'")),
        });
        return each.collect();
    }
    // Without an extension: in braces, files in a folder; else one file.
    let files: Vec<(String, Option<String>)> = if src.ends_with(".rui") {
        match want.names.is_empty() {
            true => vec![(src.to_string(), None)],
            false => names.map(|n| (src.to_string(), Some(n.clone()))).collect(),
        }
    } else if want.braces {
        let folder = src.trim_end_matches('/');
        names
            .map(|n| (format!("{folder}/{n}.rui"), Some(n.clone())))
            .collect()
    } else {
        vec![(format!("{src}.rui"), names.next().cloned())]
    };
    let each = files.into_iter();
    each.map(|(f, n)| Ok((locate(&f, dir, load)?, n))).collect()
}

/// Where the file `src` is, named in a file in `dir`: relative to it, or
/// `@/components/card.rui`, from the project's root.
pub(super) fn locate(src: &str, dir: &Path, load: Loader) -> Result<PathBuf, String> {
    let Some(file) = src.strip_prefix('@') else {
        return Ok(normalize(&dir.join(src)));
    };
    let Some(file) = file.strip_prefix('/').filter(|f| !f.is_empty()) else {
        return Err(format!(
            "'{src}': the project's root is @/, as in \"@/components/card.rui\""
        ));
    };
    // The project is the nearest crate around the file.
    let from = full(dir);
    let is_crate = |d: &&Path| {
        let manifest = load(&d.join("Cargo.toml"));
        manifest.is_ok_and(|m| m.lines().any(|l| l.trim() == "[package]"))
    };
    let Some(root) = from.ancestors().find(is_crate) else {
        return Err(format!(
            "'{src}' starts at the project's root, but no Cargo.toml with a [package] is around this file"
        ));
    };
    // In `ui/`, where pages and components are, or else in the project.
    let ui = normalize(&root.join("ui").join(file));
    let top = normalize(&root.join(file));
    let path = match load(&ui).is_err() && load(&top).is_ok() {
        true => top,
        false => ui,
    };
    // Named like the other files in messages: from the working folder.
    let here = std::env::current_dir().unwrap_or_default();
    Ok(path
        .strip_prefix(&here)
        .map_or(path.clone(), Path::to_path_buf))
}

/// The full path of `p`, the same however it was written.
pub(super) fn full(p: &Path) -> PathBuf {
    normalize(&std::path::absolute(p).unwrap_or_else(|_| {
        let here = std::env::current_dir().unwrap_or_default();
        here.join(p) // `absolute` refuses the empty path
    }))
}

/// The components a file defines: itself, by its name, and its
/// `<component>`s.
fn components_in(s: &Source) -> Vec<String> {
    let Ok(doc) = Document::parse(&s.text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for n in doc.root_element().children() {
        if n.has_tag_name("template") {
            let stem = s.path.file_stem();
            out.extend(stem.map(|s| s.to_string_lossy().into_owned()));
        } else if n.has_tag_name("component") {
            out.extend(n.attribute("name").map(str::to_string));
        }
    }
    out
}

/// Takes the `import`s off the top of a script that starts at `at` (line and
/// column), as in a Vue file: comments and `use`s can be between them. They
/// become blanks, so everything else stays where it was.
fn take_imports(body: &str, at: (usize, usize)) -> (String, Vec<Import>) {
    let mut imports = Vec::new();
    let mut code = String::with_capacity(body.len());
    let mut i = 0;
    loop {
        let rest = &body[i..];
        let word = |w: &str| {
            rest.strip_prefix(w)
                .is_some_and(|r| r.starts_with([' ', '\t', '\n', '\r', '"', '\'', '{']))
        };
        let len = if rest.starts_with(char::is_whitespace) {
            rest.len() - rest.trim_start().len()
        } else if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |e| e + 2)
        } else if word("use") {
            rest.find(';').map_or(rest.len(), |e| e + 1)
        } else if word("import") {
            let (what, len) = match read_import(rest) {
                Ok((want, len)) => (Ok(want), len),
                Err(m) => (Err(m), rest.find('\n').unwrap_or(rest.len())),
            };
            let before = &body[..i];
            let start = before.rfind('\n').map(|n| n + 1);
            let col = before[start.unwrap_or(0)..].chars().count();
            imports.push(Import {
                line: (at.0 + before.matches('\n').count()) as u32,
                col: (col + if start.is_some() { 1 } else { at.1 }) as u32,
                what,
            });
            let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
            code.extend(rest[..len].chars().map(blank));
            i += len;
            continue;
        } else {
            break;
        };
        code.push_str(&rest[..len]);
        i += len;
    }
    code.push_str(&body[i..]);
    (code, imports)
}

/// Reads `import a from "a.rui";`, `import { a, b } from "folder";` or
/// `import "file.rui";` at the start of `s`, and its length.
fn read_import(s: &str) -> Result<(Wanted, usize), String> {
    const HOW: &str = "an import is import todo-item from \"components/todo-item.rui\"; or import { btn, input } from \"ruvi:kit\";";
    let bad = || HOW.to_string();
    let mut rest = s["import".len()..].trim_start();
    let braces = rest.starts_with('{');
    let mut names = Vec::new();
    if braces {
        let (inner, after) = rest[1..].split_once('}').ok_or_else(bad)?;
        let each = inner.split(',').map(str::trim).filter(|n| !n.is_empty());
        names.extend(each.map(tag_name));
        if names.is_empty() {
            return Err(format!("this imports nothing; {HOW}"));
        }
        rest = after;
    } else if !rest.starts_with(['"', '\'']) {
        let end = rest.find(char::is_whitespace).ok_or_else(bad)?;
        names.push(tag_name(&rest[..end]));
        rest = &rest[end..];
    }
    let named = |n: &String| {
        n.starts_with(|c: char| c.is_ascii_lowercase())
            && n.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    };
    if let Some(n) = names.iter().find(|n| !named(n)) {
        let renamed = n.contains(" as ");
        return Err(match renamed {
            true => {
                format!("'{n}': a component keeps its own name, so it can't be renamed with 'as'")
            }
            false => format!("'{n}' is not a component's name; {HOW}"),
        });
    }
    if !names.is_empty() {
        rest = rest.trim_start().strip_prefix("from").ok_or_else(bad)?;
    }
    rest = rest.trim_start();
    let quote = rest.chars().next().filter(|c| ['"', '\''].contains(c));
    let quote = quote.ok_or_else(bad)?;
    let (src, after) = rest[1..].split_once(quote).ok_or_else(bad)?;
    if src.is_empty() || src.contains('\n') {
        return Err(bad());
    }
    if (src.ends_with(".rs") || src == crate::kit::ROUTE) && !names.is_empty() {
        return Err(format!(
            "a store is used by its own name: write import \"{src}\";"
        ));
    }
    let end = after.trim_start_matches([' ', '\t']);
    let end = end.strip_prefix(';').unwrap_or(after);
    let want = Wanted {
        src: src.to_string(),
        names,
        braces,
    };
    Ok((want, s.len() - end.len()))
}

/// `TodoItem`, as Vue files name what they import, is `<todo-item>`.
fn tag_name(n: &str) -> String {
    let mut out = String::with_capacity(n.len() + 4);
    for (i, c) in n.char_indices() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}
