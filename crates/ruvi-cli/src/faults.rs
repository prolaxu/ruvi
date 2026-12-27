//! What is wrong with a build, or with an app that crashed: the message, and
//! the line of code it is about. Read from what cargo and the app print.

use ruvi::dev::Value;
use std::path::{Path, PathBuf};

/// One thing that is wrong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fault {
    /// It stops the build; else it is a warning.
    pub error: bool,
    /// The app ran and crashed with it.
    pub crash: bool,
    /// rustc's number for it, like `E0308`.
    pub code: String,
    pub message: String,
    /// What to do about it, and other notes.
    pub notes: Vec<String>,
    /// The file as it is shown, and where it is; empty if it isn't about one.
    pub file: String,
    pub path: PathBuf,
    /// From 1.
    pub line: usize,
    pub col: usize,
    /// How many characters it is about, 0 if that isn't known.
    pub len: usize,
}

/// A line of code around a [`Fault`].
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub number: usize,
    pub text: String,
    /// The line it is about.
    pub here: bool,
}

/// Lines shown before and after the one it is about.
const AROUND: usize = 3;

impl Fault {
    /// `ui/app.rui:12:5`, or nothing.
    pub fn place(&self) -> String {
        match self.file.is_empty() {
            true => String::new(),
            false => format!("{}:{}:{}", self.file, self.line, self.col),
        }
    }

    /// The code it is about, with some around it.
    pub fn excerpt(&self) -> Vec<Line> {
        let source = match self.file.is_empty() {
            true => return Vec::new(),
            false => std::fs::read_to_string(&self.path).unwrap_or_default(),
        };
        let from = self.line.saturating_sub(AROUND + 1);
        let lines = source.lines().enumerate().skip(from);
        lines
            .take(self.line + AROUND - from)
            .map(|(i, text)| Line {
                number: i + 1,
                text: text.replace('\t', "    "),
                here: i + 1 == self.line,
            })
            .collect()
    }

    /// All of it as text, to paste somewhere.
    pub fn text(&self) -> String {
        let kind = if self.error { "error" } else { "warning" };
        let mut out = match self.code.is_empty() {
            true => format!("{kind}: {}", self.message),
            false => format!("{kind}[{}]: {}", self.code, self.message),
        };
        if !self.file.is_empty() {
            out += &format!("\n  at {}", self.place());
        }
        for l in self.excerpt() {
            let mark = if l.here { '>' } else { ' ' };
            out += &format!("\n{mark} {:>4} | {}", l.number, l.text);
        }
        for n in &self.notes {
            out += &format!("\n{n}");
        }
        out
    }
}

/// One of cargo's JSON messages: a `Fault` if it is about the code of a
/// package here, and the text to print for it.
pub fn from_cargo(m: &Value) -> Option<(Option<Fault>, String)> {
    if m.text("reason") != "compiler-message" {
        return None;
    }
    let root = Path::new(m.text("manifest_path")).parent();
    let d = m.get("message")?;
    let printed = d.text("rendered").trim_end().to_string();
    let error = d.text("level").starts_with("error");
    // `aborting due to 2 previous errors`, `3 warnings emitted`.
    let sums_up = d.get("spans").is_none_or(|s| s.items().is_empty()) && {
        let m = d.text("message");
        m.contains("aborting due to")
            || m.contains("warnings emitted")
            || m.contains("warning emitted")
    };
    if sums_up || !error && d.text("level") != "warning" {
        return Some((None, printed));
    }
    let mut notes = Vec::new();
    for c in d.get("children").map_or(&[][..], Value::items) {
        let said = c.text("message");
        // Where to turn a warning off isn't worth the room.
        if !said.is_empty() && !said.contains("on by default") {
            notes.push(format!("{}: {said}", c.text("level")));
        }
        let spans = c.get("spans").map_or(&[][..], Value::items);
        for s in spans
            .iter()
            .filter(|s| !s.text("suggested_replacement").is_empty())
        {
            notes.push(format!(
                "  write: {}",
                s.text("suggested_replacement").trim()
            ));
        }
    }
    let mut fault = Fault {
        error,
        code: d.get("code").map_or("", |c| c.text("code")).into(),
        message: d.text("message").into(),
        notes,
        ..Fault::default()
    };
    let spans = d.get("spans").map_or(&[][..], Value::items);
    let main = spans
        .iter()
        .find(|s| s.get("is_primary") == Some(&Value::Bool(true)));
    if let Some(s) = main {
        let s = outermost(s);
        let label = s.text("label");
        if !label.is_empty() {
            fault.notes.insert(0, label.into());
        }
        fault.line = s.num("line_start") as usize;
        fault.col = s.num("column_start") as usize;
        if s.num("line_end") == s.num("line_start") {
            fault.len = (s.num("column_end") - s.num("column_start")).max(0.0) as usize;
        }
        locate(&mut fault, s.text("file_name"), root);
    }
    Some((Some(fault), printed))
}

