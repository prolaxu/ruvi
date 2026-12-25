//! Everything between input and drawing, without a window: what the pointer
//! hits, focus and keys, scrolling, text editing, layout and animation.
//!
//! `app/window.rs` feeds it the window's input and draws the [`Frame`]s it
//! makes. [`crate::testing::Screen`] drives the same engine in tests, so what
//! a test clicks is what a user clicks. What it needs from outside comes in
//! through two small traits, [`Fonts`] and [`Clipboard`], and as arguments
//! (the time, the window's size).
//!
//! - `access`: what a screen reader is told, and what it can do
//! - `audit`: finds problems in what is shown, for tests and the dev tools
//! - `hit`: what is at a point
//! - `inspect`: which element is where, for the dev tools
//! - `pointer`: hover, presses, dragging and the wheel
//! - `keyboard`: focus and keys
//! - `regions`: what scrolls and clips which boxes
//! - `roving`: arrow keys in a tab list, radio group or toolbar
//! - `scrolling`: `<scroll>` areas and virtual lists
//! - `sound`: what has to hold after any input, for the stress test
//! - `text`: text fields, the caret and the clipboard
//! - `motion`: transitions, hover and press states, ripples
//! - `effects`: opacity, animations and timeouts
//! - `scroll`: one scrolling thing: the page or an area

use crate::clock::Instant;
use crate::render::Frame;
use crate::{Control, Event, Meta, TextLabel, View};
use motion::Motion;
use scroll::Scroll;
use winit::keyboard::ModifiersState;

mod access;
mod audit;
mod effects;
mod hit;
mod inspect;
mod keyboard;
mod motion;
mod pointer;
mod regions;
mod roving;
mod scroll;
mod scrolling;
mod sound;
mod text;
mod touch;
mod undo;

pub(crate) use touch::{Phase, LONG_PRESS};

/// Measures text: the renderer with the real fonts, tests with an estimate.
pub(crate) trait Fonts {
    /// The size of `text` at `size` and `weight`, wrapped at `wrap` (0: one line).
    fn measure(&mut self, text: &str, size: f32, weight: u16, wrap: f32) -> [f32; 2];
    /// Where each character of a label is, for the caret.
    fn geometry(&mut self, label: &TextLabel) -> crate::edit::Geometry;
}

/// Copy and paste.
pub(crate) trait Clipboard {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, text: String);
}

/// Where the pointer is when it isn't over the window: also not on what
/// sticks out of it.
const NOWHERE: (f32, f32) = (-1.0e9, -1.0e9);

