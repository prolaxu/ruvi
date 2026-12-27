//! Every page in `ui/` but the kit's, driven through ruvi's engine: a module
//! per feature. `cargo test -p ruvi-tests --test pages scrolling` runs a part.

mod app;
mod background;
mod board;
mod cells;
mod checks;
mod clipping;
mod conditions;
mod deep;
mod disabled;
mod effects;
mod events;
mod fields;
mod files;
mod flow;
mod forms;
mod frames;
mod free;
mod gestures;
mod grid;
mod helpers;
mod icons;
mod keyed;
mod keys;
mod layers;
mod models;
mod narrow;
mod nested;
mod ordered;
mod overlays;
mod overlays2;
mod pinned;
mod reader;
mod repaint;
mod routes;
mod roving;
mod rowpops;
mod scrolling;
mod server;
mod shapes;
mod showing;
mod slots;
mod spaces;
mod stays;
mod stress;
mod submenus;
mod table;
mod tables;
mod theme;
mod tips;
mod touch;
mod turned;
mod uneven;
mod utilities;
mod watches;
mod windows;

/// The boxes with this `id` as they are laid out, a row's copies too.
fn places<V: ruvi::View>(s: &ruvi::testing::Screen<V>, id: &str) -> Vec<[f32; 4]> {
    let all = s.ui().meta().box_ids.iter().zip(s.ui().boxes());
    let own = all.filter(|(b, r)| **b == Some(id) && r.rect[2] > 0.0);
    own.map(|(_, r)| r.rect).collect()
}

/// The first of them.
fn place<V: ruvi::View>(s: &ruvi::testing::Screen<V>, id: &str) -> [f32; 4] {
    *places(s, id)
        .first()
        .unwrap_or_else(|| panic!("{id} doesn't show"))
}

/// Where they are drawn.
fn drawn<V: ruvi::View>(s: &ruvi::testing::Screen<V>, id: &str) -> Vec<[f32; 4]> {
    let all = s.ui().meta().box_ids.iter().zip(s.drawn());
    let own = all.filter(|(b, r)| **b == Some(id) && r.rect[2] > 0.0);
    own.map(|(_, r)| r.rect).collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}
