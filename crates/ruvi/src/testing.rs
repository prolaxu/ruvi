//! Testing a UI without a window, like Vue Test Utils' `mount`: find what is
//! shown by its text, click it, type into it, and check the state and the
//! screen afterwards.
//!
//! ```ignore
//! #[test]
//! fn counts() {
//!     let mut screen = ruvi::testing::Screen::new(ui::UiState::new());
//!     screen.click("Add");
//!     assert_eq!(screen.ui().counter.count, 1);
//!     assert!(screen.shows("Count: 1"));
//! }
//! ```
//!
//! [`Screen::check`] looks for mistakes by itself: text that is cut off or
//! can't be read, controls over each other or out of reach, missing rows.
//! [`Screen::monkey`] uses the UI at random, looking for a crash.
//!
//! A [`Screen`] runs the same code as a real window (hit testing, focus,
//! overlays, scrolling, text editing); only drawing and fonts are missing.
//! Text is measured roughly (half its size per character), so test what is
//! shown and what happens, not exact pixel positions.

use crate::asks::{NewWindow, Opened};
use crate::background::Bell;
use crate::clock::Instant;
pub use crate::controls::WindowState;
use crate::dev::{Issue, Level};
use crate::edit::{Geometry, Line};
use crate::engine::{Clipboard, Engine, Fonts, Phase, LONG_PRESS};
use crate::{App, Event, Key, ModifiersState, NamedKey, TextLabel, View};
use std::time::Duration;

mod stress;

/// A UI in a pretend window, with the [`App`] that handles its events, if it
/// has one.
pub struct Screen<V: View, A: App<V> = ()> {
    engine: Engine<V>,
    app: A,
    clipboard: Copied,
    exited: bool,
    /// What [`crate::open_window`] opened from here, and what whoever opened
    /// this one holds.
    opened: Vec<NewWindow>,
    handle: Opened,
    /// The pretend clock, moved by [`Screen::wait`].
    now: Instant,
    /// What this test sets the theme to is over with it.
    _theme: crate::theme::Undo,
}

impl<V: View> Screen<V> {
    /// Shows `view` in a 1000 x 800 window.
    pub fn new(view: V) -> Self {
        Self::with_size(view, 1000.0, 800.0)
    }

    /// Shows `view` in a `width` x `height` window (`md:` styles apply from 768 wide).
    pub fn with_size(view: V, width: f32, height: f32) -> Self {
        Self::start(view, (), width, height, Opened::default())
    }
}

impl<V: View, A: App<V>> Screen<V, A> {
    /// Shows `view` in a 1000 x 800 window with `app` handling its events,
    /// as [`crate::launch`] would.
    pub fn with_app(view: V, app: A) -> Self {
        Self::start(view, app, 1000.0, 800.0, Opened::default())
    }

