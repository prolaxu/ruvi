//! Every page in `ui/`, driven through ruvi's engine: a module per feature,
//! and `kit` for the components. One program, because each holds all of ruvi:
//! `cargo test -p ruvi-tests kit::buttons` runs a part of it.

mod app;
mod background;
mod board;
mod checks;
mod clipping;
mod conditions;
mod deep;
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
mod nested;
mod overlays;
mod overlays2;
mod reader;
mod repaint;
mod roving;
mod rowpops;
mod scrolling;
mod showing;
mod slots;
mod spaces;
mod stress;
mod touch;
mod uneven;
mod utilities;
mod windows;
