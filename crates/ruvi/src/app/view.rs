//! [`View`]: what generated code implements and the engine runs.

use crate::{BoxInstance, Meta, TextLabel};

/// A step of a drag, for `@drag`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drag {
    /// Where the pointer is across the element, 0 to 1.
    pub x: f32,
    pub y: f32,
    /// How far it moved since the last step, in pixels.
    pub dx: f32,
    pub dy: f32,
    /// It was just pressed.
    pub start: bool,
    /// It was let go.
    pub end: bool,
    /// Nobody drags: a screen reader sets the value. `x` and `y` are both how
    /// far that is from the smallest to the largest.
    pub set: bool,
}

/// What `@scroll`, `@resize` and `@visible` say. Each fills in its own part.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Notice {
    /// `@scroll`: how far it is scrolled, in pixels. `@wheel`: how far the
    /// wheel turned. `@pan` and `@swipe`: how far from where it began.
    pub x: f32,
    pub y: f32,
    /// And since it was last told.
    pub dx: f32,
    pub dy: f32,
    /// On the way to the end.
    pub down: bool,
    /// Where it was when it last turned round.
    pub turn: f32,
    /// How much of the content shows, and how far it can be scrolled.
    pub size: f32,
    pub max: f32,
    /// `@scroll`: how far the element is below the top of what shows, or
    /// right of its left edge.
    pub at: f32,
    /// `@resize`: the element's size.
    pub w: f32,
    pub h: f32,
    /// `@visible`: some of it can be seen. The runtime also has here whether
    /// the pointer is on it, for `@mouseenter` and `@mouseleave`, and whether
    /// it has the focus, for `@wheel`.
    pub visible: bool,
    /// `@pan`: the first and the last of it.
    pub start: bool,
    pub end: bool,
    /// `@pan` and `@swipe`: `left`, `right`, `up` or `down`.
    pub way: &'static str,
    /// `@timer`: the seconds since it began or last ran, and whether nothing
    /// should move.
    pub passed: f32,
    pub still: bool,
    /// `@timer`: nothing yet; the runtime asks how long to wait.
    pub asks: bool,
}

/// Which effects a window has now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effects {
    /// Waves from where a click landed.
    pub ripple: bool,
    /// Everything that moves or eases, ripples too.
    pub animation: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            ripple: true,
            animation: true,
        }
    }
}