    fn start(view: V, app: A, width: f32, height: f32, handle: Opened) -> Self {
        crate::files::pretend(None);
        let now = Instant::now();
        crate::clock::pretend(now);
        crate::controls::pretend(Default::default());
        let mut s = Self {
            engine: Engine::new(view, (width, height), true),
            app,
            clipboard: Copied::default(),
            exited: false,
            opened: Vec::new(),
            handle,
            now,
            _theme: crate::theme::Undo,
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

    /// The first window that [`crate::open_window`] opened from here and that
    /// this wasn't asked for yet, with the UI and the app it was given:
    /// `s.opened::<settings::UiState, ()>()`. `None` if there is none, or it
    /// has another UI.
    pub fn opened<W, B>(&mut self) -> Option<Screen<W, B>>
    where
        W: View + 'static,
        B: App<W> + 'static,
    {
        let at = self.opened.iter().position(|n| n.ui.is::<(W, B)>())?;
        let new = self.opened.remove(at);
        let (view, app) = *new.ui.downcast::<(W, B)>().ok()?;
        let (w, h) = (new.config.width as f32, new.config.height as f32);
        Some(Screen::start(view, app, w, h, new.handle))
    }

    /// Whether the window closed: by [`Screen::close`], or by the app itself
    /// with [`crate::close`] or [`crate::exit`].
    pub fn exited(&self) -> bool {
        self.exited
    }

    /// The first link that [`crate::open_url`] or an `href` opened and that this
    /// wasn't asked for yet. In a test no browser opens.
    pub fn opened_url(&mut self) -> Option<String> {
        crate::links::opened()
    }

    /// What [`crate::fullscreen`], [`crate::minimize`] and the like made of the
    /// window. A test has none.
    pub fn window(&self) -> WindowState {
        crate::controls::pretended()
    }

    /// Shows changes made through [`Screen::ui_mut`].
    pub fn update(&mut self) {
        self.engine.sync();
        let asked = crate::controls::take();
        if asked.moved {
            self.engine.let_go();
        }
        if asked.close {
            return self.close();
        }
        if let Some(text) = crate::asks::take_copy() {
            self.clipboard.set(text);
        }
        let closed = [
            crate::asks::take_exit(),
            crate::asks::take_close(),
            self.handle.closing(),
        ];
        self.exited |= closed.contains(&true);
        if self.exited {
            self.handle.gone();
        }
        self.opened.extend(crate::asks::take_windows());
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

    /// What a screen reader is told is on screen, a line each, as deep as it
    /// is nested: `button "Save"`, `checkbox "Sync", checked`,
    /// `text "Hello"`.
    ///
    /// ```ignore
    /// assert!(screen.read_out().contains("switch \"Dark mode\", checked"));
    /// ```
    pub fn read_out(&mut self) -> String {
        let tree = self.engine.access_tree("", 1.0, &mut Estimate);
        read(&tree)
    }

    /// Presses the control named `name` in [`Screen::read_out`], as a screen
    /// reader does: without the pointer.
    ///
    /// Panics, printing what there is, if nothing with that name takes it.
    pub fn reader_press(&mut self, name: &str) {
        self.reader_asks(name, accesskit::Action::Click, None);
    }

    /// Sets the text field or slider named `name` to `value`, as a screen
    /// reader or voice control does.
    pub fn reader_set(&mut self, name: &str, value: &str) {
        let data = match value.parse() {
            Ok(n) if self.reader_node(name).2 => accesskit::ActionData::NumericValue(n),
            _ => accesskit::ActionData::Value(value.into()),
        };
        self.reader_asks(name, accesskit::Action::SetValue, Some(data));
    }

    /// Moves the slider named `name` a step up or down.
    pub fn reader_step(&mut self, name: &str, up: bool) {
        let action = match up {
            true => accesskit::Action::Increment,
            false => accesskit::Action::Decrement,
        };
        self.reader_asks(name, action, None);
    }

    /// The control named `name`: its node, what it can do, and whether its
    /// value is a number.
    fn reader_node(&mut self, name: &str) -> (accesskit::NodeId, Vec<accesskit::Action>, bool) {
        let tree = self.engine.access_tree("", 1.0, &mut Estimate);
        const ALL: [accesskit::Action; 4] = [
            accesskit::Action::Click,
            accesskit::Action::SetValue,
            accesskit::Action::Increment,
            accesskit::Action::Decrement,
        ];
        for (id, n) in &tree.nodes {
            let can: Vec<_> = ALL.into_iter().filter(|a| n.supports_action(*a)).collect();
            if n.label() == Some(name) && !can.is_empty() {
                return (*id, can, n.numeric_value().is_some());
            }
        }
        panic!("no control is named {name:?}; there is\n{}", read(&tree))
    }

    fn reader_asks(
        &mut self,
        name: &str,
        action: accesskit::Action,
        data: Option<accesskit::ActionData>,
    ) {
        let (target_node, can, _) = self.reader_node(name);
        assert!(
            can.contains(&action),
            "{name:?} can't {action:?}, only {can:?}"
        );
        let ask = accesskit::ActionRequest {
            action,
            target_tree: accesskit::TreeId::ROOT,
            target_node,
            data,
        };
        let event = self.engine.access(&ask, &mut Estimate);
        self.deliver(event);
        self.update();
    }

    /// What is wrong with what is on screen now, the worst first: see
    /// [`crate::dev::Issue`]. Text is measured roughly here, so what fits
    /// only just may be reported as cut off, or the other way round.
    pub fn issues(&mut self) -> Vec<Issue> {
        self.engine.issues(&mut Estimate)
    }

    /// Fails the test if something is wrong with what is on screen, in a
    /// window as small as it can get (but at least 360 wide), as it is now,
    /// and a wide one. Hints don't count; [`Screen::issues`] has those too.
    ///
    /// ```ignore
    /// screen.click("Delete");   // opens the dialog
    /// screen.check();
    /// ```
    pub fn check(&mut self) {
        let now = self.engine.size();
        let widths = self.engine.view.dev().map(|d| d.widths(now.0));
        let widths = widths.unwrap_or_else(|| vec![now.0]);
        let mut report = String::new();
        let mut seen: Vec<(&str, usize)> = Vec::new();
        for w in widths {
            if self.engine.size().0 != w {
                self.resize(w, now.1);
            }
            for i in self.issues() {
                let new = i.origin == 0 || !seen.contains(&(i.kind, i.origin));
                if i.level != Level::Hint && new {
                    seen.push((i.kind, i.origin));
                    report += &format!("\nin a window {w} wide, {i}\n");
                }
            }
        }
        if self.engine.size() != now {
            self.resize(now.0, now.1);
        }
        assert!(report.is_empty(), "{report}");
    }

    /// Uses the UI at random for `steps` steps: clicks, drags, types, turns
    /// the wheel and resizes the window, and fails if that crashes it or
    /// breaks its state. The same `seed` does the same again; a failure
    /// prints the last steps.
    ///
    /// It really runs the actions it finds. Don't point it at an app that
    /// deletes files or ends processes.
    pub fn monkey(&mut self, seed: u64, steps: usize) {
        let mut m = Monkey {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
            seed,
            last: Default::default(),
        };
        let size = self.engine.size();
        for step in 0..steps {
            let (w, h) = self.engine.size();
            // Mostly on something that can be clicked.
            let spots: Vec<crate::Rect> = {
                let drawn = &self.engine.frame.boxes;
                let all = self.engine.meta().interactive.iter();
                let window = crate::Rect::new(0.0, 0.0, w, h);
                all.map(|it| drawn[it.index].bounds().intersect(window))
                    .filter(|r| r.w > 1.0 && r.h > 1.0)
                    .collect()
            };
            let spot = |m: &mut Monkey| match spots.is_empty() || m.below(5) == 0 {
                true => (m.unit() * w, m.unit() * h),
                false => {
                    let r = spots[m.below(spots.len())];
                    (r.x + r.w * m.unit(), r.y + r.h * m.unit())
                }
            };
            match m.below(20) {
                0..=8 => {
                    let (x, y) = spot(&mut m);
                    m.does(format!("click_at({x:.1}, {y:.1})"));
                    self.click_at(x, y);
                }
                9 | 10 => {
                    let (from, to) = (spot(&mut m), spot(&mut m));
                    m.does(format!("drag_at({from:.1?}, {to:.1?})"));
                    self.drag_at(from, to);
                }
                11 | 12 => {
                    const TEXTS: &[&str] =
                        &["a", "Hello", "é😀", "-1", "0", "99999999999", "'\"\\", " "];
                    let text = TEXTS[m.below(TEXTS.len())];
                    m.does(format!("type_text({text:?})"));
                    self.type_text(text);
                }
                13..=16 => {
                    const KEYS: &[NamedKey] = &[
                        NamedKey::Tab,
                        NamedKey::Tab,
                        NamedKey::Enter,
                        NamedKey::Space,
                        NamedKey::Escape,
                        NamedKey::Backspace,
                        NamedKey::Delete,
                        NamedKey::ArrowLeft,
                        NamedKey::ArrowRight,
                        NamedKey::ArrowUp,
                        NamedKey::ArrowDown,
                        NamedKey::Home,
                        NamedKey::End,
                        NamedKey::PageDown,
                    ];
                    let key = KEYS[m.below(KEYS.len())];
                    m.does(format!("press({key:?})"));
                    self.press(key);
                }
                17 => {
                    let dy = m.unit() * 2000.0 - 1000.0;
                    m.does(format!("wheel({dy:.0})"));
                    self.wheel(dy);
                }
                18 => {
                    let (w, h) = (200.0 + m.unit() * 1400.0, 150.0 + m.unit() * 900.0);
                    m.does(format!("resize({w:.0}, {h:.0})"));
                    self.resize(w, h);
                }
                _ => {
                    let (x, y) = spot(&mut m);
                    m.does(format!("point_at({x:.1}, {y:.1}); wait(6.0)"));
                    self.point_at(x, y);
                    self.wait(6.0);
                }
            }
            if let Some(i) = self.engine.broken().first() {
                panic!("{i}");
            }
            // It is slow, but must not panic either, whatever is on screen.
            if step % 10 == 9 {
                self.engine.issues(&mut Estimate);
            }
        }
        m.last.clear();
        self.resize(size.0, size.1);
    }

    /// What the user chooses in the next file dialog ([`crate::Files`]).
    /// Say it before the click that opens it; a dialog nothing was said for
    /// is cancelled. Then [`Screen::settle`] brings the answer.
    pub fn choose_files<P: Into<std::path::PathBuf>>(
        &mut self,
        files: impl IntoIterator<Item = P>,
    ) {
        crate::files::pretend(Some(files.into_iter().map(Into::into).collect()));
    }

    /// Holds files over the window, as `@drag-files` tells; `false` takes them
    /// away again.
    pub fn hold_files(&mut self, held: bool) {
        self.engine.files_held(held);
        self.update();
    }

    /// Drops files from outside on the element that shows `text`.
    pub fn drop_files<P: Into<std::path::PathBuf>>(
        &mut self,
        text: &str,
        files: impl IntoIterator<Item = P>,
    ) {
        let at = self.scroll_to(text, 0);
        self.hold_files(true);
        for f in files {
            self.engine.file_dropped(f.into());
        }
        self.engine.timers(Instant::now());
        self.point_at(at.0, at.1);
    }

    /// Waits for [`crate::Background`] work to finish and shows what it
    /// brought. Panics if it takes more than ten seconds.
    pub fn settle(&mut self) {
        let bell = Bell::here();
        let end = Instant::now() + Duration::from_secs(10);
        while bell
            .wait(end.saturating_duration_since(Instant::now()))
            .expect("background work ends within 10 seconds")
        {
            self.engine.background();
            self.update();
        }
        self.update();
    }

    /// Resizes the window, as dragging its edge would.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.engine.resize(width, height);
        self.deliver(Some(Event::Resize { width, height }));
    }

    /// Closes the window, as its close button would. [`Screen::exited`] tells
    /// whether the app let it.
    pub fn close(&mut self) {
        self.deliver(Some(Event::Close));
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

    /// Holds these keys down from now on, for clicks: `s.hold_keys(ModifiersState::SHIFT)`,
    /// and `s.hold_keys(ModifiersState::empty())` lets them go.
    pub fn hold_keys(&mut self, modifiers: ModifiersState) {
        self.engine.modifiers = modifiers;
    }

    /// Taps the first label showing `text` with a finger.
    pub fn tap(&mut self, text: &str) {
        let at = self.scroll_to(text, 0);
        self.finger(Phase::Down, at);
        self.finger(Phase::Up, at);
    }

    /// Holds a finger on the first label showing `text` until it counts as a
    /// right click, then lifts it.
    pub fn long_press(&mut self, text: &str) {
        let at = self.scroll_to(text, 0);
        self.finger(Phase::Down, at);
        self.now += LONG_PRESS;
        self.update();
        self.finger(Phase::Up, at);
    }

    /// Moves a finger over the screen, from one point of the window to
    /// another, and lifts it: scrolls what is there.
    pub fn swipe(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.finger(Phase::Down, from);
        for n in 1..=8 {
            let part = n as f32 / 8.0;
            self.now += Duration::from_millis(16);
            let at = |a: f32, b: f32| a + (b - a) * part;
            self.finger(Phase::Moved, (at(from.0, to.0), at(from.1, to.1)));
        }
        self.finger(Phase::Up, to);
    }

    fn finger(&mut self, phase: Phase, at: (f32, f32)) {
        let event = self.engine.touch(phase, 0, at, self.now, &mut Estimate);
        self.deliver(event);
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

    /// A test sees everything where it ends up, as people do who ask for less
    /// motion. After this, things move and run by themselves here too: a
    /// `<carousel autoplay>` goes on, and a `@timer` hears that nothing has to
    /// be still.
    pub fn with_motion(&mut self) {
        self.engine.move_freely();
        self.update();
    }

    /// Lets `seconds` go by: an `<overlay timeout>` closes when its are over.
    pub fn wait(&mut self, seconds: f32) {
        self.now += std::time::Duration::from_secs_f32(seconds);
        crate::clock::pretend(self.now);
        self.update();
    }

    /// Whether the app goes on drawing by itself, as with a spinner on screen.
    /// What only moves to its place has two minutes for it.
    pub fn keeps_drawing(&mut self) -> bool {
        (0..240).all(|_| self.engine.frame(0.5, &mut Estimate))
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
        let event = self.engine.pointer_moved((x, y), self.now, &mut Estimate);
        self.deliver(event);
    }

    /// The pointer leaves the window.
    pub fn leave(&mut self) {
        let event = self.engine.pointer_left();
        self.deliver(event);
    }

    /// Turns the wheel where the pointer is by `dy` pixels (down when
    /// positive).
    pub fn wheel(&mut self, dy: f32) {
        self.engine.wheel(dy);
        self.deliver(None);
    }

    /// Turns the wheel sideways (or with Shift held) over the pointer.
    pub fn wheel_sideways(&mut self, dx: f32) {
        self.engine.wheel_sideways(dx);
        self.deliver(None);
    }

    /// Types `text` with the keyboard, a character at a time; a line break
    /// is the Enter key.
    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            if c == '\n' {
                self.press(NamedKey::Enter);
                continue;
            }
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

    /// The shape the pointer has where it is now.
    pub fn cursor(&self) -> crate::CursorIcon {
        self.engine.icon
    }

    /// The labels as they are drawn: hovered, faded, scrolled.
    pub fn labels(&self) -> &[crate::TextLabel] {
        &self.engine.frame.texts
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

    /// Presses at one point of the window, moves to another in a tenth of a
    /// second and lets go: a `@drag`, `@pan` or `@swipe` with the mouse. For a
    /// finger there is [`Screen::swipe`].
    pub fn drag_at(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.hold(from, to);
        self.let_go();
    }

    /// Like [`Screen::drag_at`], but keeps holding, to see what that looks
    /// like; [`Screen::let_go`] ends it.
    pub fn hold(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.point_at(from.0, from.1);
        self.press_button();
        self.now += Duration::from_millis(100);
        self.point_at(to.0, to.1);
    }

    /// Lets go of the button, where the pointer is.
    pub fn let_go(&mut self) {
        self.release_button();
    }

    fn press_button(&mut self) {
        self.engine.pointer_pressed(self.now, &mut Estimate);
        self.deliver(None);
    }

    fn release_button(&mut self) {
        let event = self.engine.pointer_released(self.now);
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
            let closing = matches!(event, Event::Close);
            let app = &mut self.app;
            let control = self.engine.deliver(event, &mut |ui, event, ctl| {
                crate::app::handle(app, ui, event, ctl)
            });
            self.exited |= control.exit || control.close || (closing && !control.stay);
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
        self.engine.labels(text)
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

/// Where [`Screen::monkey`] gets its ideas, and what it did last.
struct Monkey {
    state: u64,
    seed: u64,
    last: std::collections::VecDeque<String>,
}

impl Monkey {
    /// A number under `n` (splitmix64).
    fn below(&mut self, n: usize) -> usize {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn unit(&mut self) -> f32 {
        self.below(10_000) as f32 / 10_000.0
    }

    fn does(&mut self, step: String) {
        if self.last.len() == 12 {
            self.last.pop_front();
        }
        self.last.push_back(step);
    }
}

impl Drop for Monkey {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("monkey({}, ...) did last:", self.seed);
            self.last.iter().for_each(|s| eprintln!("    s.{s};"));
        }
    }
}

/// Not parked off screen, and inside its clip rectangle.
/// The accessibility tree as text.
fn read(tree: &accesskit::TreeUpdate) -> String {
    use accesskit::{Node, NodeId, Role, Toggled};
    let nodes: std::collections::HashMap<NodeId, &Node> =
        tree.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let mut out = String::new();
    let root = tree.tree.as_ref().map(|t| t.root);
    let mut left: Vec<(NodeId, usize)> = root.map(|r| (r, 0)).into_iter().collect();
    while let Some((id, deep)) = left.pop() {
        let n = nodes[&id];
        if n.role() == Role::TextRun {
            continue;
        }
        if deep > 0 {
            out += &"  ".repeat(deep - 1);
            out += &match n.role() {
                Role::Label => "text".to_string(),
                r => format!("{r:?}").to_lowercase(),
            };
            let label = n.label().or(n.value().filter(|_| n.role() == Role::Label));
            if let Some(l) = label {
                out += &format!(" {l:?}");
            }
            if let Some(v) = n.value().filter(|_| n.role() != Role::Label) {
                out += &format!(" = {v:?}");
            }
            if let Some(v) = n.numeric_value() {
                out += &format!(" = {v}");
            }
            match n.toggled() {
                Some(Toggled::True) => out += ", checked",
                Some(_) => out += ", not checked",
                None => {}
            }
            let states = [
                (n.is_selected() == Some(true), "selected"),
                (n.is_expanded() == Some(true), "open"),
                (n.is_expanded() == Some(false), "closed"),
                (n.is_disabled(), "disabled"),
                (n.is_read_only(), "read-only"),
                (n.invalid().is_some(), "invalid"),
                (tree.focus == id, "focused"),
            ];
            for (_, name) in states.iter().filter(|s| s.0) {
                out += &format!(", {name}");
            }
            if let Some(p) = n.placeholder() {
                out += &format!(" (like {p:?})");
            }
            if let Some(d) = n.description() {
                out += &format!(" ({d})");
            }
            out.push('\n');
        }
        left.extend(n.children().iter().rev().map(|c| (*c, deep + 1)));
    }
    out
}

pub(crate) fn visible(t: &TextLabel) -> bool {
    t.y > -1.0e6
        && !t.text.is_empty()
        && t.clip
            .is_none_or(|c| c.contains(t.x + 0.5, t.y + t.size * 0.5))
}

/// Fonts for tests: every character is half as wide as the text is high.
pub(crate) struct Estimate;

impl Fonts for Estimate {
    fn measure(&mut self, text: &str, size: f32, _: u32, wrap: f32) -> [f32; 2] {
        let lines = lines(text, size, wrap);
        let width = lines.iter().map(|l| l.xs[l.end - l.start]);
        let (w, h) = (width.fold(0.0, f32::max), size * 1.3);
        match wrap < 0.0 {
            true => [w.min(-wrap), h],
            false => [w, h * lines.len() as f32],
        }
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