/// What is under the cursor: a box `id`, and its list item if it is in a `<list>` row.
type Target = Option<(&'static str, Option<usize>)>;

/// A running UI. Input methods return the [`Event`] the app should get, if
/// any; pass it to [`Engine::deliver`].
pub(crate) struct Engine<V> {
    pub view: V,
    /// What to draw, made by [`Engine::frame`].
    pub frame: Frame,
    /// Something changed: draw a new frame.
    pub redraw: bool,
    /// The pointer is over something clickable (show a hand).
    pub pointer: bool,
    pub modifiers: ModifiersState,
    /// Window size in logical pixels.
    size: (f32, f32),
    /// The window size changed since the last layout: relayout and skip transitions.
    resized: bool,
    /// Lay out again: a menu or tooltip may need another place.
    replace: bool,
    motion: Motion,
    /// The page's scrolling.
    scroll: Scroll,
    /// Each `<scroll>` area's own scrolling.
    areas: Vec<Scroll>,
    /// What scrolls and clips which boxes.
    regions: Vec<regions::Region>,
    cursor: (f32, f32),
    hover: Target,
    press_target: Target,
    pressing: bool,
    /// The pointer left the window with the button down.
    outside: bool,
    /// The interactive box being dragged (`@drag`), while the button is down.
    dragging: Option<usize>,
    /// Where the pointer was at the last step of the drag.
    drag_from: (f32, f32),
    /// The finger on the screen, if there is one.
    finger: Option<touch::Finger>,
    /// Selecting text with the mouse in the focused text box.
    selecting: bool,
    /// When and where the last press was, for double-clicks.
    last_press: Option<(Instant, (f32, f32))>,
    /// How far the focused one-line text is scrolled left, and its label.
    hscroll: (Option<usize>, f32),
    /// Which tooltips the pointer is over, as a hash.
    tips: u64,
    /// Content moved: check again what is under the cursor.
    hover_dirty: bool,
    /// Seconds of animation so far, starting over now and then.
    clock: f64,
    /// When each overlay with a `timeout` opened.
    opened: Vec<Option<Instant>>,
    /// When the text whose `@change` waits was last edited.
    edited: Option<Instant>,
    /// The open dialogs and menus, and what had the focus before each.
    modals: Vec<(usize, Option<usize>)>,
    /// Letters typed to find an item of the open menu, and since when they
    /// wait for the next one.
    sought: (String, Option<Instant>),
    /// What the dev tools show over the UI.
    dev: inspect::Dev,
    /// What `ruvi::reveal` asked for, until the next layout.
    reveal_next: Option<crate::asks::Reveal>,
    /// What the text box that has the keyboard had before.
    undo: undo::Undo,
    /// The caret moved: scroll it into view.
    follow: bool,
    /// Text an input method is composing: shown at the caret, not yet typed.
    preedit: String,
}

impl<V: View> Engine<V> {
    /// `reduced`: no animations.
    pub fn new(view: V, size: (f32, f32), reduced: bool) -> Self {
        Self {
            motion: Motion::new(view.meta(), reduced),
            scroll: Scroll::new(reduced),
            areas: view
                .meta()
                .scrolls
                .iter()
                .map(|_| Scroll::new(reduced))
                .collect(),
            regions: regions::Region::all(view.meta()),
            opened: vec![None; view.meta().layers.len()],
            edited: None,
            view,
            frame: Frame::default(),
            redraw: true,
            pointer: false,
            modifiers: ModifiersState::empty(),
            size,
            resized: true,
            replace: false,
            cursor: NOWHERE,
            hover: None,
            press_target: None,
            pressing: false,
            outside: false,
            dragging: None,
            drag_from: (0.0, 0.0),
            finger: None,
            selecting: false,
            last_press: None,
            hscroll: (None, 0.0),
            tips: 0,
            hover_dirty: false,
            clock: 0.0,
            modals: Vec::new(),
            sought: Default::default(),
            dev: inspect::Dev::default(),
            reveal_next: None,
            undo: undo::Undo::default(),
            follow: false,
            preedit: String::new(),
        }
    }

    pub fn meta(&self) -> &'static Meta {
        self.view.meta()
    }

    /// The window's new size in logical pixels.
    pub fn resize(&mut self, width: f32, height: f32) {
        // An on-screen keyboard came up: not over what is typed in.
        self.follow |= height < self.size.1 && self.view.editing().is_some();
        self.size = (width, height);
        self.resized = true;
        self.redraw = true;
    }

    /// Runs what an event does: the `@click` action first, then the app's
    /// `handler`, then brings the UI up to date with the state.
    pub fn deliver(
        &mut self,
        event: Event<'_>,
        handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
    ) -> Control {
        let mut control = Control::default();
        if let Event::Click { target, item, .. } = event {
            self.view.action(target.unwrap_or(""), item);
        }
        handler(&mut self.view, event, &mut control);
        self.sync();
        control
    }

    /// Background work has something: the stores take it.
    pub fn background(&mut self) {
        self.view.background();
        self.sync();
    }

    /// The window's size in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// Brings the UI up to date with the state.
    pub fn sync(&mut self) {
        if let Some((path, all)) = crate::asks::take_focus() {
            self.view.focus_on(&path);
            if let Some(e) = self.view.editing().filter(|_| all) {
                (e.sel.anchor, e.sel.caret) = (0, e.text.chars().count());
            }
            (self.redraw, self.follow) = (true, true);
        }
        if let Some(ask) = crate::asks::take_reveal() {
            self.reveal_next = Some(ask);
            self.redraw = true;
        }
        // A change of colors only is drawn without laying out again.
        self.redraw |= self.view.sync();
        self.redraw |= self.view.dirty();
        // A text box that is disabled while typed in stops taking keys.
        if self.view.off().contains(&true) {
            let field = self.typing_in().map(|k| &self.view.meta().interactive[k]);
            if field.is_some_and(|it| self.is_off(it.index)) {
                self.view.action("", None);
                self.redraw |= self.view.sync();
            }
        }
    }

    /// Runs the generated layout if the size or the state changed.
    pub fn layout(&mut self, fonts: &mut dyn Fonts) {
        let mut snap = self.resized;
        if !self.resized && !self.replace && !self.view.dirty() {
            if !self.update_windows() {
                return;
            }
            snap = true;
        }
        self.resized = false;
        self.replace = false;
        self.place(fonts, snap);
        // Rows came into view that the window does not cover yet. Uneven ones
        // can turn out shorter than expected, which brings more into view.
        for _ in 0..4 {
            if !self.update_windows() {
                break;
            }
            self.place(fonts, true);
        }
    }

    fn place(&mut self, fonts: &mut dyn Fonts, snap: bool) {
        let (w, h) = self.size;
        self.set_scrolled();
        let seen = self.first_seen();
        let content_h = self.view.layout(w, h, &mut |text, size, weight, wrap| {
            fonts.measure(text, size, weight, wrap)
        });
        self.scroll.set_extent(h, content_h);
        self.motion.retarget(self.view.boxes(), snap);
        self.set_area_extents();
        self.keep_seen(seen);
        self.track_modals();
        // Something else may be under a still pointer now.
        self.hover_dirty = true;
    }

    /// Lays out if needed, moves animations on by `dt` seconds and fills
    /// [`Engine::frame`]. Returns true while anything is still moving.
    pub fn frame(&mut self, dt: f32, fonts: &mut dyn Fonts) -> bool {
        self.redraw = false;
        self.layout(fonts);
        self.reveal_asked();
        self.leave_hidden();
        let (mut moving, caret_moved) = self.fill_frame(dt, fonts);
        if caret_moved {
            // What is placed at the caret goes there in this same frame.
            self.place(fonts, true);
            moving |= self.fill_frame(0.0, fonts).0;
        }
        moving
    }

    /// True while something moves, and true if what is at the caret has to.
    fn fill_frame(&mut self, dt: f32, fonts: &mut dyn Fonts) -> (bool, bool) {
        self.layout(fonts);
        let meta = self.view.meta();
        self.motion.allow(self.view.effects());
        let reduced = self.motion.reduced();
        let mut moving = self.motion.step(dt, self.view.boxes(), meta);
        for s in std::iter::once(&mut self.scroll).chain(&mut self.areas) {
            s.reduced = reduced;
            moving |= s.step(dt);
            // Content moved under a still cursor.
            self.hover_dirty |= s.offset != std::mem::replace(&mut s.drawn, s.offset);
        }
        self.motion.compose(
            self.view.texts(),
            meta,
            &mut self.frame.boxes,
            &mut self.frame.texts,
        );
        self.frame.extras.clear();
        self.hide_tooltips();
        self.scroll.apply(
            self.size.0,
            &mut self.frame.boxes,
            &mut self.frame.texts,
            meta.layers,
        );
        self.apply_regions();
        moving |= self.apply_effects(dt);
        self.motion
            .decorate(meta, &self.frame.boxes, &mut self.frame.extras);
        self.frame.extras.sort_by_key(|e| e.after);
        let caret_moved = self.place_caret(fonts);
        self.draw_outlines();
        self.redraw |= moving;
        (moving, caret_moved)
    }

    /// A text box that is no longer shown, like one in a dialog that closed,
    /// gives up the keyboard.
    fn leave_hidden(&mut self) {
        let field = self.typing_in().map(|k| &self.view.meta().interactive[k]);
        let rect = field.and_then(|it| self.view.boxes().get(it.index));
        if rect.is_some_and(|b| b.rect[2] <= 0.0) {
            self.view.action("", None);
            self.sync();
        }
    }

    /// The text box that has the keyboard, by its place in
    /// `Meta::interactive`. `None` too for a row of a virtual list that has
    /// scrolled away.
    pub(super) fn typing_in(&mut self) -> Option<usize> {
        let (id, item) = self.view.editing().map(|e| (e.id, e.item))?;
        let mut all = self.view.meta().interactive.iter();
        all.position(|it| {
            it.edit && it.id == Some(id) && (item.is_none() || self.item_of(it.index) == item)
        })
    }

    /// The `<img>` boxes on screen: calls `show(box, source, fit)` for each.
    /// A path is only read once its box first comes into view.
    pub fn images(&self, mut show: impl FnMut(usize, crate::ImageSrc<'_>, u8)) {
        let meta = self.view.meta();
        for im in meta.images {
            for i in meta.copies(im.index, im.list) {
                let Some(b) = self.frame.boxes.get(i) else {
                    continue;
                };
                let [_, y, w, h] = b.rect;
                if w <= 0.0 || h <= 0.0 || y > self.size.1 || y + h < 0.0 {
                    continue;
                }
                if let Some(src) = self.view.image(i) {
                    show(i, src, im.fit);
                }
            }
        }
    }

    /// The sources of the `<img preload>`, whether they show or not.
    pub fn preloads(&self, mut load: impl FnMut(crate::ImageSrc<'_>)) {
        let meta = self.view.meta();
        for im in meta.images.iter().filter(|im| im.preload) {
            for i in meta.copies(im.index, im.list) {
                if let Some(src) = self.view.image(i) {
                    load(src);
                }
            }
        }
    }

    /// Scrolls the page (or, if it doesn't scroll, the biggest area) to `page` and every `<scroll>` area to `areas`, at once.
    pub fn jump_to(&mut self, page: Option<f32>, areas: Option<f32>) {
        if let Some(y) = areas {
            for a in &mut self.areas {
                a.jump_to(y);
                a.scroll_to(y); // shows the scrollbar
            }
        }
        if let (Some(y), Some(s)) = (page, self.scroll_for_keys()) {
            s.jump_to(y);
        }
        self.replace = true;
    }

    /// Puts the pointer at a point without telling the app.
    pub fn set_cursor(&mut self, at: (f32, f32)) {
        self.cursor = at;
    }
}
