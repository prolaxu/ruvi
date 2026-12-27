# Helpers

What most apps need sooner or later, and the kit has no component for. All of it is called from [stores](state.md#stores-are-rust), on the UI's thread. An app that doesn't use one of these doesn't pay for it.

## Settings that stay

`ruvi::Saved` keeps values by name until the app is started again:

```rust
const SAVED: ruvi::Saved = ruvi::Saved::new("notes");

impl Page {
    pub fn init(&mut self) {
        self.size = SAVED.get("size").unwrap_or(14.0);
    }
    pub fn bigger(&mut self) -> std::io::Result<()> {
        self.size += 1.0;
        SAVED.set("size", self.size)
    }
}
```

[Example: Settings that stay](../site/live/demos/helpers/saved.rui)

- It keeps text, numbers, `bool`, `theme::Mode`, [dates](#dates), and `Option`, `Vec`, arrays and pairs of them. `get` is `None` for what isn't there or is of another kind. For a struct of your own, implement `ruvi::saved::Save` and `Load`.
- `remove(name)`, `clear()` and `keys()` do the rest. An `Err` goes to the store's `on_error`.
- It is the file `settings.json` in [`ruvi::data_dir`](platforms.md#one-app-for-all-of-them), and `localStorage` in a browser. The file is written beside the old one and then takes its place, so a crash leaves one of the two. One that can't be read is kept as `settings.json.broken`, and the app starts without.
- Every `set` writes the file. For a slider, wait [until the user stops](#not-so-often).
- Anybody who can read the user's files can read it: no passwords in there. For a lot of data, use a database.
- In tests nothing is written, and each test starts with nothing.

### Dark or light

```rust
pub fn init(&mut self) {
    if let Some(mode) = SAVED.get("mode") {
        ruvi::theme::set(mode);
    }
}
pub fn choose(&mut self, mode: ruvi::theme::Mode) -> std::io::Result<()> {
    ruvi::theme::set(mode);
    SAVED.set("mode", mode)
}
```

### The size of the window

`WINDOW` is a plain struct, so change it before the window opens. The [`App`](app-events.md#apps-with-their-own-event-code) hears of the size and of the end:

```rust
#[derive(Default)]
struct Frame {
    size: Option<(u32, u32)>,
}

impl ruvi::App<ui::UiState> for Frame {
    fn resize(&mut self, _: &mut ui::UiState, w: f32, h: f32, _: &mut Control) {
        // As it is when it is small again.
        if !ruvi::is_maximized() && !ruvi::is_fullscreen() {
            self.size = Some((w as u32, h as u32));
        }
    }
    fn close(&mut self, _: &mut ui::UiState, _: &mut Control) {
        if let Some(size) = self.size {
            // Not worth a message.
            let _ = SAVED.set("window", size);
        }
    }
}

fn main() -> Result<(), ruvi::Error> {
    let mut window = ui::WINDOW;
    if let Some((w, h)) = SAVED.get("window") {
        (window.width, window.height) = (w, h);
    }
    ruvi::launch(window, ui::UiState::new(), Frame::default())
}
```

`close` isn't called after `ruvi::exit()`: save it before that too, if the app has a "Quit". Where the window was isn't kept: Wayland doesn't tell.

## Links

`href` on a `<btn>`, an `<item>` or any box opens a link in the user's browser or mail program, and tells screen readers that it is one:

```html
<btn href="https://ruvi.dev" label="Website" />
<item :href="page.url">...</item>
```

It runs after a `@click` that is there too. In a store, `ruvi::open_url(&url)?` does the same.

Only `http`, `https`, `mailto` and `tel` are opened. Anything else is an error, because a link from a file or a server must not start a program. An `href` that is a fixed text is checked when the app is compiled; one from the store that isn't allowed does nothing but say so on standard error.

## Dates

`ruvi::date::Date` is a day and a time on it, as the calendar and the clock on the wall show them:

```rust
use ruvi::date::{Date, Unit};

let due = Date::parse("2026-01-31")?;       // None if it is no date
due.add(1, Unit::Month)                     // 2026-02-28
due.format("dddd, D MMMM YYYY")             // Saturday, 31 January 2026
Date::today().diff(due, Unit::Day)          // days since then
Date::today().since(born, Unit::Year)       // an age
due.start_of(Unit::Week)                    // Monday, midnight
from <= due && due <= to                    // between
```

[Example: Dates](../site/live/demos/helpers/dates.rui)

In a template, `format_date(page.due, 'D MMM YYYY')` shows the text that a [`<date>`](components/date.md) holds. What isn't a date stays as it is.

| Mask | |
| --- | --- |
| `YYYY`, `YY` | 2026, 26 |
| `M`, `MM`, `Mo`, `MMM`, `MMMM` | 3, 03, 3rd, Mar, March |
| `D`, `DD`, `Do` | 9, 09, 9th |
| `dd`, `ddd`, `dddd` | Mo, Mon, Monday |
| `d`, `do`, `E` | The day of the week: 0 to 6 from Sunday, and 1 to 7 from Monday. |
| `H`, `HH`, `h`, `hh`, `m`, `mm`, `s`, `ss` | 14, 14, 2, 02, and minutes and seconds. |
| `S`, `SS`, `SSS` | Parts of a second. |
| `A`, `a`, `aa` | PM, pm, p.m. |
| `Q`, `Qo`, `DDD`, `DDDo`, `DDDD` | The quarter, and the day of the year. |
| `w`, `wo`, `ww`, `GG`, `GGGG` | The ISO week, and the year it counts for. |
| `Z`, `ZZ`, `X`, `x` | The time zone, and seconds and milliseconds since 1970. |
| `[at]` | Itself. |

These are Quasar's. The names are [words](theming.md#the-kits-words), so they follow the app's language.

- `Date::parse` reads `2026-03-09`, with a time too, and what servers send, `2026-03-09T14:30:05Z`, which becomes the time here. `Date::parse_as("9.3.2026", "D.M.YYYY")` reads by a mask.
- A month after 31 January is the last of February. A day later is the same time on the clock, also when the clocks change in between.
- To measure time that passes, or to tell it to a server, use `unix()` and `Date::from_unix(seconds)`, which go by the time zone of the computer.

## Not so often

A text box with `debounce="300"` runs its `@change` when nothing was typed for 300 milliseconds. For anything else, `Background::after` waits, and starts again when it is called again:

```rust
#[ruvi(skip)]
quiet: ruvi::Background<()>,

pub fn resized(&mut self) {
    self.quiet.after(Duration::from_millis(300), ());
}
pub fn on_background(&mut self) {
    while self.quiet.take().is_some() {
        self.save();
    }
}
```

`cancel()` forgets what waits. `ruvi::Throttle` does the opposite, it lets the first one through and then none for a while: `if self.asked.ready(Duration::from_secs(5)) { ... }`. In a test, `screen.wait(0.3)` lets the time of both go on.

## Saving a file

`Files::write` asks the user where to and writes text or bytes. `ruvi::Csv` makes a table for spreadsheets:

[Example: Export](../site/live/demos/helpers/export.rui)

```rust
let mut table = ruvi::Csv::new();
table.row(["Name", "Note"]);
for p in &self.people {
    table.row([&p.name, &p.note]);
}
ruvi::Files::new().name("people.csv").write(table, &self.written);
```

The answer comes to `on_background`: the path, `None` if the user cancelled, or an error. In a browser it is a download, and the answer is `None`. Phones have no dialog yet, which is an error.

A cell that begins like a formula gets a `'` in front. Names and notes are written by others, and a formula in them would run on the computer of whoever opens the table. Numbers stay numbers. `Csv::separated_by(';')` is for Excel in countries that write 1,5.

## The window

| | |
| --- | --- |
| `ruvi::fullscreen(true)`, `toggle_fullscreen()`, `is_fullscreen()` | As big as the screen. A browser does it only right after a click or a key. Not on Android. |
| `ruvi::minimize()`, `toggle_maximized()`, `is_maximized()` | Desktops only. |
| `ruvi::try_close()` | Closes it as the button in the title bar does: the app is [asked first](app-events.md#before-the-window-closes). `ruvi::close()` doesn't ask. |
| `ruvi::drag_window()` | Moves the window with the pointer, for [a title bar of your own](components/window-bar.md). |

In a test there is no window, and `screen.window()` says what became of it.

## What it runs on

`ruvi::platform()` has `os`, `web`, `mobile` and `touch`:

```rust
let keys = if ruvi::platform().os == ruvi::Os::MacOs { "Cmd+S" } else { "Ctrl+S" };
```

Don't choose a layout by it: a desktop has narrow windows too, and `md:` goes by the width. On a desktop, `touch` is false until a finger touched the window. Whether the app is dark is `ruvi::theme::is_dark()`.

`ruvi::web::online()` says whether the browser has a network. For native apps there is no such thing: try the request, and show what went wrong.

## An id

`ruvi::uid()` is an id that nobody else has, like `3f0c1b9a-5d24-4e86-9c1f-0a7e2b64d5c8`, for a row that is made before the server knows it. It is no secret, so make no password of it.
