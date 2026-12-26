//! Input at random that no person would think of, for the tests of ruvi.

use super::*;
use accesskit::{Action, ActionData, ActionRequest, NodeId, TreeId};

/// Text that has gone wrong somewhere, sometime.
const TEXTS: &[&str] = &[
    "a",
    "Hello world",
    "e\u{301}",
    "👨\u{200d}👩\u{200d}👧",
    "🇳🇵",
    "नमस्ते",
    "שלום abc",
    "ab\u{2029}אב",
    "one\r\ntwo\rthree\n",
    "\u{0}\u{7f}",
    "\u{200b}",
    "-1.5",
    "99999999999999999999",
    "\t",
];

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
    NamedKey::PageUp,
    NamedKey::PageDown,
    NamedKey::F5,
];

const ACTIONS: &[Action] = &[
    Action::Click,
    Action::Focus,
    Action::Increment,
    Action::Decrement,
    Action::ScrollIntoView,
];

impl<V: View, A: App<V>> Screen<V, A> {
    /// Like [`Screen::monkey`], but rougher: half presses, several fingers,
    /// input methods, screen readers, windows of a few pixels, and events
    /// that come faster than frames. Now and then `change` changes the state,
    /// as an app would in the middle of it, with a random number to go by.
    /// Fails if the UI is broken after a step, or doesn't come to rest.
    #[doc(hidden)]
    pub fn stress(&mut self, seed: u64, steps: usize, mut change: impl FnMut(&mut V, usize)) {
        let mut m = Monkey {
            state: seed ^ 0x5DEE_CE66_D1CE_4E5B,
            seed,
            last: Default::default(),
        };
        if seed % 2 == 1 {
            self.engine.animate();
        }
        for n in 0..steps {
            self.stress_step(&mut m, &mut change);
            // The next event often comes before a frame.
            if m.below(3) > 0 {
                self.update();
                if let Some(event) = self.engine.hover_after_frame() {
                    self.deliver(Some(event));
                }
            }
            if n % 16 == 15 {
                m.does("rest".into());
                self.rest();
            }
            if let Some(what) = self.engine.unsound() {
                panic!("{what}");
            }
        }
        self.engine.modifiers = ModifiersState::empty();
        self.rest();
        m.last.clear();
    }

    /// An app where nothing happens has to stop asking for frames.
    fn rest(&mut self) {
        self.update();
        for _ in 0..80 {
            let event = self.engine.hover_after_frame();
            let moved = event.is_some();
            self.pass(event);
            if !self.engine.redraw && !moved {
                return;
            }
            self.engine.frame(0.1, &mut Estimate);
        }
        assert!(self.engine.lively(), "it asks for frames without end");
    }

    /// Runs what `event` does, without a frame.
    fn pass(&mut self, event: Option<Event<'_>>) {
        let Some(event) = event else { return };
        let app = &mut self.app;
        self.engine.deliver(event, &mut |ui, event, ctl| {
            crate::app::handle(app, ui, event, ctl)
        });
    }

