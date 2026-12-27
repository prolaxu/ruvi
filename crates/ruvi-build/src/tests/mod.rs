//! Validation and codegen tests. Layout results are tested by running the
//! generated code, in the examples.

use crate::model::*;
use crate::{compile_str, parse, Error};

mod classes;
mod components;
mod fields;
mod forms;
mod icons;
mod lists;
mod models;
mod mutations;
mod routes;
mod slots;
mod stores;
mod styles;
mod syntax;
mod themes;

fn ui(src: &str) -> Ui {
    parse::parse(src, "test.rui").unwrap_or_else(|e| panic!("{e}"))
}

fn code(src: &str) -> String {
    compile_str(src, "test.rui").unwrap_or_else(|e| panic!("{e}"))
}

/// The numbers of a color as written: one of a token is off by less than a
/// screen can show, see `theme.rs`.
fn plain(c: [f32; 4]) -> [f32; 4] {
    c.map(|v| (v * 25500.0).round() / 25500.0)
}

/// The message and line of a schema error.
fn fail(src: &str) -> (String, u32) {
    match compile_str(src, "test.rui") {
        Err(Error::Schema { message, line, .. }) => (message, line),
        Err(e) => panic!("expected a schema error, got {e}"),
        Ok(_) => panic!("expected an error for {src}"),
    }
}

/// A store used by most tests, as a `.rui` `<rscript>`.
const SYS: &str = r##"<rscript>
#[derive(ruvi::Store)]
pub struct Sys {
    pub load: f32,
    pub accent: ruvi::Color,
    pub status: String,
    pub count: u32,
    #[ruvi(max = 3)]
    pub procs: Vec<Proc>,
    secret: u8,
}

#[derive(ruvi::Item)]
pub struct Proc {
    pub name: String,
    pub cpu: f32,
    pub tint: [f32; 4],
}

impl Sys {
    pub fn busy(&self) -> bool { self.load > 50.0 }
    pub fn label(&self) -> String { format!("{}", self.secret) }
    pub fn twice(&self) -> f32 { self.inner() * 2.0 }
    fn inner(&self) -> f32 { self.load }
    pub fn reset(&mut self) {}
    pub fn pick(&mut self, index: usize) { let _ = index; }
    pub fn save(&mut self) -> Result<(), String> { Ok(()) }
    fn hidden(&mut self) {}
}
</rscript>
"##;

/// `SYS` and a template.
fn app(template: &str) -> String {
    format!("{SYS}<template>{template}</template>")
}

fn with_files(main: &str, files: &[(&str, &str)]) -> Result<Ui, Error> {
    let files: Vec<(std::path::PathBuf, String)> = files
        .iter()
        .map(|(p, s)| (std::path::PathBuf::from(p), s.to_string()))
        .collect();
    let load = move |p: &std::path::Path| {
        files
            .iter()
            .find(|(f, _)| p.ends_with(f)) // linked Rust comes as a full path
            .map(|(_, s)| s.clone())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no such file"))
    };
    parse::parse_with(main, "app/main.rui", &load, false)
}

const BOARD: &str = r##"<rscript>
#[derive(ruvi::Store)]
pub struct Board {
    #[ruvi(max = 4)]
    pub cols: Vec<Col>,
    #[ruvi(max = 100)]
    pub big: Vec<Col>,
}

#[derive(ruvi::Item)]
pub struct Col {
    pub name: String,
    #[ruvi(max = 5)]
    pub cards: Vec<Card>,
    #[ruvi(max = 100)]
    pub many: Vec<Card>,
}

#[derive(ruvi::Item)]
pub struct Card {
    pub title: String,
    pub cards: Vec<Card>,
}

impl Board {
    pub fn open(&mut self, col: usize) { let _ = col; }
    pub fn move_card(&mut self, col: usize, card: usize) { let _ = (col, card); }
}
</rscript>
"##;

fn board(template: &str) -> String {
    format!("{BOARD}<template>{template}</template>")
}