/// Where a macro is used, for a span inside what it made.
fn outermost(mut span: &Value) -> &Value {
    while let Some(site) = span.get("expansion").and_then(|e| e.get("span")) {
        // `include_ui!` is where all the generated code is: that says less.
        if site.text("file_name").is_empty() || span.text("file_name").contains(".rui.") {
            break;
        }
        span = site;
    }
    span
}

/// Finds the file that cargo calls `name`: as it is from the workspace's
/// folder, which is `root` or one around it.
fn locate(fault: &mut Fault, name: &str, root: Option<&Path>) {
    let root = root.unwrap_or(Path::new("."));
    if let Some(rui) = script(name).and_then(|key| find_rui(root, &key)) {
        fault.path = rui;
    } else {
        let found = root.ancestors().map(|d| d.join(name)).find(|p| p.is_file());
        fault.path = found.unwrap_or_else(|| root.join(name));
    }
    // With `/` on Windows too, as the errors of the build have it.
    fault.file = match fault.path.strip_prefix(root) {
        Ok(p) => p
            .iter()
            .map(|d| d.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => name.into(),
    };
}

/// The Rust of a `.rui` file is written to `.../scripts/ui_app.rui.0.rs`, with
/// the lines where they were: what is left of the name of the `.rui` file.
fn script(name: &str) -> Option<String> {
    let file = Path::new(name).file_name()?.to_str()?;
    let (stem, _) = file.strip_suffix(".rs")?.rsplit_once('.')?;
    stem.ends_with(".rui").then(|| flat(stem))
}

fn flat(name: &str) -> String {
    let keep = |c: char| if c.is_alphanumeric() { c } else { '_' };
    name.chars().map(keep).collect()
}

fn find_rui(root: &Path, key: &str) -> Option<PathBuf> {
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = e.path();
            let name = e.file_name();
            if path.is_dir() {
                if name != "target" && !name.to_string_lossy().starts_with('.') {
                    dirs.push(path);
                }
                continue;
            }
            let shown = path.strip_prefix(root).ok()?.to_string_lossy();
            if shown.ends_with(".rui") && flat(&shown) == key {
                return Some(path);
            }
        }
    }
    None
}

/// Reads lines as they are printed, for faults that have no message of their
/// own: what a build script says of a `.rui` file, and a panic.
#[derive(Debug, Default)]
pub struct Reader {
    /// The folder of the package whose build script failed.
    root: PathBuf,
    /// One that goes on in the next lines.
    open: Option<Fault>,
}

impl Reader {
    /// For what an app in `root` prints.
    pub fn of(root: PathBuf) -> Self {
        Self { root, open: None }
    }

    /// Takes a line without colors; returns a fault that ended with it.
    pub fn line(&mut self, line: &str) -> Option<Fault> {
        let said = line.trim();
        if let Some(rest) = said.split_once("custom build command for `") {
            // `counter v0.1.0 (/home/me/counter)`
            let root = rest.1.split_once('(').and_then(|r| r.1.split_once(')'));
            if let Some((root, _)) = root {
                self.root = root.into();
            }
        }
        if let Some(new) = self.starts(said) {
            return self.open.replace(new);
        }
        let ends = said.is_empty()
            || ["warning:", "error:", "note: run with", "stack backtrace"]
                .iter()
                .any(|s| said.starts_with(s));
        match &mut self.open {
            Some(_) if ends => self.open.take(),
            Some(f) if f.message.is_empty() => {
                f.message = said.into();
                None
            }
            Some(f) if f.notes.len() < 20 => {
                f.notes.push(said.into());
                None
            }
            _ => None,
        }
    }

    /// The last one, when there are no more lines.
    pub fn end(&mut self) -> Option<Fault> {
        self.open.take()
    }

    fn starts(&self, said: &str) -> Option<Fault> {
        let mut fault = Fault {
            error: true,
            ..Fault::default()
        };
        if let Some((_, at)) = said.split_once("panicked at ") {
            // `src/lib.rs:5:9:`, and the message in the next line.
            let (file, line, col, rest) = place(at)?;
            (fault.line, fault.col) = (line, col);
            (fault.crash, fault.message) = (true, rest.into());
            locate(&mut fault, file, Some(&self.root));
            return Some(fault);
        }
        let (file, line, col, rest) = place(said.strip_prefix("error: ")?)?;
        // An icon of the app's own can be what is wrong.
        if !file.ends_with(".rui") && !file.ends_with(".svg") {
            return None;
        }
        (fault.line, fault.col, fault.message) = (line, col, rest.into());
        locate(&mut fault, file, Some(&self.root));
        Some(fault)
    }
}

