//! Testing a UI without a window, like Vue Test Utils' `mount`: find what is
//! shown by its text, click it, type into it, and check the state and the
//! screen afterwards.
//!
//! ```ignore
//! #[test]
//! fn counts() {
//!     let mut screen = rui::testing::Screen::new(ui::UiState::new());
//!     screen.click("Add");
//!     assert_eq!(screen.ui().counter.count, 1);
//!     assert!(screen.shows("Count: 1"));
//! }
//! ```
//!
//! A [`Screen`] runs the same code as a real window (hit testing, focus,
//! overlays, scrolling, text editing); only drawing and fonts are missing.
//! Text is measured roughly (half its size per character), so test what is
//! shown and what happens, not exact pixel positions.

use crate::edit::{Geometry, Line};
use crate::engine::{Clipboard, Engine, Fonts};
use crate::{App, Event, Key, ModifiersState, NamedKey, TextLabel, View};
use std::time::Instant;

/// A UI in a pretend window, with the [`App`] that handles its events, if it
/// has one.
pub struct Screen<V: View, A: App<V> = ()> {
    engine: Engine<V>,
    app: A,
    clipboard: Copied,
    exited: bool,
    /// The pretend clock, moved by [`Screen::wait`].
    now: Instant,
}

impl<V: View> Screen<V> {
    /// Shows `view` in a 1000 x 800 window.
    pub fn new(view: V) -> Self {
        Self::with_size(view, 1000.0, 800.0)
    }

    /// Shows `view` in a `width` x `height` window (`md:` styles apply from 768 wide).
    pub fn with_size(view: V, width: f32, height: f32) -> Self {
        Self::start(view, (), width, height)
    }
}

impl<V: View, A: App<V>> Screen<V, A> {
    /// Shows `view` in a 1000 x 800 window with `app` handling its events,
    /// as [`crate::launch`] would.
    pub fn with_app(view: V, app: A) -> Self {
        Self::start(view, app, 1000.0, 800.0)
    }

    fn start(view: V, app: A, width: f32, height: f32) -> Self {
        let mut s = Self {
            engine: Engine::new(view, (width, height), true),
            app,
            clipboard: Copied::default(),
            exited: false,
            now: Instant::now(),
        };
        s.deliver(Some(Event::Start));
        s
    }

    /// The state, to check it: `screen.ui().todos.items.len()`.
    pub fn ui(&self) -> &V {
        &self.engine.view
    }

    /// The state, to change it as app code would. Call [`Screen::update`]
    /// afterwards to show the change.
    pub fn ui_mut(&mut self) -> &mut V {
        &mut self.engine.view
    }

    /// The app given to [`Screen::with_app`].
    pub fn app(&self) -> &A {
        &self.app
    }

    /// Whether the app closed itself with [`crate::Control::exit`].
    pub fn exited(&self) -> bool {
        self.exited
    }

    /// Shows changes made through [`Screen::ui_mut`].
    pub fn update(&mut self) {
        self.engine.sync();
        // Each frame may need another: scrolling brings new rows into view.
        for _ in 0..10 {
            if !self.engine.frame(0.5, &mut Estimate) {
                break;
            }
        }
        // What was open for its whole timeout closes.
        let before = self.engine.redraw;
        self.engine.timers(self.now);
        if self.engine.redraw && !before {
            self.engine.frame(0.5, &mut Estimate);
        }
    }

    /// Writes what is on screen to a PNG file, to look at while debugging a
    /// test: `s.screenshot(&ui::WINDOW, "menu.png")`. It is drawn with the
    /// real fonts, on the GPU but without a window. An `Err` if there is no
    /// GPU, even a software one.
    pub fn screenshot(
        &mut self,
        window: &crate::WindowConfig,
        path: impl AsRef<std::path::Path>,
    ) -> Result<(), crate::Error> {
        let (w, h) = self.engine.size();
        let mut r = crate::render::Renderer::offscreen((w, h), 1.0)?;
        // Laid out again with real text sizes, and then back.
        self.engine.resize(w, h);
        let done = crate::app::shoot(&mut r, window, &mut self.engine, path.as_ref());
        self.engine.resize(w, h);
        self.update();
        done
    }

