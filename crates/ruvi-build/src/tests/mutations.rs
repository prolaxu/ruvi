//! Broken files give an error, never a panic or an endless loop: every
//! `.rui` file of the kit and the test pages, with pieces cut out, repeated,
//! swapped or replaced. The same ones on every run.

use crate::{codegen, parse};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// xorshift: small, and the same everywhere.
struct Random(u64);

impl Random {
    /// From 0 up to `n`.
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// What tends to break a parser, put in at any place.
const PIECES: &[&str] = &[
    "\"",
    "'",
    "{",
    "}",
    "{{",
    "}}",
    "(",
    ")",
    "<",
    ">",
    "/>",
    "</",
    "&",
    "&&",
    "&#0;",
    ":",
    "@",
    "#",
    "$",
    "$slots.",
    "$event",
    ".",
    ",",
    ";",
    "=",
    "==",
    "? :",
    "!",
    "-",
    "0",
    "-1",
    "1e99",
    "NaN",
    "99999999999999999999",
    "é",
    "\u{E002}9_x",
    "\u{E003}1_x",
    "\\",
    "\\'",
    "\0",
    "\n",
    "<slot/>",
    "<slot name=\"x\"/>",
    "<template #x>",
    "<overlay>",
    "<text>",
    "v-for=\"x in x\"",
    "v-else",
    "v-model=\"x\"",
    ":class=\"{\"",
    "class=\"p- w-[ md:\"",
    "match",
    "%",
    "<!--",
    "-->",
    "<rscript>",
    "</rscript>",
    "import",
    "[",
    "]",
    "pub",
    "impl",
    "fn",
    "#[",
    "\u{C0}",
    "\u{C1}",
    "\u{C2}",
];

/// Where names, numbers and single signs begin and end.
fn cuts(s: &str) -> Vec<usize> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = vec![0];
    let mut last = ' ';
    for (i, c) in s.char_indices() {
        if i > 0 && !(word(c) && word(last)) {
            out.push(i);
        }
        last = c;
    }
    out.push(s.len());
    out
}

/// Cuts, repeats, swaps or replaces a piece anywhere in `s`.
fn mutate(s: &str, r: &mut Random) -> String {
    let cuts = cuts(s);
    let mut at = || r.below(cuts.len());
    let (a, b) = (at(), at());
    let (a, b) = (a.min(b), a.max(b));
    // Mostly a few words; now and then a lot.
    let near = (a + 1 + r.below(6)).min(cuts.len() - 1);
    let b = if r.below(8) == 0 { b } else { near };
    let (a, b) = (cuts[a.min(b)], cuts[b]);
    let c = cuts[r.below(cuts.len())].max(b);
    let d = cuts.iter().copied().find(|x| *x > c).unwrap_or(c);
    let piece = PIECES[r.below(PIECES.len())];
    match r.below(6) {
        0 => s[..a].to_string(),
        1 => format!("{}{}", &s[..a], &s[b..]),
        2 => format!("{}{}{}", &s[..b], &s[a..b], &s[b..]),
        3 => format!("{}{}{}{}{}", &s[..a], &s[c..d], &s[b..c], &s[a..b], &s[d..]),
        4 => format!("{}{piece}{}", &s[..a], &s[b..]),
        _ => format!("{}{piece}{}", &s[..a], &s[a..]),
    }
}

/// Where a piece begins and ends.
type Span = (usize, usize);

/// The places of what is in quotes or in `{{ }}`, and of the names before.
fn parts(s: &str) -> (Vec<Span>, Vec<Span>) {
    let (mut values, mut names) = (Vec::new(), Vec::new());
    for (open, close) in [("=\"", "\""), ("{{", "}}")] {
        for (i, _) in s.match_indices(open) {
            let start = i + open.len();
            values.extend(s[start..].find(close).map(|len| (start, start + len)));
            if open == "{{" {
                continue;
            }
            let from = s[..i].rfind(char::is_whitespace).map_or(0, |k| k + 1);
            names.push((from, i));
        }
    }
    (values, names)
}

