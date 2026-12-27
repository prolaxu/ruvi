# Testing

`ruvi::testing::Screen` runs an app without a window and uses it the way a person would, like Vue Test Utils: find something by its text, click it, type, drag, and look at what shows. `cargo test` is all it takes.

## Write a test

`tests/app.rs`, for the app that `ruvi new my-app` makes:

```rust
use my_app::ui;
use ruvi::testing::Screen;

#[test]
fn adds_a_todo() {
    let mut s = Screen::new(ui::UiState::new());
    s.click("What needs doing?"); // focuses the input
    s.type_text("Write tests");
    s.press(ruvi::NamedKey::Enter);
    assert!(s.shows("Write tests"));

    s.click("Write tests");
    assert!(s.ui().todos.items[0].done);
    s.check(); // nothing cut off, unreadable or out of reach
}
```

It runs the same code as a real window. So a click under an open dialog lands on the dialog's backdrop. Only text is measured roughly: test what shows and what happens, not exact places.

## What a test can do

### Use the app

| Method | Does |
| --- | --- |
| `click(text)`, `click_nth(text, n)` | Clicks the label showing `text`, or the `n`th from the top. The element under it with `@click` runs its handler. |
| `type_text(text)`, `press(NamedKey)` | Types into the focused text field. `press_with` presses a key with Ctrl or Shift. |
| `hover(text)`, `wheel(dy)`, `right_click(text)` | Moves the pointer onto something, turns the wheel there, clicks with the right button. |
| `drag(label, x)` | Drags the slider labeled `label` to `x`, 0 to 1 across it. |
| `drag_at(from, to)` | Drags with the mouse from one point of the window to another. |
| `hold(from, to)`, `let_go()` | The same, but keeps holding, to check what that looks like. |
| `tap(text)`, `long_press(text)`, `swipe(from, to)` | A finger. |
| `resize(w, h)` | Another window size. `md:` styles start at 768. |
| `close()` | Closes the window, as its button would. |

`Screen::new` is 1000 by 800 pixels, and `Screen::with_size(state, 400.0, 800.0)` a phone.

### Look at it

| Method | Tells |
| --- | --- |
| `shows(text)`, `count(text)`, `texts()` | What is shown. Labels that are hidden (`v-if`) or clipped are not. |
| `ui()`, `ui_mut()` then `update()` | The state, to check it or to change it. |
| `clipboard()`, `opened_url()`, `window()` | What was copied, which link was opened, and what became of the window. |
| `exited()` | Whether the window closed. |
| `read_out()`, `reader_press(name)`, `reader_set(name, value)`, `reader_step(name, up)` | What a [screen reader](accessibility.md#screen-readers) is told, and what it can do. |
| `screenshot(&ui::WINDOW, "menu.png")` | Draws what is on screen to a file. |

### Files, time and work in the background

| Method | Does |
| --- | --- |
| `choose_files(paths)` | Says what the next [file dialog](input.md#choosing-files) answers. |
| `drop_files(text, paths)`, `hold_files(true)` | [Drops files](input.md#dropped-files), or holds them over the window. |
| `settle()` | Waits for `ruvi::Background` work and shows what it brought. |
| `wait(seconds)` | Lets time go by: a notification closes, a `debounce` is over. |
| `opened::<settings::UiState, ()>()` | [The window](app-events.md#more-windows) that an action opened. |

For requests there is [`ruvi_net::fake`](devkit.md#network-requests). [Settings that stay](helpers.md#settings-that-stay) aren't written in tests, and each test starts without any.

## Let it look for mistakes

- `check()` fails if something shown is cut off, out of reach, hard to read or overlapping, in windows of several widths. [What it finds](devkit.md#problems-it-finds). End your tests with it: it looks only at what shows right then.
- `monkey(seed, steps)` clicks, types, drags and scrolls at random, and fails if anything breaks. It really runs the actions it finds, so not on an app that deletes files.

`ruvi dev` can also [write a test from your clicks](devkit.md#going-back-and-tests-from-clicks).

## Testing a component

Put a component on a test page of its own, with the props you want to test, as Vue Test Utils' `mount(Component, { props })` does. A store on the page counts the events it sends.

**1.** The page, `tests/ui/confirm-button.rui`:

```html
<rscript>
import confirm-button from "../../ui/components/confirm-button.rui";

#[derive(ruvi::Store)]
pub struct Events {
    pub confirmed: u32,
}
</rscript>

<template title="confirm-button">
    <col>
        <confirm-button label="Reset" @confirmed="events.confirmed += 1" />
    </col>
</template>
```

**2.** In `build.rs`, compile all pages in that folder:

```rust
ruvi_build::compile_dir("tests/ui");
```

**3.** In `tests/components.rs`, include the page and use it:

```rust
use ruvi::testing::Screen;

mod confirm_button {
    ruvi::include_ui!("confirm-button");
}

#[test]
fn confirm_button_asks_before_it_acts() {
    let mut s = Screen::new(confirm_button::UiState::new());
    s.click("Reset");
    assert_eq!(s.ui().events.confirmed, 0, "asking does not confirm");
    s.click("Sure?");
    assert_eq!(s.ui().events.confirmed, 1);
}
```

`ruvi new` sets this up for a new app, and `examples/counter` tests each of its components this way.

## Testing an app with its own events

`Screen::with_app(ui::UiState::new(), MyApp::default())` also runs your [`ruvi::App`](app-events.md):

- `tick()` fires its timer.
- `app()` reads it.
- `exited()` tells whether it closed itself.
