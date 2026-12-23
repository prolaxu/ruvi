//! Every page in `ui/`, driven through rui's engine: a module per feature,
//! and `kit` for the components. One program, because each holds all of rui:
//! `cargo test -p rui-tests kit::buttons` runs a part of it.

mod app;
mod background;
mod board;
mod checks;
mod clipping;
mod disabled;
mod effects;
mod events;
mod fields;
mod free;
mod grid;
mod keyed;
mod keys;
mod kit;
mod layers;
mod models;
mod narrow;
mod overlays;
mod reader;
mod repaint;
mod scrolling;
mod showing;
mod spaces;
mod utilities;