/// Takes `ui/app.rui:12:5: message` apart.
fn place(text: &str) -> Option<(&str, usize, usize, &str)> {
    for (i, _) in text.match_indices(':') {
        let mut rest = text[i + 1..].splitn(3, ':');
        let number = |s: Option<&str>| s.and_then(|s| s.trim().parse::<usize>().ok());
        // A path on Windows has a `:` too.
        if let (Some(line), Some(col)) = (number(rest.next()), number(rest.next())) {
            return Some((&text[..i], line, col, rest.next().unwrap_or("").trim()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ruvi-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("ui/parts")).expect("a folder");
        let page = "<template>\n    <col>\n\t<bnt />\n    </col>\n</template>\n";
        std::fs::write(dir.join("ui/parts/my-page.rui"), page).expect("saved");
        dir
    }

    #[test]
    fn a_mistake_in_an_icon() {
        let mut reader = Reader::default();
        let said = "error: ui/icons/logo.svg:4:2: an icon can't have <text> (for the icon 'logo')";
        assert!(reader.line(said).is_none());
        let f = reader.end().expect("a fault");
        assert_eq!(f.place(), "ui/icons/logo.svg:4:2");
        assert!(f.message.starts_with("an icon can't have <text>"));
        assert!(reader.line("error: ui/logo.png:4:2: no").is_none());
        assert!(reader.end().is_none());
    }

    #[test]
    fn a_mistake_in_a_rui_file() {
        let dir = folder("fault");
        let said = format!(
            "error: failed to run custom build command for `app v0.1.0 ({})`

Caused by:
  process didn't exit successfully: `/t/build-script-build` (exit status: 1)
  --- stdout
  cargo:rerun-if-changed=ui/app.rui

  --- stderr
  error: ui/parts/my-page.rui:3:2: unknown element <bnt>
  did you mean <btn>?
warning: build failed, waiting for other jobs to finish...",
            dir.display()
        );
        let mut reader = Reader::default();
        let found: Vec<Fault> = said.lines().filter_map(|l| reader.line(l)).collect();
        let [f] = found.as_slice() else {
            panic!("{found:?}")
        };
        assert_eq!(f.place(), "ui/parts/my-page.rui:3:2");
        assert_eq!(
            (f.error, f.message.as_str()),
            (true, "unknown element <bnt>")
        );
        assert_eq!(f.notes, ["did you mean <btn>?"]);
        let code: Vec<_> = f
            .excerpt()
            .into_iter()
            .map(|l| (l.number, l.here))
            .collect();
        assert_eq!(
            code,
            [(1, false), (2, false), (3, true), (4, false), (5, false)]
        );
        assert!(f.text().contains(">    3 |     <bnt />"), "{}", f.text());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_mistake_rustc_finds() {
        let dir = folder("rustc");
        let root = Value::from(dir.join("Cargo.toml").to_string_lossy().into_owned());
        let m = format!(
            r#"{{"reason":"compiler-message","manifest_path":{root},"message":{{"rendered":"error[E0308]: mismatched\n","level":"error","message":"mismatched types","code":{{"code":"E0308"}},"spans":[{{"file_name":"/t/out/ruvi/scripts/ui_parts_my_page.rui.0.rs","line_start":2,"line_end":2,"column_start":5,"column_end":10,"is_primary":true,"label":"expected `u8`"}}],"children":[{{"level":"help","message":"try this","spans":[{{"suggested_replacement":"1u8"}}]}}]}}}}"#
        );
        let (f, printed) = from_cargo(&Value::parse(&m).expect("JSON")).expect("a message");
        let f = f.expect("a fault");
        assert_eq!(
            f.place(),
            "ui/parts/my-page.rui:2:5",
            "where it was written"
        );
        assert_eq!((f.len, f.code.as_str()), (5, "E0308"));
        assert_eq!(f.notes, ["expected `u8`", "help: try this", "  write: 1u8"]);
        assert_eq!(printed, "error[E0308]: mismatched");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_crash() {
        let mut reader = Reader::of("/app".into());
        assert_eq!(reader.line("hello"), None);
        let said = [
            "thread 'main' (71) panicked at src/lib.rs:5:9:",
            "index out of bounds",
        ];
        assert!(said.iter().all(|l| reader.line(l).is_none()));
        let f = reader
            .line("note: run with `RUST_BACKTRACE=1`")
            .expect("it");
        assert!(f.crash);
        assert_eq!(
            (f.place(), f.message),
            ("src/lib.rs:5:9".into(), "index out of bounds".into())
        );
        assert_eq!(
            place(r"C:\a\b.rui:3:4: no"),
            Some((r"C:\a\b.rui", 3, 4, "no"))
        );
    }
}