/// Changes a value, a name or a line, so what is around it is still read:
/// most other changes end at the first look, as bad XML.
fn mutate_part(s: &str, r: &mut Random) -> String {
    let put = |(a, b): Span, new: &str| format!("{}{new}{}", &s[..a], &s[b..]);
    let (values, names) = parts(s);
    if values.is_empty() || names.is_empty() {
        return mutate(s, r);
    }
    let value = values[r.below(values.len())];
    let name = names[r.below(names.len())];
    let mut other = |of: &[Span]| {
        let (a, b) = of[r.below(of.len())];
        s[a..b].to_string()
    };
    let (value2, name2) = (other(&values), other(&names));
    let lines: Vec<&str> = s.split_inclusive('\n').collect();
    let (i, j) = (r.below(lines.len()), r.below(lines.len()));
    match r.below(9) {
        0..=3 => put(
            value,
            &mutate(&s[value.0..value.1], r).replace(['"', '<'], ""),
        ),
        4 => put(value, &value2.replace('"', "'")),
        5 => put(name, &name2),
        6 => lines[..i].concat() + &lines[(i + 1).min(lines.len())..].concat(),
        7 => lines[..i].concat() + lines[j] + &lines[i..].concat(),
        _ => {
            let mut lines = lines;
            lines.swap(i, j);
            lines.concat()
        }
    }
}

/// One to three changes.
fn broken(text: &str, r: &mut Random) -> String {
    let mut text = text.to_string();
    for _ in 0..1 + r.below(3) {
        text = match r.below(4) {
            0 => mutate(&text, r),
            _ => mutate_part(&text, r),
        };
    }
    text
}

/// Every `.rui` file under `dir`, sorted.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            match e.path() {
                p if p.is_dir() => dirs.push(p),
                p if p.extension().is_some_and(|x| x == "rui") => out.push(p),
                _ => {}
            }
        }
    }
    out.sort();
    out
}

/// Compiles `text` as the app, and as a file an editor checks alone.
fn compile(text: &str, name: &str, load: parse::Loader) {
    match parse::parse_with(text, name, load, false) {
        Ok(ui) => {
            codegen::generate(&ui);
        }
        Err(e) => {
            let e = e.to_string();
            let marks = ['\u{E000}', '\u{E001}', '\u{E002}', '\u{E003}'];
            let own = marks.iter().any(|m| text.contains(*m));
            assert!(own || !e.contains(marks), "the parser's marks in: {e}");
        }
    }
    let _ = parse::parse_with(text, name, load, true);
}

/// The slowest a file may take. Far more than any needs, also on a busy
/// machine: only an endless loop gets there.
const LIMIT: Duration = Duration::from_secs(60);

