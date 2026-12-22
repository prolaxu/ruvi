//! [`View`]: what generated code implements and the engine runs.

use crate::{BoxInstance, Meta, TextLabel};

/// What the generated `UiState` gives the runtime. You do not implement this
/// yourself: `rui-build` does, from the `.rui` file.
pub trait View {
    /// Places every box and label for a window of `width` x `height` logical
    /// pixels and returns the content height (more than `height` when the page
    /// scrolls). `measure(text, size, weight, wrap)` returns real text sizes.
    fn layout(
        &mut self,
        width: f32,
        height: f32,
        measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2],
    ) -> f32;
    fn boxes(&self) -> &[BoxInstance];
    fn texts(&self) -> &[TextLabel];
    fn meta(&self) -> &'static Meta;
    /// True when something that takes part in the layout changed since the
    /// last one: a text, a size, what is shown. Colors do not count.
    fn dirty(&self) -> bool;
    /// Brings what is shown up to date with the state; called after every
    /// event. Returns true if anything changed.
    fn sync(&mut self) -> bool {
        false
    }
    /// Runs the `@click` action of the element with this id, if it has one.
    /// `id` is empty for a click on nothing in particular.
    fn action(&mut self, id: &str, item: Option<usize>) -> bool {
        let _ = (id, item);
        false
    }
    /// Runs the `@drag` handler of the element with this id, with the
    /// pointer at `x`, `y` across it (0 to 1); `start` when it was just
    /// pressed. Returns true if it has one.
    fn drag(&mut self, id: &str, x: f32, y: f32, start: bool, item: Option<usize>) -> bool {
        let _ = (id, x, y, start, item);
        false
    }
    /// Runs the `@keydown` handler `id` has for `key` (`left`, `ctrl.s`).
    /// Returns true if it has one.
    fn keydown(&mut self, id: &str, key: &str, item: Option<usize>) -> bool {
        let _ = (id, key, item);
        false
    }
    /// Runs the `@contextmenu` handler `id`.
    fn context(&mut self, id: &str, item: Option<usize>) -> bool {
        let _ = (id, item);
        false
    }
    /// Where the last right click was, for overlays placed at the pointer.
    fn set_pointer(&mut self, at: [f32; 2]) {
        let _ = at;
    }
    /// Runs the `@close` of overlay `layer` (`Meta::layers` index).
    fn close(&mut self, layer: usize) -> bool {
        let _ = layer;
        false
    }
    /// Which boxes are disabled; empty if none can be.
    fn off(&self) -> &[bool] {
        &[]
    }
    /// Gives a key to the focused `input` box, if any. Returns true if it
    /// used the key; then the app does not see it.
    fn key(&mut self, key: &crate::KeyPress) -> bool {
        let _ = key;
        false
    }
    /// The focused text box: its text, caret and label.
    fn editing(&mut self) -> Option<crate::Editing<'_>> {
        None
    }
    /// The runtime changed the focused text (paste, cut): runs its `@change`.
    fn edited(&mut self) {}
    /// The first row a virtual list (`Meta::lists` index) shows.
    fn window(&self, list: usize) -> usize {
        let _ = list;
        0
    }
    /// Shows rows from `first` on in a virtual list. Returns true if that
    /// changed what it shows.
    fn set_window(&mut self, list: usize, first: usize) -> bool {
        let _ = (list, first);
        false
    }
    /// The content height of `<scroll>` area `area`, from the last layout.
    fn extent(&self, area: usize) -> f32 {
        let _ = area;
        0.0
    }
    /// How far the anchor of overlay `layer` (`Meta::layers` index) has been
    /// scrolled, for the next layout.
    fn set_scrolled(&mut self, layer: usize, y: f32) {
        let _ = (layer, y);
    }
    /// What `<img>` box `index` shows.
    fn image(&self, index: usize) -> Option<crate::ImageSrc<'_>> {
        let _ = index;
        None
    }
}
