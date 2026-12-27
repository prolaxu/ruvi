//! Compiles `.rui` UI files to Rust at build time.
//!
//! Call it from `build.rs`; include the result with `ruvi::include_ui!`:
//!
//! ```no_run
//! // in build.rs's main()
//! ruvi_build::compile("app.rui");
//! ```
//!
//! Everything is resolved here: tokens, classes, padding, margins and the
//! position of every box and label. A mistake in the `.rui` file fails the
//! build with its file, line and column. See the repository README for the
//! schema.

mod codegen;
mod expr;
mod icons;
mod kit;
mod model;
mod palette;
mod parse;
mod region;
mod rust;
mod setup;
mod subset;
mod svg;
mod theme;
mod utility;
mod words;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Why a `.rui` file could not be compiled.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// Reading the source or writing the output failed.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The file is not well-formed XML.
    Xml {
        file: String,
        line: u32,
        col: u32,
        message: String,
    },
    /// The file is XML but not a valid UI: unknown element or attribute,
    /// bad value, undefined token, class or variable, and so on.
    Schema {
        file: String,
        line: u32,
        col: u32,
        message: String,
    },
    /// `OUT_DIR` is not set: `compile` must run inside a build script.
    NoOutDir,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Error::Xml {
                file,
                line,
                col,
                message,
            } => write!(f, "{file}:{line}:{col}: invalid XML: {message}"),
            Error::Schema {
                file,
                line,
                col,
                message,
            } => write!(f, "{file}:{line}:{col}: {message}"),
            Error::NoOutDir => {
                f.write_str("OUT_DIR is not set; call ruvi_build::compile from build.rs")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Checks `.rui` source without generating code: the same errors a build
/// would report. `file` is its path, for messages and for finding the files it
/// imports. A `<module>` file (one that is imported) is checked on its own.
pub fn check_str(source: &str, file: &str) -> Result<(), Error> {
    with_room(|| {
        parse::parse_with(source, file, &|p: &Path| std::fs::read_to_string(p), true).map(|_| ())
    })
}

/// `path` for messages, and for what is kept in the app: with `/` on every
/// system, as in an import.
pub(crate) fn shown(path: &Path) -> String {
    let path = path.display().to_string();
    match cfg!(windows) {
        true => path.replace('\\', "/"),
        false => path,
    }
}

/// What a window says about its app, for tools that package it.
pub struct About {
    pub title: String,
    /// `app-id`, if it has one.
    pub app_id: Option<String>,
    /// The absolute path of `icon`, if it has one.
    pub icon: Option<PathBuf>,
}

/// Reads the window at `path`.
pub fn about(path: impl AsRef<Path>) -> Result<About, Error> {
    let path = path.as_ref();
    let source = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.into(),
        source,
    })?;
    let ui = with_room(|| parse::parse(&source, &shown(path)))?;
    Ok(About {
        title: ui.title,
        app_id: ui.app_id,
        icon: ui.icon,
    })
}

/// Compiles `path` (relative to the crate root) for `ruvi::include_ui!`.
///
/// On error, prints it and fails the build. Use [`try_compile`] to handle
/// errors yourself.
pub fn compile(path: impl AsRef<Path>) {
    if let Err(e) = try_compile(path) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

/// The same file as `ruvi`'s, which a published crate can't reach into.
const ICONS: &[u8] = include_bytes!("../assets/icons.ttf");
static ALL_ICONS: AtomicBool = AtomicBool::new(false);

/// Call it before [`compile`] in a program with very many `.rui` files. They
/// share one font with every icon (160 KB); otherwise each has a small one
/// with the icons it shows (2 KB and up). A file that shows an icon of your
/// own, from `<icons>`, still has one for itself.
pub fn share_icons() {
    ALL_ICONS.store(true, Relaxed);
}

/// Compiles every `.rui` file directly in `dir`, each for
/// `ruvi::include_ui!("<file stem>")`: the pages that test components, for
/// example (`ruvi_build::compile_dir("tests/ui")`). Adding a file reruns the
/// build script.
///
/// On error, prints it and fails the build.
pub fn compile_dir(dir: impl AsRef<Path>) {
    let dir = dir.as_ref();
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "rui"))
            .collect(),
        Err(e) => {
            eprintln!("error: cannot read '{}': {e}", dir.display());
            std::process::exit(1);
        }
    };
    files.sort();
    for f in files {
        compile(f);
    }
}