    fn stress_step(&mut self, m: &mut Monkey, change: &mut impl FnMut(&mut V, usize)) {
        let (w, h) = self.engine.size();
        let drawn = &self.engine.frame.boxes;
        let window = crate::Rect::new(0.0, 0.0, w, h);
        let all = self.engine.meta().interactive.iter();
        let spots: Vec<crate::Rect> = all
            .filter_map(|it| Some(drawn.get(it.index)?.bounds().intersect(window)))
            .filter(|r| r.w > 1.0 && r.h > 1.0)
            .collect();
        let at = match spots.is_empty() || m.below(5) == 0 {
            true => (m.unit() * w * 1.2 - 5.0, m.unit() * h * 1.2 - 5.0),
            false => {
                let r = spots[m.below(spots.len())];
                (r.x + r.w * m.unit(), r.y + r.h * m.unit())
            }
        };
        let text = TEXTS[m.below(TEXTS.len())];
        let engine = &mut self.engine;
        let event = match m.below(26) {
            0..=3 => {
                m.does(format!("press at {at:.1?}"));
                let over = engine.pointer_moved(at, self.now, &mut Estimate);
                self.pass(over);
                self.engine.pointer_pressed(self.now, &mut Estimate);
                None
            }
            4..=6 => {
                m.does("release".into());
                engine.pointer_released(self.now)
            }
            7 | 8 => {
                m.does(format!("move to {at:.1?}"));
                engine.pointer_moved(at, self.now, &mut Estimate)
            }
            9 => {
                m.does("leave".into());
                engine.pointer_left()
            }
            10 => {
                m.does(format!("right click at {at:.1?}"));
                let over = engine.pointer_moved(at, self.now, &mut Estimate);
                self.engine.context_pressed();
                over
            }
            11 => {
                let by = [30.0, -30.0, 900.0, -900.0, 1e7, -1e7][m.below(6)];
                m.does(format!("wheel {by}"));
                engine.wheel(by);
                engine.wheel_sideways(by * m.unit());
                None
            }
            12..=14 => {
                let phase = [
                    Phase::Down,
                    Phase::Moved,
                    Phase::Moved,
                    Phase::Up,
                    Phase::Lost,
                ];
                let (phase, id) = (phase[m.below(5)], m.below(2) as u64);
                m.does(format!("finger {id} {phase:?} at {at:.1?}"));
                self.now += Duration::from_millis(m.below(40) as u64);
                engine.touch(phase, id, at, self.now, &mut Estimate)
            }
            15..=18 => {
                let held = [
                    ModifiersState::empty(),
                    ModifiersState::empty(),
                    ModifiersState::SHIFT,
                    ModifiersState::CONTROL,
                    ModifiersState::CONTROL | ModifiersState::SHIFT,
                ][m.below(5)];
                let (key, typed) = match m.below(3) {
                    0 if held.control_key() => {
                        let c = ["a", "c", "v", "x", "z", "y", "u"][m.below(7)];
                        (Key::Character(c.into()), None)
                    }
                    _ => {
                        let key = KEYS[m.below(KEYS.len())];
                        let typed = match key {
                            NamedKey::Enter => Some("\r"),
                            NamedKey::Space => Some(" "),
                            _ => None,
                        };
                        (Key::Named(key), typed)
                    }
                };
                m.does(format!("key {held:?} {key:?}"));
                engine.modifiers = held;
                let clipboard = &mut self.clipboard;
                let out = engine.key(&key, typed, &mut Estimate, clipboard);
                let out = match out {
                    Some(Event::Key { .. }) | None => None,
                    Some(Event::Click { x, y, target, item }) => {
                        Some(Event::Click { x, y, target, item })
                    }
                    Some(_) => None,
                };
                self.pass(out);
                self.engine.modifiers = ModifiersState::empty();
                None
            }
            19 => {
                m.does(format!("type {text:?}"));
                let key = Key::Character(text.into());
                let clipboard = &mut self.clipboard;
                engine.key(&key, Some(text), &mut Estimate, clipboard);
                None
            }
            20 => {
                m.does(format!("compose {text:?}"));
                match m.below(3) {
                    0 => engine.ime_preedit(text),
                    1 => engine.ime_preedit(""),
                    _ => engine.ime_commit(text),
                }
                if m.below(2) == 0 {
                    self.clipboard.set(text.into());
                }
                None
            }
            21 => {
                let size = match m.below(4) {
                    0 => (1.0 + m.unit() * 30.0, 1.0 + m.unit() * 30.0),
                    _ => (200.0 + m.unit() * 1400.0, 150.0 + m.unit() * 900.0),
                };
                m.does(format!("resize to {size:.0?}"));
                engine.resize(size.0, size.1);
                Some(Event::Resize {
                    width: size.0,
                    height: size.1,
                })
            }
            22 => {
                let s = [0.0, 0.4, 6.0][m.below(3)];
                m.does(format!("wait {s}"));
                self.now += Duration::from_secs_f32(s);
                engine.timers(self.now);
                Some(Event::Tick)
            }
            23 => {
                // It may ask for what was there a while ago.
                let tree = engine.access_tree("", 1.0, &mut Estimate);
                let (node, action) = (m.below(tree.nodes.len()), ACTIONS[m.below(5)]);
                let (action, data) = match m.below(4) {
                    0 => (Action::SetValue, Some(ActionData::Value(text.into()))),
                    1 => (Action::SetValue, Some(ActionData::NumericValue(f64::NAN))),
                    _ => (action, None),
                };
                let target_node = match m.below(8) {
                    0 => NodeId(m.below(usize::MAX) as u64),
                    _ => tree.nodes[node].0,
                };
                m.does(format!("reader: {action:?} {target_node:?}"));
                let ask = ActionRequest {
                    action,
                    target_tree: TreeId::ROOT,
                    target_node,
                    data,
                };
                engine.access(&ask, &mut Estimate)
            }
            _ => {
                let by = m.below(1 << 30);
                m.does(format!("change {by}"));
                change(&mut engine.view, by);
                engine.sync();
                None
            }
        };
        self.pass(event);
    }
}