/// Runs `each` on another thread for `n` numbers, and says which panicked
/// or never ended.
fn all(n: usize, each: impl Fn(usize) + Send + 'static) -> Vec<String> {
    let (say, hear) = mpsc::channel();
    let thread = std::thread::Builder::new().stack_size(64 << 20);
    let run = thread.spawn(move || {
        for k in 0..n {
            let r = catch_unwind(AssertUnwindSafe(|| each(k)));
            let said = r.map_err(|e| {
                let text = e.downcast_ref::<String>().cloned();
                text.or(e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default()
            });
            if say.send(said).is_err() {
                return;
            }
        }
    });
    run.expect("a thread");
    let mut wrong = Vec::new();
    for k in 0..n {
        match hear.recv_timeout(LIMIT) {
            Ok(Ok(())) => {}
            Ok(Err(m)) => wrong.push(format!("{k}: panicked: {m}")),
            Err(_) => {
                wrong.push(format!("{k}: never ends"));
                break;
            }
        }
    }
    wrong
}

/// How often each file is broken.
fn rounds() -> usize {
    let more = std::env::var("RUVI_MUTATIONS").ok();
    more.and_then(|n| n.parse().ok()).unwrap_or(4)
}

#[test]
fn a_broken_file_never_panics() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages: Vec<(PathBuf, String)> = Vec::new();
    // The pages of the tests, when they are there (not in a published crate).
    for p in files(&here.join("../ruvi-tests/ui")) {
        let text = std::fs::read_to_string(&p).expect("a page");
        pages.push((p, text));
    }
    let n = pages.len() * rounds();
    let show = std::env::var("RUVI_SHOW")
        .ok()
        .and_then(|n| n.parse::<usize>().ok());
    let wrong = all(n, move |k| {
        if show.is_some_and(|s| s != k) {
            return;
        }
        let (path, text) = &pages[k % pages.len()];
        let mut r =
            Random(0x9E37_79B9_7F4A_7C15 ^ (k as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let text = broken(text, &mut r);
        if show.is_some() {
            println!("{}\n{text}", path.display());
        }
        let load = |p: &Path| std::fs::read_to_string(p);
        compile(&text, &path.display().to_string(), &load);
    });
    assert!(
        wrong.is_empty(),
        "{} of {n}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A broken component in a page that uses it well.
#[test]
fn a_broken_component_never_panics() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Each with a page that uses it: `ui/kit/buttons/btn.rui` has <btn>.
    let pages = here.join("../ruvi-tests/ui/kit");
    let mut parts: Vec<(String, PathBuf, String)> = Vec::new();
    for part in files(&here.join("kit")) {
        let rel = part.strip_prefix(here.join("kit")).expect("in the kit");
        let Ok(page) = std::fs::read_to_string(pages.join(rel)) else {
            continue;
        };
        let tag = part
            .file_stem()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(&part).expect("a component");
        // The app's own <btn> wins over the kit's.
        let page = page.replacen(
            "<template",
            &format!("<import src=\"/broken/{tag}.rui\"/><template"),
            1,
        );
        parts.push((page, PathBuf::from(format!("/broken/{tag}.rui")), text));
    }
    let n = parts.len() * rounds();
    let show = std::env::var("RUVI_SHOW")
        .ok()
        .and_then(|n| n.parse::<usize>().ok());
    let wrong = all(n, move |k| {
        if show.is_some_and(|s| s != k) {
            return;
        }
        let (page, path, text) = &parts[k % parts.len()];
        let mut r =
            Random(0xD1B5_4A32_D192_ED03 ^ (k as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let text = broken(text, &mut r);
        if show.is_some() {
            println!("{}\n{text}", path.display());
        }
        let load = |p: &Path| match p == path {
            true => Ok(text.clone()),
            false => std::fs::read_to_string(p),
        };
        compile(page, "/broken/app.rui", &load);
    });
    assert!(
        wrong.is_empty(),
        "{} of {n}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// What would use up the stack, or go on for ever.
#[test]
fn there_are_limits() {
    let nest = |a: &str, x: &str, b: &str, n: usize| a.repeat(n) + x + &b.repeat(n);
    let err = |body: &str| super::fail(&super::app(body)).0;
    let e = err(&nest("<box>", "", "</box>", 5000));
    assert!(e.contains("nested more than 200 deep"), "{e}");
    for (a, b) in [("(", ")"), ("!", ""), ("-", ""), ("true ? 1 : ", "")] {
        let e = err(&format!("<text>{{{{ {} }}}}</text>", nest(a, "1", b, 5000)));
        assert!(e.contains("levels deep"), "{a}: {e}");
    }
    let e = err(&format!(
        "<text>{{{{ {} }}}}</text>",
        nest("1 + ", "1", "", 5000)
    ));
    assert!(e.contains("more than 1000 values"), "{e}");
    // Each twice in the next: a million by the twentieth.
    let mut parts = String::from("<component name=\"c0\"><box /></component>");
    for i in 1..25 {
        let c = i - 1;
        parts += &format!("<component name=\"c{i}\"><col><c{c} /><c{c} /></col></component>");
    }
    let e = super::fail(&format!("{parts}<template><c24 /></template>")).0;
    assert!(e.contains("more than 100000 elements"), "{e}");
    // As deep as they may be, still fits.
    super::code(&super::app(&nest("<box>", "", "</box>", 199)));
}