    /// Resizes the window, as dragging its edge would.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.engine.resize(width, height);
        self.deliver(Some(Event::Resize { width, height }));
    }

    /// The timer set with [`crate::Control::every`] fires.
    pub fn tick(&mut self) {
        self.deliver(Some(Event::Tick));
    }

    /// Every text on the page, top to bottom (icons are the glyphs of their
    /// names), including what the user would have to scroll to.
    pub fn texts(&self) -> Vec<&str> {
        let all = self.engine.view.texts();
        self.shown(None).iter().map(|&i| &*all[i].text).collect()
    }

    /// Whether `text` is shown, as a whole label.
    pub fn shows(&self, text: &str) -> bool {
        self.count(text) > 0
    }

    /// How many labels show `text`.
    pub fn count(&self, text: &str) -> usize {
        self.shown(Some(text)).len()
    }

    /// Clicks the label showing `text` (the first, top to bottom), scrolling
    /// to it if needed. What is there gets the click, as with a real mouse:
    /// under an open dialog, that is the dialog's backdrop.
    ///
    /// Panics, listing what is shown, if no label shows `text`.
    pub fn click(&mut self, text: &str) {
        self.click_nth(text, 0);
    }

    /// Clicks the `n`th label (from 0, top to bottom) showing `text`: for
    /// list rows that show the same text.
    pub fn click_nth(&mut self, text: &str, n: usize) {
        let (x, y) = self.scroll_to(text, n);
        self.click_at(x, y);
    }

    /// Clicks at a point of the window.
    pub fn click_at(&mut self, x: f32, y: f32) {
        self.point_at(x, y);
        self.press_button();
        self.release_button();
    }

    /// Moves the pointer onto the label showing `text`, for hover styles and
    /// tooltips.
    pub fn hover(&mut self, text: &str) {
        let (x, y) = self.scroll_to(text, 0);
        self.point_at(x, y);
    }

    /// Clicks the first label that shows `text` with the right button.
    pub fn right_click(&mut self, text: &str) {
        let (x, y) = self.scroll_to(text, 0);
        self.point_at(x, y);
        self.engine.context_pressed();
        self.deliver(None);
    }

    /// Lets `seconds` go by: an `<overlay timeout>` closes when its are over.
    pub fn wait(&mut self, seconds: f32) {
        self.now += std::time::Duration::from_secs_f32(seconds);
        self.update();
    }

    /// What an input method does while composing: `text` at the caret, not
    /// part of the value until [`Screen::ime_commit`].
    pub fn ime_preedit(&mut self, text: &str) {
        self.engine.ime_preedit(text);
        self.update();
    }

    /// An input method finished `text`.
    pub fn ime_commit(&mut self, text: &str) {
        self.engine.ime_commit(text);
        self.update();
    }

    /// Moves the pointer to a point of the window.
    pub fn point_at(&mut self, x: f32, y: f32) {
        let event = self.engine.pointer_moved((x, y), &mut Estimate);
        self.deliver(event);
    }

    /// Turns the wheel where the pointer is by `dy` pixels (down when
    /// positive).
    pub fn wheel(&mut self, dy: f32) {
        self.engine.wheel(dy);
        self.deliver(None);
    }

    /// Types `text` with the keyboard, a character at a time.
    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            let s = c.to_string();
            let key = match c {
                ' ' => Key::Named(NamedKey::Space),
                _ => Key::Character(s.as_str().into()),
            };
            self.key(&key, Some(&s), ModifiersState::empty());
        }
    }

    /// Presses a named key (Tab, Enter, Backspace, Escape, arrows ...).
    /// Returns true if the UI used it, false if it went to the app.
    pub fn press(&mut self, key: NamedKey) -> bool {
        self.press_with(ModifiersState::empty(), Key::Named(key))
    }

    /// Presses a key with modifiers held:
    /// `press_with(ModifiersState::CONTROL, Key::Character("c".into()))`.
    pub fn press_with(&mut self, modifiers: ModifiersState, key: Key) -> bool {
        let text = match &key {
            Key::Named(NamedKey::Enter) => Some("\r"),
            Key::Named(NamedKey::Space) => Some(" "),
            Key::Character(c) if modifiers.is_empty() => Some(c.as_str()),
            _ => None,
        }
        .map(str::to_string);
        self.key(&key, text.as_deref(), modifiers)
    }

    /// What was last copied or cut in the UI.
    pub fn clipboard(&self) -> Option<&str> {
        self.clipboard.0.as_deref()
    }

    /// Where the first label showing `text` is in the window now: as drawn,
    /// after scrolling. Nothing is scrolled into view first.
    pub fn place_of(&self, text: &str) -> Option<crate::Rect> {
        let i = *self.shown(Some(text)).first()?;
        let t = &self.engine.frame.texts[i];
        let [w, h] = Estimate.measure(&t.text, t.size, t.weight, t.wrap);
        Some(crate::Rect::new(t.x, t.y, w, h))
    }

    /// The boxes as drawn in the window: after scrolling, with what cuts
    /// each one off in `clip`. The indexes are those of `ui().boxes()`.
    pub fn drawn(&self) -> &[crate::BoxInstance] {
        &self.engine.frame.boxes
    }

    /// Drags the slider (any `@drag` element) labeled `text` to `x`, 0 to 1
    /// across it: the one under the label, or else the nearest one below it.
    pub fn drag(&mut self, text: &str, x: f32) {
        self.drag_from(text, x, x);
    }

    /// Like [`Screen::drag`], pressing at `from` and moving to `to`.
    pub fn drag_from(&mut self, text: &str, from: f32, to: f32) {
        let (px, py) = self.scroll_to(text, 0);
        let meta = self.engine.meta();
        let boxes = &self.engine.frame.boxes;
        let drags = meta.interactive.iter().filter(|it| it.drag);
        let index = drags
            .filter_map(|it| {
                let b = boxes[it.index].bounds();
                let across = b.x <= px && px < b.x + b.w;
                (across && b.y + b.h > py).then_some((it.index, (b.y - py).max(0.0)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index);
        let Some(index) = index else {
            panic!("no @drag element under or below {text:?}");
        };
        let rect = self.engine.view.boxes()[index].rect;
        self.engine.reveal_box(index, rect);
        self.update();
        let b = self.engine.frame.boxes[index].bounds();
        let y = b.y + b.h / 2.0;
        self.point_at(b.x + b.w * from.clamp(0.001, 0.999), y);
        self.press_button();
        self.point_at(b.x + b.w * to, y);
        self.release_button();
    }

    /// Presses at one point of the window, moves to another and lets go.
    pub fn drag_at(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.point_at(from.0, from.1);
        self.press_button();
        self.point_at(to.0, to.1);
        self.release_button();
    }

    fn press_button(&mut self) {
        self.engine.pointer_pressed(Instant::now(), &mut Estimate);
        self.deliver(None);
    }

    fn release_button(&mut self) {
        let event = self.engine.pointer_released();
        self.deliver(event);
    }

    fn key(&mut self, key: &Key, text: Option<&str>, modifiers: ModifiersState) -> bool {
        self.engine.modifiers = modifiers;
        let event = self
            .engine
            .key(key, text, &mut Estimate, &mut self.clipboard);
        let used = !matches!(event, Some(Event::Key { .. }));
        self.deliver(event);
        used
    }

    /// Runs what `event` does, then shows the result.
    fn deliver(&mut self, event: Option<Event<'_>>) {
        if let Some(event) = event {
            let app = &mut self.app;
            let control = self.engine.deliver(event, &mut |ui, event, ctl| {
                crate::app::handle(app, ui, event, ctl)
            });
            self.exited |= control.exit;
        }
        self.update();
        // What moved may now be under a still pointer.
        if let Some(event) = self.engine.hover_after_frame() {
            self.deliver(Some(event));
        }
    }

    /// The labels shown (with `text`, those that show it), top to bottom: not
    /// parked off screen (hidden by `v-if`, or an unused list row), cut off by
    /// their box, or in a tooltip that is not open.
    fn shown(&self, text: Option<&str>) -> Vec<usize> {
        let all = self.engine.view.texts();
        let mut shown: Vec<usize> = (0..all.len())
            .filter(|&i| text.map_or(true, |t| all[i].text == t))
            .filter(|&i| visible(&all[i]) && self.engine.text_open(i))
            .collect();
        shown.sort_by(|&a, &b| {
            let (a, b) = (&all[a], &all[b]);
            a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x))
        });
        shown
    }

    /// Scrolls the `n`th label showing `text` into view and returns a point
    /// on it, in the window.
    fn scroll_to(&mut self, text: &str, n: usize) -> (f32, f32) {
        let Some(&i) = self.shown(Some(text)).get(n) else {
            let which = if n > 0 { format!(" {n}th") } else { "".into() };
            panic!("no{which} label shows {text:?}; shown: {:?}", self.texts());
        };
        let t = &self.engine.view.texts()[i];
        let (x, y) = (t.x, t.y);
        self.engine.reveal_text(i);
        self.update();
        // A virtual list may show the row with another label now.
        let texts = self.engine.view.texts();
        let distance = |i: usize| (texts[i].x - x).abs() + (texts[i].y - y).abs();
        let i = self
            .shown(Some(text))
            .into_iter()
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .unwrap_or(i);
        let t = &self.engine.frame.texts[i];
        (t.x + t.size * 0.25, t.y + t.size * 0.5)
    }
}

