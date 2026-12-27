# Windows and app events

Ask before the window closes, open a second one, and do what doesn't belong in a store.

## Apps with their own event code

Most apps need only [stores](state.md). Some state doesn't belong in one: system samples, open files, a socket. And some things happen to the window, not to a button in it. For these, implement [`ruvi::App`](../crates/ruvi/src/app/mod.rs), and only the methods you need:

```rust
use ruvi::{Click, Control};
use std::time::Duration;

impl ruvi::App<ui::UiState> for Monitor {
    fn start(&mut self, ui: &mut ui::UiState, ctl: &mut Control) {
        ctl.every(Duration::from_secs(1)); // calls tick() every second
    }
    fn tick(&mut self, ui: &mut ui::UiState, _: &mut Control) {
        self.sample();
    }
    fn click(&mut self, _: &mut ui::UiState, click: Click, _: &mut Control) {
        if click.id == "pause" { self.paused = !self.paused; }
    }
    fn view(&self, ui: &mut ui::UiState) {
        ui.system.cpu = self.cpu;
        ui.system.paused = self.paused;
    }
}

fn main() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), Monitor::new())
}
```

| Method | When |
| --- | --- |
| `start` | The window opened, and nothing is drawn yet. |
| `tick` | The timer of `ctl.every(...)` fired. |
| `click` | An element with an `id` was clicked. `@click` actions run before it. |
| `key` | A key that ruvi didn't use itself, for focus or scrolling. |
| `hover` | The pointer came onto another element with an `id`. |
| `resize` | The window has another size. |
| `close` | The user [closes the window](#before-the-window-closes). |
| `view` | After `start`, `tick`, `click`, `key` and `close`. |

The other methods change your own state, and `view` copies it into the stores. It writes everything every time. That is cheap, because only differences reach the screen.

`examples/rs-process-manager` is built this way. `ruvi::run(window, state, |ui, event, control| ...)` is the lowest level: one closure gets every [`Event`](reference.md#events).

### Helpers for it

| Helper | What it does |
| --- | --- |
| `TextInput` | A text field's contents: typing, Backspace, Ctrl+Backspace, Ctrl+U and a length limit. |
| `Selection<K>` | The selected item, kept by key so it survives sorting. `step` handles ↑ ↓, `toggle` handles clicks, `retain` drops a selection whose item is gone. |
| `Sort<C>` | The sorted column and direction: `click`, `order`, `header`. |
| `KeyPress` | `is(NamedKey::Enter)`, `ctrl_char('s')`, `typed()`. |

## Before the window closes

`close` of your `App` runs when the user closes the window. Save there what must not be lost, or keep the window open and ask:

```rust
fn close(&mut self, ui: &mut ui::UiState, ctl: &mut Control) {
    if ui.notes.unsaved() {
        ui.notes.asking = true;  // opens the dialog
        ctl.stay_open();
    }
}
```

```html
<confirm v-model="notes.asking" title="Close without saving?" ok="Close" @ok="notes.discard" />
```

`notes.discard` then calls `ruvi::close()`.

| In an action | |
| --- | --- |
| `ruvi::close()` | Closes the window, without asking `close`. |
| `ruvi::try_close()` | Closes it as its button does: `close` is asked. |
| `ruvi::exit()` | Ends the whole app, without asking. |

In a test, `screen.close()` closes the window, and `screen.exited()` tells whether it did. `examples/db-client` asks like this.

## More windows

Each window is a `.rui` file of its own. `build.rs` compiles both:

```rust
fn main() {
    ruvi_build::compile("ui/app.rui");
    ruvi_build::compile("ui/settings.rui");
}
```

`src/lib.rs` has a module for each, and an action opens the second with `ruvi::open_window`:

```rust
pub mod settings {
    ruvi::include_ui!("settings");
}
```

```rust
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    #[ruvi(skip)]
    settings: ruvi::Opened,              // the window, while it is open
    #[ruvi(skip)]
    saved: ruvi::Background<String>,     // what is saved there
}

impl Page {
    pub fn change(&mut self) {
        if self.settings.focus() {      // it is open already
            return;
        }
        let mut ui = crate::settings::UiState::new();
        ui.form.fill(&self.name, self.saved.sender());
        self.settings = ruvi::open_window(crate::settings::WINDOW, ui, ());
    }
    pub fn on_background(&mut self) {
        while let Some(name) = self.saved.take() {
            self.name = name;
        }
    }
}
```

`examples/two-windows` has all of it, with the second window and tests.

- `open_window` takes the window, its state and an `App` or `()`, as `ruvi::launch` does for the first.
- **Windows have separate states.** To tell another one something, give it a `sender()` of a `Background`, as above. What it sends arrives in `on_background`.
- `ruvi::close()` closes the window that the action is in. The app ends with its last window, or with `ruvi::exit()`.
- In a test no window opens. `screen.opened::<settings::UiState, ()>()` gives a `Screen` of the one that would have.
- `ruvi dev` shows the first window only. Phones have [only one](platforms.md#what-doesnt-work-yet).

Fullscreen, maximizing and a size that is remembered: [the window](helpers.md#the-window).
