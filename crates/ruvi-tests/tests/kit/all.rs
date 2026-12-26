//! That each component of the kit, and all it takes and says, has a test.

#[test]
fn every_component_has_a_page() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = |dir: std::path::PathBuf| {
        let mut out = Vec::new();
        for section in std::fs::read_dir(&dir).expect("a folder").flatten() {
            if !section.path().is_dir() {
                continue;
            }
            for f in std::fs::read_dir(section.path()).expect("a section") {
                let path = f.expect("a file").path();
                out.push(path.strip_prefix(&dir).expect("inside").to_path_buf());
            }
        }
        out.sort();
        out
    };
    assert_eq!(
        files(here.join("ui/kit")),
        files(here.join("../ruvi-build/kit")),
        "a page in ui/kit/ for every component in ruvi-build/kit/"
    );
}

/// The names a `#[derive]`d struct or enum in a component file lists, as they
/// are written on a tag: `text_color` is `text-color`, `Saved` is `saved`.
fn declared(source: &str, start: &str) -> Vec<String> {
    let Some((_, body)) = source.split_once(start) else {
        return Vec::new();
    };
    let body = match body.starts_with('}') {
        true => "",
        false => body.split("\n}").next().unwrap_or(""),
    };
    let lines: Vec<_> = body.lines().map(str::trim).collect();
    let found = lines.iter().enumerate().map(|(k, l)| match k {
        // What it finds out itself.
        1.. if lines[k - 1].starts_with("#[ruvi(each") => "",
        _ => *l,
    });
    found
        .filter(|l| !l.is_empty() && !l.starts_with(['#', '/']))
        .map(|l| {
            let l = l.strip_prefix("pub ").unwrap_or(l);
            let l = l.strip_prefix("r#").unwrap_or(l);
            let end = l.find([':', ',', '(']).unwrap_or(l.len());
            let mut out = String::new();
            for c in l[..end].chars() {
                // `ValidationError` is `validation-error`.
                if c.is_uppercase() && !out.is_empty() {
                    out.push('-');
                }
                out.extend(c.to_lowercase());
            }
            out.replace('_', "-")
        })
        .collect()
}

/// The attributes given to every `<tag>` in `page`.
fn given(page: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    for rest in page.split(&format!("<{tag}")).skip(1) {
        if !rest.starts_with([' ', '\n', '/', '>']) {
            continue; // <btn-group>, looking for <btn>
        }
        // Every other piece is a quoted value; the tag ends outside one.
        for piece in rest.split('"').step_by(2) {
            let (names, ends) = match piece.split_once('>') {
                Some((names, _)) => (names, true),
                None => (piece, false),
            };
            let names = names.split_whitespace();
            out.extend(names.map(|n| {
                let n = n.strip_prefix("v-model:").unwrap_or(n);
                n.trim_matches(['=', ':', '/']).to_string()
            }));
            if ends {
                break;
            }
        }
    }
    out
}

/// What a component takes and says is used on its page: a prop or an event
/// added to the kit needs a test.
#[test]
fn every_prop_and_event_is_used() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    let mut seen = 0;
    for section in std::fs::read_dir(here.join("../ruvi-build/kit")).expect("the kit") {
        let section = section.expect("a section").path();
        if !section.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&section).expect("a section") {
            let file = file.expect("a component").path();
            let tag = file.file_stem().and_then(|n| n.to_str()).expect("a name");
            let page = here
                .join("ui/kit")
                .join(section.file_name().expect("a name"))
                .join(format!("{tag}.rui"));
            let source = std::fs::read_to_string(&file).expect("a component");
            let given = given(&std::fs::read_to_string(page).expect("its page"), tag);
            let props = declared(&source, "pub struct Props {").into_iter();
            let props = props.map(|p| if p == "model" { "v-model".into() } else { p });
            let events = declared(&source, "pub enum Emits {").into_iter();
            for name in props.chain(events.map(|e| format!("@{e}"))) {
                seen += 1;
                if !given.contains(&name) {
                    missing.push(format!("<{tag} {name}>"));
                }
            }
        }
    }
    assert!(seen > 150, "found only {seen} props and events");
    assert!(missing.is_empty(), "no page uses {missing:#?}");
}
