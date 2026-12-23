//! Reads a `.rui` document and the files it imports, validates them and
//! builds the layout tree.
//!
//! The template syntax is Vue's: `{{ expr }}` in text, `:attr="expr"` to
//! bind, `@click="store.action"`, `v-if` / `v-else-if` / `v-else`,
//! `v-for="(item, i) in store.list"` and `v-model="store.field"`. State lives
//! in Rust: structs with `#[derive(ruvi::Store)]` in `<rscript>`
//! blocks (inline, or `src="file.rs"`), read here with `syn`.
//!
//! Positions are not computed here: codegen turns the tree into layout
//! functions that run with the real window size, so the UI is responsive.
//!
//! The modules, in the order a file is read:
//!
//! - `names`: the attributes, tags, defaults and limits of the language
//! - `context`: what is known so far, and errors
//! - `prepare`: source text to XML, and imports
//! - `document`: the top-level sections
//! - `stores`: stores from `<rscript>` structs
//! - `component`: components and their use sites
//! - `element`: the layout tree
//! - `list`: `v-for`
//! - `overlay`: `<overlay>`
//! - `input`: `v-model` text fields
//! - `action`: `@click` and other handlers
//! - `resolve`: names in expressions
//! - `attrs`: attributes, classes and values

use crate::expr::{self, Access, Resolve};
use crate::model::*;
use crate::rust::{self, Read, RustTy};
use crate::utility;
use crate::Error;
use roxmltree::{Document, Node as XNode};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

mod action;
mod apart;
mod attrs;
mod component;
mod context;
mod document;
mod element;
mod input;
mod list;
mod names;
mod overlay;
mod prepare;
mod resolve;
mod stores;

pub use attrs::{const_name, parse_hex};
// Helpers the modules share.
use apart::*;
use attrs::*;
use component::*;
use context::*;
use names::*;
use prepare::*;
use resolve::*;

/// Reads an imported file.
pub type Loader<'l> = &'l dyn Fn(&Path) -> std::io::Result<String>;

/// One file: its name in messages, its path for resolving imports, its
/// text as roxmltree reads it, and its `<rscript>` bodies.
struct Source {
    name: String,
    path: PathBuf,
    text: String,
    scripts: Vec<RawScript>,
}

/// Parses `source` (named `file`), reading imports from disk relative to it.
pub fn parse(source: &str, file: &str) -> Result<Ui, Error> {
    parse_with(source, file, &|p: &Path| std::fs::read_to_string(p), false)
}

/// Like [`parse`], with imports read by `load`. With `module_ok`, a file whose
/// root is `<module>` is accepted and checked on its own.
pub fn parse_with(source: &str, file: &str, load: Loader, module_ok: bool) -> Result<Ui, Error> {
    let (text, scripts) = prepare(source);
    let mut sources = vec![Source {
        name: file.to_string(),
        path: PathBuf::from(file),
        text,
        scripts,
    }];
    let mut order = Vec::new();
    load_imports(0, &mut sources, &mut order, &mut Vec::new(), load)?;
    let docs = sources
        .iter()
        .map(|s| Document::parse(&s.text).map_err(|e| xml_error(&e, &s.name)))
        .collect::<Result<Vec<_>, _>>()?;
    let names: Vec<String> = sources.iter().map(|s| s.name.clone()).collect();
    let paths: Vec<PathBuf> = sources.iter().map(|s| s.path.clone()).collect();
    let raw_scripts: Vec<Vec<RawScript>> = sources.iter().map(|s| s.scripts.clone()).collect();
    let mut cx = Ctx::new(&docs, &names, &paths, &raw_scripts, load);
    let mut ui = cx.document(&order, module_ok)?;
    let linked = std::mem::take(&mut cx.linked);
    drop(cx);
    ui.files = paths;
    ui.files.extend(linked);
    Ok(ui)
}

fn xml_error(e: &roxmltree::Error, file: &str) -> Error {
    // roxmltree appends " at line:col"; the position has its own fields.
    let message = e.to_string();
    let message = match message.rsplit_once(" at ") {
        Some((m, pos)) if pos.contains(':') => m.to_string(),
        _ => message,
    };
    let (line, col) = place(e.pos().row, e.pos().col);
    Error::Xml {
        file: file.to_string(),
        line,
        col,
        message,
    }
}
