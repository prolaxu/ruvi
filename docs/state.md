# State and actions

What an app knows is in stores: plain Rust structs. The template shows their fields and calls their methods. There are no setters, and nothing to refresh by hand: after each event ruvi looks at what changed and draws only that.

[Example: A to-do list](../site/live/demos/inputs/input-submit.rui)

## Stores are Rust

```rust
#[derive(ruvi::Store)]
pub struct Notes {
    pub query: String,              // state: any pub field
    #[ruvi(max = 500)]              // how many rows the page has room for
    pub all: Vec<Row>,              // a list, for v-for
    #[ruvi(default = "Ready")]      // a starting value
    pub status: String,
    cache: Vec<Row>,                // private: the template can't see it
}

#[derive(ruvi::Item)]
pub struct Row {
    pub title: String,
    pub done: bool,
}

impl Notes {
    // Runs once, before the window opens.
    pub fn init(&mut self) {
        self.all.push(Row { title: "Buy bread".into(), done: false });
    }
    // A getter: `{{ notes.left }}`.
    pub fn left(&self) -> usize {
        self.all.iter().filter(|r| !r.done).count()
    }
    // An action: `@click="notes.toggle(i)"`.
    pub fn toggle(&mut self, index: usize) {
        self.all[index].done = !self.all[index].done;
    }
}
```

In the template it is `notes`, its name in snake case: `SystemStats` is `system_stats`. In Rust it is a field of `UiState`: `ui.notes.query`.

A store in a file of its own is shared by [all pages that import it](projects.md#share-a-store). One in a component's `<rscript>` is [that component's own](own-components.md#state-of-its-own).

### What a field can be

| Rust | In the template |
| --- | --- |
| `f32` and every other number type | A number, read as `f32`. |
| `bool` | True or false. |
| `String`, `&'static str`, `Cow<str>` | Text. |
| `ruvi::Color`, `[f32; 4]` | A color. |
| `Vec<Item>`, where `Item` has `#[derive(ruvi::Item)]` | [A list](lists.md). Items can have `&self` getters too. |
| Another store, `pub player: Player` | [A part of this one](#stores-in-stores). |

| Attribute | What it does |
| --- | --- |
| `#[ruvi(default = 1.5)]` | The field's value at the start. |
| `#[ruvi(max = 500)]` | On a `Vec`: how many rows the page has room for. 100 without it. In Rust it is `Self::ALL_MAX` for a list `all`. |
| `#[ruvi(skip)]` | For what the page never reads, like a database handle or a `ruvi::Background`. The type needs only `Default`. |
| `#[ruvi(name = "sys")]` | On the struct: another name in templates. |

The derives write `Clone`, `PartialEq` and `Default` for you. ruvi needs them to see changes.

### Getters

`pub fn x(&self) -> T` is shown like a field. ruvi reads its body to see which fields it uses, through private helpers too, and works it out again only when one of them changed. A getter that reads private fields is worked out again whenever anything in the store changes.

### Actions

`pub fn x(&mut self)` can be called from `@click` and the other events. It can take numbers, bools, text and colors:

```html
<btn label="Urgent" @click="notes.tag(i, 'urgent', n.level + 1)" />
```

- The index of a `v-for` alone, as the first value, is the item that was clicked. It is checked against the list first, so a click on a row that just went away does nothing.
- Actions run on the UI's thread. What takes long belongs in the [background](#background-work).

### When something goes wrong

An action, and `init`, may return a `Result`, so use `?` freely. The error goes to `on_error`, as text. Without that method it is printed.

```rust
pub fn open(&mut self, index: usize) -> Result<(), Error> { /* ... */ }

pub fn on_error(&mut self, error: String) {
    self.status = error;
}
```

### Stores in stores

A `pub` field can be another store. With `pub player: Player` in `App`:

- Templates have `app.player.volume`, `v-for="s in app.player.queue"` and `@click="app.player.next"`. The actions of `App` have `self.player`.
- `Player` is then a part of `App`, not a store of its own. It starts first, so `App::init` finds it ready.
- An item can have a struct as a field in the same way, `note.author.name`. Derive `ruvi::Item` for that one too.

### Mistakes the build finds

A method that is missing or private, a getter used as an action, a field of the wrong type, and an action outside of a `v-for` that needs an index. The error says what the store has instead.

## Background work

A slow action freezes the window. Run slow work in a `ruvi::Background` field instead, on a thread of its own:

```rust
#[derive(ruvi::Store)]
pub struct Page {
    pub words: usize,
    pub busy: bool,
    pub error: String,
    #[ruvi(skip)]
    load: ruvi::Background<std::io::Result<String>>,
}

impl Page {
    pub fn read(&mut self) {
        self.busy = true;
        self.load.run(|| std::fs::read_to_string("book.txt"));
    }
    // ruvi calls this when something came back.
    pub fn on_background(&mut self) {
        while let Some(text) = self.load.take() {
            self.busy = false;
            match text {
                Ok(text) => self.words = text.split_whitespace().count(),
                Err(e) => self.error = e.to_string(),
            }
        }
    }
}
```

[Example: More as you scroll](../site/live/demos/lists/infinite-scroll-basic.rui)

- `sender()` gives something that sends more than once, from any thread: for progress, or a connection that stays open. [Sending files](components/uploader.md#sending-them) does so.
- `after(duration, value)` waits instead of working: [not so often](helpers.md#not-so-often).
- If the work panics there is no result. Return a `Result`, and show what went wrong.
- For HTTP there is `ruvi-net`: [an example](devkit.md#network-requests).
- In a test, `screen.settle()` waits until the work is done.

## Helpers for stores

| Helper | What it does |
| --- | --- |
| `ruvi::Query` | A search box's text, lowercased once: `q.matches(&title)`, `q.any([&*title, &*body])`. Empty matches everything. |
| `ruvi::Items` | `Vec` methods that take an index and can't panic: `edit(i, f)`, `take(i)`, `move_up(i)`, `move_down(i)`. Also `push_capped(x, max)`, `push_front_capped(x, max)` (a history), and `mark(\|r\| &mut r.selected, \|r\| r.id == open)`. |
| `ruvi::assign` | [Refills a list](lists.md#change-a-list) from an iterator, keeping its allocation. |
| `ruvi::clip`, `ruvi::preview` | `clip(text, 40)` cuts to 40 characters with `…`. `preview` does so with the first line only. |
| `ruvi::fmt` | `bytes(1536)` → `1.5 KB`, `thousands(1234567)` → `1,234,567`, `duration(secs)` → `3h 2m`, `clock12("14:30")` → `2:30 PM`, `percent(part, whole)`. The same as [in templates](templates.md#format-numbers-times-and-dates). |
| `ruvi::date` | [Dates](helpers.md#dates): `Date::parse(&text)`, `format`, `add`, `diff`. |
| `ruvi::uid` | [An id](helpers.md#an-id) that nobody else has. |
| `ruvi::color` | `const RED: Color = color::hex("#ef4444")`, checked when the app is compiled. Also `alpha`, `mix` and `steps`. |

[Helpers](helpers.md) has what is more than a function: settings that stay, links, dates, files to save, and the window.
