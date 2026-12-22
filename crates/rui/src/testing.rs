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
//! Text is measured roughly (half its size per character), so test what is
//! shown and what happens, not exact pixel positions.

use crate::{Key, KeyPress, ModifiersState, NamedKey, TextLabel, View};

/// A view laid out in a pretend window, driven the way the event loop
/// drives it: every event runs its handler, then syncs and lays out again.
pub struct Screen<V: View> {
    view: V,
    width: f32,
    height: f32,
}

impl<V: View> Screen<V> {
    /// Shows `view` in a 1000 x 800 window.
    pub fn new(view: V) -> Self {
        Self::with_size(view, 1000.0, 800.0)
    }

    /// Shows `view` in a `width` x `height` window (`md:` styles apply from 768 wide).
    pub fn with_size(view: V, width: f32, height: f32) -> Self {
        let mut s = Self {
            view,
            width,
            height,
        };
        s.update();
        s
    }

    /// The state, to check it: `screen.ui().todos.items.len()`.
    pub fn ui(&self) -> &V {
        &self.view
    }

    /// The state, to change it as app code would. Call [`Screen::update`]
    /// afterwards to show the change.
    pub fn ui_mut(&mut self) -> &mut V {
        &mut self.view
    }

    /// Shows changes made through [`Screen::ui_mut`].
    pub fn update(&mut self) {
        self.view.sync();
        let measure = &mut |t: &str, size: f32, _: u16, wrap: f32| {
            let w = t.chars().count() as f32 * size * 0.5;
            if wrap > 0.0 && w > wrap {
                [wrap, size * 1.3 * (w / wrap).ceil()]
            } else {
                [w, size * 1.3]
            }
        };
        self.view.layout(self.width, self.height, measure);
    }

    /// Resizes the window, as dragging its edge would.
    pub fn resize(&mut self, width: f32, height: f32) {
        (self.width, self.height) = (width, height);
        self.update();
    }

    /// Every text shown, top to bottom (icons are the glyphs of their names).
    pub fn texts(&self) -> Vec<&str> {
        let mut shown: Vec<&TextLabel> = self.view.texts().iter().filter(|t| visible(t)).collect();
        shown.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        shown.iter().map(|t| t.text.as_ref()).collect()
    }

