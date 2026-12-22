//! Creates a new rui app: a working todo list to start from, with a folder
//! each for pages, components, stores and tests.
//!
//! ```text
//! cargo run -p rui-build --bin rui-new -- ~/code/my-app
//! cd ~/code/my-app && cargo run
//! ```
//!
//! The app depends on this checkout of rui by path.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// A file kept under its own name in `template/`.
macro_rules! template {
    ($file:literal) => {
        ($file, include_str!(concat!("../../template/", $file)))
    };
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir] = args.as_slice() else {
        eprintln!("usage: rui-new DIR    (creates a new rui app in DIR)");
        return ExitCode::from(2);
    };
    match create(Path::new(dir)) {
        Ok(name) => {
            println!("Created {name} in {dir}. Run it with:\n\n    cd {dir} && cargo run\n");
            println!("Start at ui/app.rui; README.md says what goes where.");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("rui-new: {e}");
            ExitCode::FAILURE
        }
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
    let title: String = name
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect::<Vec<_>>()
        .join(" ");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("cannot find rui's crates")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let path = |c: &str| crates.join(c).display().to_string().replace('\\', "/");

    let fill = |text: &str| {
        text.replace("__NAME__", &name)
            .replace("__CRATE__", &name.replace('-', "_"))
            .replace("__TITLE__", &title)
            .replace("__RUI__", &path("rui"))
            .replace("__RUI_BUILD__", &path("rui-build"))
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

/// The new app's files, from `template/`. The first two have other names
/// there, so Cargo and git don't take that folder for a project.
const TEMPLATE: &[(&str, &str)] = &[
    ("Cargo.toml", include_str!("../../template/Cargo.toml.in")),
    (".gitignore", include_str!("../../template/gitignore")),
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
            rui_build::check_str(&text, &name).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