/// Not parked off screen, and inside its clip rectangle.
fn visible(t: &TextLabel) -> bool {
    t.y > -1.0e6
        && !t.text.is_empty()
        && t.clip
            .map_or(true, |c| c.contains(t.x + 0.5, t.y + t.size * 0.5))
}

/// Fonts for tests: every character is half as wide as the text is high.
pub(crate) struct Estimate;

impl Fonts for Estimate {
    fn measure(&mut self, text: &str, size: f32, _: u16, wrap: f32) -> [f32; 2] {
        let lines = lines(text, size, wrap);
        let width = lines.iter().map(|l| l.xs[l.end - l.start]);
        [width.fold(0.0, f32::max), size * 1.3 * lines.len() as f32]
    }

    fn geometry(&mut self, t: &TextLabel) -> Geometry {
        Geometry {
            lines: lines(&t.text, t.size, t.wrap),
        }
    }
}

/// Breaks at `\n`, and after as many characters as fit in `wrap`.
fn lines(text: &str, size: f32, wrap: f32) -> Vec<Line> {
    let (w, h) = (size * 0.5, size * 1.3);
    let fit = match wrap > 0.0 {
        true => ((wrap / w + 0.01) as usize).max(1),
        false => usize::MAX,
    };
    let mut out: Vec<Line> = Vec::new();
    let mut push = |start: usize, end: usize| {
        out.push(Line {
            top: out.len() as f32 * h,
            height: h,
            start,
            end,
            xs: (0..=end - start).map(|i| i as f32 * w).collect(),
        });
    };
    let mut start = 0;
    let mut end = 0;
    for c in text.chars() {
        if c == '\n' {
            push(start, end);
            start = end + 1;
        } else if end - start == fit {
            push(start, end);
            start = end;
        }
        end += 1;
    }
    push(start, end);
    out
}

/// A clipboard of its own, so tests don't touch the desktop's.
#[derive(Default)]
pub(crate) struct Copied(Option<String>);

impl Clipboard for Copied {
    fn get(&mut self) -> Option<String> {
        self.0.clone()
    }

    fn set(&mut self, text: String) {
        self.0 = Some(text);
    }
}