    /// Whether `text` is shown, as a whole label.
    pub fn shows(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    /// How many labels show `text`.
    pub fn count(&self, text: &str) -> usize {
        self.view
            .texts()
            .iter()
            .filter(|t| visible(t) && t.text == text)
            .count()
    }

    /// Clicks the label showing `text` (the first, top to bottom), as the
    /// mouse would: the element under it with `@click` runs its handler.
    ///
    /// Panics, listing what is shown, if no label shows `text`.
    pub fn click(&mut self, text: &str) {
        self.click_nth(text, 0);
    }

    /// Clicks the `n`th label (from 0, top to bottom) showing `text`: for
    /// list rows that show the same text.
    pub fn click_nth(&mut self, text: &str, n: usize) {
        let mut all: Vec<&TextLabel> = self
            .view
            .texts()
            .iter()
            .filter(|t| visible(t) && t.text == text)
            .collect();
        all.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        let Some(t) = all.get(n) else {
            panic!(
                "no{} label shows {text:?}; shown: {:?}",
                if n > 0 {
                    format!(" {n}th")
                } else {
                    String::new()
                },
                self.texts()
            );
        };
        let (x, y) = (t.x + t.size * 0.25, t.y + t.size * 0.5);
        self.click_at(x, y);
    }

    /// Clicks at a point of the page.
    pub fn click_at(&mut self, x: f32, y: f32) {
        // Pressing a text field focuses it.
        if let Some(k) = self.interactive_at(x, y) {
            let it = &self.view.meta().interactive[k];
            if let (true, Some(id)) = (it.edit, it.id) {
                let item = self.item_of(it.index);
                self.view.action(id, item);
            }
        }
        let (id, item) = self.target_at(x, y).unwrap_or(("", None));
        self.view.action(id, item);
        self.update();
    }

    /// Types `text` into the focused text field, a character at a time.
    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            let s = c.to_string();
            let key = Key::Character(s.as_str().into());
            self.view.key(&KeyPress {
                key: &key,
                text: Some(&s),
                modifiers: ModifiersState::empty(),
            });
            self.update();
        }
    }

    /// Presses a named key (Enter, Backspace, Escape, arrows ...) in the
    /// focused text field. Returns true if the field used it.
    pub fn press(&mut self, key: NamedKey) -> bool {
        let key = Key::Named(key);
        let text = match key {
            Key::Named(NamedKey::Enter) => Some("\r"),
            _ => None,
        };
        let used = self.view.key(&KeyPress {
            key: &key,
            text,
            modifiers: ModifiersState::empty(),
        });
        self.update();
        used
    }

    /// Drags the slider (any `@drag` element) labeled `text` to `x`, 0 to 1
    /// across it: the one under the label, or else the nearest one below it.
    pub fn drag(&mut self, text: &str, x: f32) {
        let t = self
            .find(text)
            .unwrap_or_else(|| panic!("no label shows {text:?}; shown: {:?}", self.texts()));
        let (px, py) = (t.x + t.size * 0.25, t.y + t.size * 0.5);
        let meta = self.view.meta();
        let boxes = self.view.boxes();
        let drags = || (0..meta.interactive.len()).filter(|&k| meta.interactive[k].drag);
        let below = |k: &usize| {
            let b = boxes[meta.interactive[*k].index].bounds();
            (b.x <= px && px < b.x + b.w && b.y >= py).then_some(b.y)
        };
        let Some(k) = drags()
            .rev()
            .find(|&k| self.hit(meta.interactive[k].index, px, py))
            .or_else(|| {
                drags()
                    .filter_map(|k| Some((k, below(&k)?)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(k, _)| k)
            })
        else {
            panic!("no @drag element under or below {text:?}");
        };
        let it = &meta.interactive[k];
        let item = self.item_of(it.index);
        self.view.drag(it.id.unwrap_or(""), x, 0.5, item);
        self.update();
    }

    fn find(&self, text: &str) -> Option<&TextLabel> {
        self.view
            .texts()
            .iter()
            .filter(|t| visible(t) && t.text == text)
            .min_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)))
    }

    /// The topmost box with an id at (x, y), and its list row: what a click
    /// there reports.
    fn target_at(&self, x: f32, y: f32) -> Option<(&'static str, Option<usize>)> {
        let meta = self.view.meta();
        (0..self.view.boxes().len())
            .rev()
            .filter(|&i| self.hit(i, x, y))
            .find_map(|i| {
                let id = meta.box_ids.get(i).copied().flatten()?;
                Some((id, self.item_of(i)))
            })
    }

    /// The topmost interactive element at (x, y); an open overlay takes
    /// every press.
    fn interactive_at(&self, x: f32, y: f32) -> Option<usize> {
        let meta = self.view.meta();
        let boxes = self.view.boxes();
        for l in meta.layers.iter().rev() {
            if boxes.get(l.boxes.0).is_some_and(|b| b.rect[2] > 0.0) {
                return (0..meta.interactive.len()).rev().find(|&k| {
                    let i = meta.interactive[k].index;
                    (l.boxes.0..l.boxes.1).contains(&i) && self.hit(i, x, y)
                });
            }
        }
        (0..meta.interactive.len())
            .rev()
            .find(|&k| self.hit(meta.interactive[k].index, x, y))
    }

    /// Whether box `i` is at (x, y); inside a `<scroll>` area, only where
    /// the area shows it.
    fn hit(&self, i: usize, x: f32, y: f32) -> bool {
        let boxes = self.view.boxes();
        let Some(b) = boxes.get(i) else { return false };
        let area = self
            .view
            .meta()
            .scrolls
            .iter()
            .find(|a| (a.boxes.0..a.boxes.1).contains(&i) && a.index != i);
        b.bounds().contains(x, y) && area.map_or(true, |a| boxes[a.index].bounds().contains(x, y))
    }

    fn item_of(&self, index: usize) -> Option<usize> {
        let (list, slot) = self.view.meta().slot_of(index)?;
        Some(slot + self.view.window(list))
    }
}

/// Shown: not parked off screen (hidden by `v-if`, or an unused list row),
/// and inside its clip rectangle.
fn visible(t: &TextLabel) -> bool {
    t.y > -1.0e6
        && !t.text.is_empty()
        && t.clip
            .map_or(true, |c| c.contains(t.x + 0.5, t.y + t.size * 0.5))
}
