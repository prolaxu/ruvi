//! `ruvi new`: a working to-do app to start from, with a folder each for
//! pages, components, stores and tests.
//!
//! It depends on ruvi by path if the command was built from a checkout of it,
//! and else on the version the command is.

use crate::term::{bold, cyan, dim, fail, green, misused};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// A file kept under its own name in `template/`.
macro_rules! template {
    ($file:literal) => {
        ($file, include_str!(concat!("../template/", $file)))
    };
}

pub const HELP: &str = "\
Makes a new app in a folder of its own: a small to-do list with two pages, a
shared store, a theme and tests.

Usage: ruvi new <folder>

The folder's name is the app's: `ruvi new ~/code/my-app` makes \"My App\".";

pub fn run(args: &[String]) -> ExitCode {
    let dir = match args {
        [dir] if !dir.starts_with('-') => dir,
        _ => {
            return misused("which folder? For example `ruvi new my-app`");
        }
    };
    if let Err(e) = create(Path::new(dir)) {
        return fail(e);
    }
    git(Path::new(dir));
    // `ruvi dev` is not on every system.
    let (start, does) = match cfg!(unix) {
        true => ("ruvi dev", "opens it, and again after each change"),
        false => ("cargo run", "opens it"),
    };
    println!("{} {}\n", green("Created"), bold(dir));
    println!("  {}", cyan(format!("cd {dir}")));
    println!("  {}     {}", cyan(start), dim(does));
    println!(
        "  {}   {}\n",
        cyan("cargo test"),
        dim("tests it without a window")
    );
    println!("The window is in ui/app.rui, and README.md says what goes where.");
    ExitCode::SUCCESS
}

/// Makes it a git repository, as `cargo new` does, unless it is in one or
/// there is no git.
fn git(dir: &Path) {
    let git = |args: &[&str]| {
        let mut c = Command::new("git");
        c.current_dir(dir).args(args);
        c.stdout(Stdio::null()).stderr(Stdio::null()).status()
    };
    if git(&["rev-parse", "--is-inside-work-tree"]).is_ok_and(|s| !s.success()) {
        let _ = git(&["init", "--quiet"]);
    }
}

fn create(dir: &Path) -> Result<String, String> {
    if dir.exists() && dir.read_dir().map_err(|e| e.to_string())?.next().is_some() {
        return Err(format!("{} exists and is not empty", dir.display()));
    }
    let name: String = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("the directory needs a name")?
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(format!(
            "'{name}' must start with a letter to be a crate name"
        ));
    }
    if TAKEN.contains(&name.as_str()) {
        return Err(format!(
            "an app can't be called `{name}`: Rust or ruvi has that name"
        ));
    }
    let title: String = name
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect::<Vec<_>>()
        .join(" ");
    let from = |c: &str| dependency(Path::new(env!("CARGO_MANIFEST_DIR")), c);

    let fill = |text: &str| {
        text.replace("__NAME__", &name)
            .replace("__CRATE__", &name.replace('-', "_"))
            .replace("__TITLE__", &title)
            .replace("__RUVI__", &from("ruvi"))
            .replace("__RUVI_BUILD__", &from("ruvi-build"))
    };
    for (file, text) in TEMPLATE {
        let p: PathBuf = dir.join(file);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, fill(text)).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(name)
}

/// Names cargo or rustc would refuse later, with an error that is harder to
/// understand.
const TAKEN: &[&str] = &[
    "ruvi",
    "ruvi-build",
    "test",
    "core",
    "std",
    "alloc",
    "proc-macro",
    "build",
    "deps",
    "examples",
    "incremental",
    "as",
    "async",
    "await",
    "box",
    "break",
    "const",
    "continue",
    "crate",
    "do",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "priv",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
];

/// What a new app's `Cargo.toml` says for ruvi's `name`: the folder beside
/// this crate's own, `here`, if this was built from a checkout. If cargo got
/// it from git, this version's tag, as cargo may clear its own checkouts any
/// time. Else the version, from crates.io.
fn dependency(here: &Path, name: &str) -> String {
    let version = env!("CARGO_PKG_VERSION");
    if here.components().any(|c| c.as_os_str() == "checkouts") {
        let git = env!("CARGO_PKG_REPOSITORY");
        return format!("{{ git = {git:?}, tag = \"v{version}\" }}");
    }
    let beside = here.parent().map(|crates| crates.join(name));
    match beside.and_then(|p| p.canonicalize().ok()) {
        Some(p) => format!("{{ path = {:?} }}", p.display().to_string()),
        None => format!("{version:?}"),
    }
}

/// The new app's files, from `template/`. The first two have other names
/// there, so Cargo and git don't take that folder for a project.
const TEMPLATE: &[(&str, &str)] = &[
    ("Cargo.toml", include_str!("../template/Cargo.toml.in")),
    (".gitignore", include_str!("../template/gitignore")),
    template!("README.md"),
    template!("build.rs"),
    template!("src/lib.rs"),
    template!("src/main.rs"),
    template!("ui/app.rui"),
    template!("ui/theme.rui"),
    template!("ui/pages/todos-page.rui"),
    template!("ui/pages/about-page.rui"),
    template!("ui/components/todo-item.rui"),
    template!("ui/stores/nav.rs"),
    template!("ui/stores/todos.rs"),
    template!("tests/app.rs"),
    template!("tests/components.rs"),
    template!("tests/ui/todo-item.rui"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depends_on_ruvi_where_it_is() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = dependency(here, "ruvi");
        assert!(
            path.starts_with("{ path = ") && path.contains("ruvi"),
            "{path}"
        );
        let version = env!("CARGO_PKG_VERSION");
        let installed = dependency(Path::new("/registry/src/ruvi-cli-0.2.0"), "ruvi");
        assert_eq!(installed, format!("{version:?}"));
        let cargos = here.join("../../checkouts/../crates/ruvi-cli");
        let tag = format!(r#"{{ git = "https://github.com/prolaxu/ruvi", tag = "v{version}" }}"#);
        assert_eq!(dependency(&cargos, "ruvi"), tag);
    }

    #[test]
    fn refuses_names_that_cannot_be_built() {
        for name in ["ruvi", "test", "Async", "7up"] {
            let dir = std::env::temp_dir().join("ruvi-names").join(name);
            assert!(create(&dir).is_err(), "{name}");
            assert!(!dir.exists(), "{name}: nothing is left");
        }
    }

    /// No file is forgotten, and every `.rui` in it checks.
    #[test]
    fn the_template_is_whole() {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).expect("a folder").flatten() {
                match e.path() {
                    p if p.is_dir() => walk(&p, out),
                    p => out.push(p),
                }
            }
        }
        let mut files = Vec::new();
        walk(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("template"),
            &mut files,
        );
        assert_eq!(files.len(), TEMPLATE.len(), "{files:?}");
        for f in files
            .iter()
            .filter(|f| f.extension().is_some_and(|x| x == "rui"))
        {
            let text = std::fs::read_to_string(f).expect("a file");
            let name = f.display().to_string();
            ruvi_build::check_str(&text, &name).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