/// Compiles `path` into `$OUT_DIR/ruvi/<file stem>.rs` and returns that path.
///
/// Tells Cargo to rerun the build script when `path` changes.
pub fn try_compile(path: impl AsRef<Path>) -> Result<PathBuf, Error> {
    let path = path.as_ref();
    println!("cargo:rerun-if-changed={}", path.display());
    let source = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.into(),
        source,
    })?;
    with_room(|| write_ui(path, &source))
}

fn write_ui(path: &Path, source: &str) -> Result<PathBuf, Error> {
    let mut ui = parse::parse(source, &shown(path))?;
    for f in ui
        .files
        .iter()
        .skip(1)
        .filter(|f| !f.to_string_lossy().starts_with("ruvi:"))
    {
        println!("cargo:rerun-if-changed={}", f.display());
    }
    let out_dir = std::env::var_os("OUT_DIR").ok_or(Error::NoOutDir)?;
    let dir = Path::new(&out_dir).join("ruvi");
    // Inline scripts become files of their own, with the .rui's line numbers.
    for s in &mut ui.scripts {
        if let model::Script::Inline { name, code } = s {
            let file = dir.join("scripts").join(&*name);
            write_if_changed(&file, code)?;
            *s = model::Script::Linked(file);
        }
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let own: Vec<_> = ui.own_icons.iter().map(|(c, g)| (*c, g)).collect();
    let some = !ui.icons.is_empty() && !ALL_ICONS.load(Relaxed);
    if some || !own.is_empty() {
        match subset::subset(ICONS, &ui.icons, &own) {
            Some(font) => {
                let file = dir.join("icons").join(format!("{stem}.ttf"));
                write_if_changed(&file, &font)?;
                ui.icon_font = Some(file);
            }
            // The font with all icons doesn't have the app's own.
            None if !own.is_empty() => {
                return Err(Error::Schema {
                    file: ui.source_name,
                    line: 1,
                    col: 1,
                    message: "its own icons don't fit in a font".into(),
                })
            }
            None => {}
        }
    }
    let code = codegen::generate(&ui);
    let out = dir.join(format!("{stem}.rs"));
    write_if_changed(&out, &code)?;
    Ok(out)
}

/// Writes `text` to `path`, creating its folder. An unchanged file is left
/// alone so its mtime does not trigger rebuilds.
fn write_if_changed(path: &Path, text: impl AsRef<[u8]>) -> Result<(), Error> {
    let text = text.as_ref();
    if std::fs::read(path).ok().as_deref() == Some(text) {
        return Ok(());
    }
    let io = |source| Error::Io {
        path: path.into(),
        source,
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    std::fs::write(path, text).map_err(|source| Error::Io {
        path: path.into(),
        source,
    })
}

/// Compiles `.rui` source to Rust. `file_name` names it in messages; its
/// imports are read relative to it.
pub fn compile_str(source: &str, file_name: &str) -> Result<String, Error> {
    with_room(|| {
        let ui = parse::parse(source, file_name)?;
        Ok(codegen::generate(&ui))
    })
}

/// Runs `f` where elements can be nested deep. Each level takes tens of
/// kilobytes of stack in a debug build, and on Windows a build script's main
/// thread has 1 MB.
fn with_room<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    const STACK: usize = 64 << 20;
    let f = std::sync::Mutex::new(Some(f));
    let run = || {
        let f = f.lock().ok().and_then(|mut f| f.take());
        f.map(|f| f())
    };
    let done = std::thread::scope(|s| {
        let thread = std::thread::Builder::new().stack_size(STACK);
        // Without threads, right here.
        let Ok(t) = thread.spawn_scoped(s, run) else {
            return run();
        };
        t.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
    });
    done.expect("it runs once")
}

#[cfg(test)]
mod tests;