/// What the generated `UiState` gives the runtime. You do not implement this
/// yourself: `ruvi-build` does, from the `.rui` file.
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
    /// Works out again what no change of the state tells: the theme changed.
    fn restyle(&mut self) {}
    /// What the window's `no-ripple` and `no-animation` leave.
    fn effects(&self) -> Effects {
        Effects::default()
    }
    /// Runs the `@click` action of the element with this id, if it has one.
    /// `id` is empty for a click on nothing in particular.
    fn action(&mut self, id: &str, item: Option<usize>) -> bool {
        let _ = (id, item);
        false
    }
    /// Runs the `@drag` handler of the element with this id. Returns true if
    /// it has one.
    fn drag(&mut self, id: &str, ev: Drag, item: Option<usize>) -> bool {
        let _ = (id, ev, item);
        false
    }
    /// Runs the `@keydown` handler `id` has for `key` (`left`, `ctrl.s`).
    /// Returns true if it has one.
    fn keydown(&mut self, id: &str, key: &str, item: Option<usize>) -> bool {
        let _ = (id, key, item);
        false
    }
    /// Runs the `@scroll`, `@resize`, `@wheel` or the like with this `id`.
    /// Returns true if it had a use for it.
    fn notice(&mut self, id: &str, ev: &Notice, item: Option<usize>) -> bool {
        let _ = (id, ev, item);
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
    /// Where the caret is in the window, for overlays placed at it. True if
    /// one has to move.
    fn set_caret(&mut self, at: [f32; 4]) -> bool {
        let _ = at;
        false
    }
    /// Gives the keyboard to the text box editing `path`.
    fn focus_on(&mut self, path: &str) {
        let _ = path;
    }
    /// Submits, validates or resets the form `id`.
    fn form(&mut self, id: &str, ask: crate::FormAsk) {
        let _ = (id, ask);
    }
    /// Which row an overlay in the rows of a list shows (`layer` is its
    /// `Meta::layers` index); none when it is closed.
    fn open_row(&self, _layer: usize) -> Option<usize> {
        None
    }
    /// For a tooltip in the rows of a list: the row that the pointer is over
    /// the host of. Returns whether that changes what it shows.
    fn set_open_row(&mut self, _layer: usize, _row: Option<usize>) -> bool {
        false
    }
    /// Runs the `@close` of overlay `layer` (`Meta::layers` index).
    fn close(&mut self, layer: usize) -> bool {
        let _ = layer;
        false
    }
    /// How many seconds overlay `layer` stays, 0 for ever, and a number that
    /// makes the time start again when it changes.
    fn timeout(&self, layer: usize) -> [f32; 2] {
        let _ = layer;
        [0.0; 2]
    }
    /// Whether a finger can move overlay `layer` out of the window, if it is
    /// `open`, or into it.
    fn slides(&self, layer: usize, open: bool) -> bool {
        let _ = (layer, open);
        false
    }
    /// Whether tooltip `layer` shows without the pointer.
    fn pinned(&self, layer: usize) -> bool {
        let _ = layer;
        false
    }
    /// Opens overlay `layer`.
    fn pull(&mut self, layer: usize) {
        let _ = layer;
    }
    /// Runs the `@open` or `@closed` of overlay `layer`, in this row of a list.
    fn turned(&mut self, layer: usize, open: bool, item: Option<usize>) {
        let _ = (layer, open, item);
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
    /// The `@change` that waits for the typing to stop (`debounce`): how many
    /// seconds, and whether there was an edit since this was last asked. With
    /// `now`, runs it.
    fn late(&mut self, now: bool) -> Option<(f32, bool)> {
        let _ = now;
        None
    }
    /// The first row a virtual list (`Meta::lists` index) shows.
    fn window(&self, list: usize) -> usize {
        let _ = list;
        0
    }
    /// How tall the rows of an uneven virtual list are.
    fn rows(&self, _list: usize) -> Option<&crate::Rows> {
        None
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
    /// How far left and up the anchor of overlay `layer` (`Meta::layers`
    /// index) is drawn from where it was laid out, for the next layout.
    fn set_scrolled(&mut self, layer: usize, by: [f32; 2]) {
        let _ = (layer, by);
    }
    /// Runs the stores' `on_background`: some [`crate::Background`] work is
    /// done.
    fn background(&mut self) {}
    /// Where every element was written. Debug builds only, like all `dev_*`.
    fn dev(&self) -> Option<&'static crate::dev::Info> {
        None
    }
    /// Every store and its fields.
    fn dev_save(&self) -> crate::dev::Value {
        crate::dev::Value::Null
    }
    /// Sets the fields that `from` has; the others stay.
    fn dev_load(&mut self, from: &crate::dev::Value) {
        let _ = from;
    }
    /// Calls `see(name, items, most shown, origin)` for each list.
    fn dev_lists(&self, see: &mut dyn FnMut(&'static str, usize, usize, usize)) {
        let _ = see;
    }
    /// What the `role` and `aria-*` of box `index` say.
    fn aria(&self, index: usize) -> Option<crate::Aria> {
        let _ = index;
        None
    }
    /// What `<img>` box `index` shows.
    fn image(&self, index: usize) -> Option<crate::ImageSrc<'_>> {
        let _ = index;
        None
    }
}

/// A page whose type isn't known: for a program with many of them, which would
/// otherwise have the whole engine in it once for each.
// A method that is missing here would do nothing for them.
#[deny(clippy::missing_trait_methods)]
impl<V: View + ?Sized> View for Box<V> {
    fn layout(
        &mut self,
        width: f32,
        height: f32,
        measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2],
    ) -> f32 {
        (**self).layout(width, height, measure)
    }
    fn boxes(&self) -> &[BoxInstance] {
        (**self).boxes()
    }
    fn texts(&self) -> &[TextLabel] {
        (**self).texts()
    }
    fn meta(&self) -> &'static Meta {
        (**self).meta()
    }
    fn dirty(&self) -> bool {
        (**self).dirty()
    }
    fn sync(&mut self) -> bool {
        (**self).sync()
    }
    fn restyle(&mut self) {
        (**self).restyle()
    }
    fn effects(&self) -> Effects {
        (**self).effects()
    }
    fn action(&mut self, id: &str, item: Option<usize>) -> bool {
        (**self).action(id, item)
    }
    fn drag(&mut self, id: &str, ev: Drag, item: Option<usize>) -> bool {
        (**self).drag(id, ev, item)
    }
    fn keydown(&mut self, id: &str, key: &str, item: Option<usize>) -> bool {
        (**self).keydown(id, key, item)
    }
    fn notice(&mut self, id: &str, ev: &Notice, item: Option<usize>) -> bool {
        (**self).notice(id, ev, item)
    }
    fn context(&mut self, id: &str, item: Option<usize>) -> bool {
        (**self).context(id, item)
    }
    fn set_pointer(&mut self, at: [f32; 2]) {
        (**self).set_pointer(at)
    }
    fn set_caret(&mut self, at: [f32; 4]) -> bool {
        (**self).set_caret(at)
    }
    fn focus_on(&mut self, path: &str) {
        (**self).focus_on(path)
    }
    fn form(&mut self, id: &str, ask: crate::FormAsk) {
        (**self).form(id, ask)
    }
    fn open_row(&self, layer: usize) -> Option<usize> {
        (**self).open_row(layer)
    }
    fn set_open_row(&mut self, layer: usize, row: Option<usize>) -> bool {
        (**self).set_open_row(layer, row)
    }
    fn close(&mut self, layer: usize) -> bool {
        (**self).close(layer)
    }
    fn timeout(&self, layer: usize) -> [f32; 2] {
        (**self).timeout(layer)
    }
    fn slides(&self, layer: usize, open: bool) -> bool {
        (**self).slides(layer, open)
    }
    fn pinned(&self, layer: usize) -> bool {
        (**self).pinned(layer)
    }
    fn pull(&mut self, layer: usize) {
        (**self).pull(layer)
    }
    fn turned(&mut self, layer: usize, open: bool, item: Option<usize>) {
        (**self).turned(layer, open, item)
    }
    fn off(&self) -> &[bool] {
        (**self).off()
    }
    fn key(&mut self, key: &crate::KeyPress) -> bool {
        (**self).key(key)
    }
    fn editing(&mut self) -> Option<crate::Editing<'_>> {
        (**self).editing()
    }
    fn edited(&mut self) {
        (**self).edited()
    }
    fn late(&mut self, now: bool) -> Option<(f32, bool)> {
        (**self).late(now)
    }
    fn window(&self, list: usize) -> usize {
        (**self).window(list)
    }
    fn rows(&self, list: usize) -> Option<&crate::Rows> {
        (**self).rows(list)
    }
    fn set_window(&mut self, list: usize, first: usize) -> bool {
        (**self).set_window(list, first)
    }
    fn extent(&self, area: usize) -> f32 {
        (**self).extent(area)
    }
    fn set_scrolled(&mut self, layer: usize, by: [f32; 2]) {
        (**self).set_scrolled(layer, by)
    }
    fn background(&mut self) {
        (**self).background()
    }
    fn dev(&self) -> Option<&'static crate::dev::Info> {
        (**self).dev()
    }
    fn dev_save(&self) -> crate::dev::Value {
        (**self).dev_save()
    }
    fn dev_load(&mut self, from: &crate::dev::Value) {
        (**self).dev_load(from)
    }
    fn dev_lists(&self, see: &mut dyn FnMut(&'static str, usize, usize, usize)) {
        (**self).dev_lists(see)
    }
    fn aria(&self, index: usize) -> Option<crate::Aria> {
        (**self).aria(index)
    }
    fn image(&self, index: usize) -> Option<crate::ImageSrc<'_>> {
        (**self).image(index)
    }
}
