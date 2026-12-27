# Guide

How to write a ruvi app: the `.rui` file, its state, components, the kit and the helpers. For every element and attribute, see the [reference](reference.md).

## Project layout

`ruvi new my-app` makes an app laid out like a Vue project. The examples are laid out the same way.

```text
my-app/
  build.rs             compiles ui/app.rui
  src/main.rs          opens the window
  src/lib.rs           the app: its UI, and your own Rust modules
  ui/app.rui           the window, and which page is open
  ui/pages/            one file per page
  ui/components/       parts the pages use, one per file
  ui/stores/           shared state, one Rust file per store
  ui/theme.rui         colors and classes
  tests/app.rs         tests of the whole app
  tests/components.rs  tests of single components, on pages in tests/ui/
```

- **Pages** are components that fill the window. `app.rui` imports each one and picks with `v-if="nav.page == 'about'"`. Naming them `<about-page>` keeps them apart from the kit's components, which a file of the same name would replace.
- **A store in its own file is shared**, like a Pinia store. Every page or component that shows it says `<rscript src="../stores/todos.rs" />`, and all of them get the same one. Rust in `ui/stores/` can use the app's modules as `crate::...`.
- **A store written in a component's `<rscript>`** is that component's own state; see [Files and components](#files-and-components).
- **Everything that isn't UI** is plain Rust in `src/`, as `examples/notes` does with its database.
- A small app can be a single `ui/app.rui` with its store in `<rscript>`.

## Add ruvi to a project

`Cargo.toml`:

```toml
[dependencies]
ruvi = "0.2"

[build-dependencies]
ruvi-build = "0.2"
```

Not `cargo add ruvi`: that is another library with the same name.

`build.rs` (imports and `<rscript src>` files are found and watched automatically):

```rust
fn main() {
    ruvi_build::compile("ui/app.rui");
}
```

`src/main.rs`:

```rust
ruvi::main!("app");
```

For an app in one file, that is all. `ruvi::main!` is short for:

```rust
mod ui {
    ruvi::include_ui!("app"); // WINDOW, UiState, your stores, colors::*, ...
}

fn main() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ()) // `()`: no event code of its own
}
```

Run the examples:

```sh
cargo run -p counter
cargo run -p notes
cargo run -p rs-process-manager
```

While you work on an app, run it with `ruvi dev` (`cargo run -p ruvi-cli -- dev -p counter` here): it opens the app again after every change, with its state, beside a window with an inspector, live state, problems and requests. See [devkit.md](devkit.md).

Environment variables:

- `RUVI_WINDOW_SIZE=800x600`: start at this size.
- `RUVI_SNAPSHOT=out.png`: draw one frame to a PNG file and exit, without opening a window. `RUVI_WINDOW_SIZE=800x600` sets its size, `RUVI_SNAPSHOT_SCROLL=600` scrolls it first, `RUVI_SNAPSHOT_CURSOR=x,y` hovers, `RUVI_SNAPSHOT_THEME=light` (or `dark`) picks the mode, and `RUVI_SNAPSHOT_SCALE=2` draws it sharper. In a test, `screen.screenshot(&ui::WINDOW, "menu.png")` saves what is on screen after your clicks.
- `RUVI_REDUCED_MOTION=1`: turn animations off.


## A `.rui` file

A file is a list of sections, like a Vue single-file component:

| Section | What it holds |
| --- | --- |
| `<rscript>` ... `</rscript>` | [Imports](#imports), then Rust: stores, their items, helpers, `use`s. Or `<rscript src="store.rs"/>` to keep it in its own file. |
| `<import src="..."/>` | Another `.rui` file: its tokens, classes, components and stores. `ruvi:kit` and `ruvi:theme` are built in. The same as `import "...";` in an `<rscript>`. |
| `<style>` | `<color>`, `<gradient>` and `<shadow>` tokens, `<class>`es (which may `apply` utilities), and what [sets up your look](#setting-up-your-look): `<theme>`, `<font>` and `<defaults>`. |
| `<template>` | The layout. In the app's main file it is the window, and takes `title`, `app-id`, `icon`, `width`, `height`, `min-width`, `min-height`, `bg`, `resizable`, `frameless` (see [window bar](components/window-bar.md)) and `focus-color`. In an imported file it is a component named after the file. |
| `<component name="...">` | A component, for files that hold several. |

```html
<style>
    <color name="surface" value="#1e293b" />
    <gradient name="brand" from="#4f46e5" to="#7c3aed" />
    <shadow name="card" x="0" y="10" blur="28" color="#00000066" />
    <class name="card" apply="p-6 gap-3 rounded-2xl bg-surface shadow-card hover:lift-3" />
</style>
```

### Template syntax

| Vue | ruvi | |
| --- | --- | --- |
| `{{ expr }}` | `{{ expr }}` | In `<text>`: `<text>{{ notes.total }} notes</text>`. |
| `:attr="expr"` | `:attr="expr"` | Binds `bg`, text `color`, `width`, `height`, and component props. |
| `@click="fn"` | `@click="store.action"` | `@click="page.open && page.close"` runs it only while the condition holds. Also `@submit` and `@change` on inputs. Inside `v-for`, `store.action(i)` passes the index. |
| `v-if` / `v-else-if` / `v-else` | same | A hidden element takes no space and no gap, draws nothing and can't be clicked. |
| `v-for="(item, i) in list"` | `v-for="(p, i) in store.list"` | The element repeats; siblings' layout applies. `i` is a number in expressions. |
| computed order, `v-for="p in sorted"` | `v-for="p in store.list" v-by="v in store.order"` | [Rows in another order](reference.md#rows-in-another-order), without copying them. |
| `watchEffect` in a component | `v-watch="own.work(count)"` | [Runs when what it reads changed](reference.md#work-that-follows-state). |
| `v-for="n in 5"` | `v-for="n in 5"` | Counts from 1. How far has to be known when the app is built, and is 200 at most; `v-if="n <= store.count"` leaves out the rest. |
| `v-model="field"` | `v-model="store.field"` | A text field editing a `String` field, or a component's `model` prop. `v-model:title` binds its `title`. In a `v-for`, a field of the item: `v-model="todo.done"`. `v-model.trim` drops the spaces around the text. |
| `$emit('picked', id)`, `$event` | same | A component's event and its value, declared as `Picked(i32)`. With several, `Moved(i32, i32)`, they are `$event.0` and `$event.1`. |
| props | props | Used by name in expressions: `{{ title }}`, `:bg="tone"`. |
| `<slot name="x">`, `<template #x>`, `$slots.x` | same | [Slots](#slots): places in a component for what the use puts in it. |
| `$attrs` fallthrough | same | Attributes that aren't props (`@click`, `id`, `class`, `v-if`, `width`...) go on the component's root. |

Static attributes are plain text (`bg="#fff"`, `width="50%"`); write `:` to bind. Inside attributes and `{{ }}`, `<` and `&&` need no XML escaping.

### Utility classes

`class` takes Tailwind-style utilities as well as your own `<class>` names. Each utility becomes a plain attribute at build time, so they cost nothing at run time:

```html
<box class="p-5 gap-2 rounded-2xl bg-surface border border-line shadow-card hover:bg-surface-2 hover:lift-2">
    <text class="text-xs font-semibold text-muted">CPU</text>
    <text class="text-2xl font-bold text-text">{{ fixed(system.cpu, 0) }}%</text>
</box>
```

Padding and margin (`p-4`, `mt-2`), sizes (`w-64`, `h-full`), rows, columns and the twelve-column grid, places, colors, borders, corners, shadows and text: [Layout, grid and classes](layout-grid.md) has all of them in tables, with live examples. A step is 4 pixels, `[13]` is 13.

Before a class goes when it counts: `hover:`, `press:`, `focus:`, `disabled:`, `dark:`, `light:`, or from which window width on, `sm:` to `2xl:`, `max-md:` and `landscape:`. Write the phone's layout first: `class="flex-col gap-3 md:flex-row md:gap-6"`.

Colors, gradients and shadows are your tokens (`bg-danger` is `$danger`), so utilities follow your theme and the kit's.

- **Precedence:** an element's own attributes beat its utilities, which beat its named classes. `class="card pt-0"` keeps the card's other padding.
- **Classes from utilities:** `<class name="card" apply="p-5 rounded-2xl bg-surface" radius="18"/>`. The class's own attributes beat its `apply`.
- **Dynamic classes**, as in Vue: `:class="{ 'bg-accent': on, 'bg-danger': failed }"` compiles to `:bg="failed ? $danger : on ? $accent : <the static bg>"`. Colors, `border`, corners, padding and gaps can change this way. For the rest, switch between two elements with `v-if` and `v-else`.
- **Breakpoints** change layout: direction, sizes, padding, margin, gap, wrap, justify, align and visibility. Each breakpoint compiles to its own constant layout, picked by one comparison with the window width.
- **Checked at build time.** A typo suggests the right name (`unknown value 'xxl'; did you mean 'rounded-xl'?`), and two utilities setting the same thing (`rounded rounded-lg`) are an error.

### Expressions

Expressions are compiled to Rust and type-checked at build time:

| | |
| --- | --- |
| Values | `12`, `0.5`, `'text'`, `true`, `#22c55e`, `$token`, `transparent` |
| Names | `store.field`, `store.getter`, `store.list.len`, `item.field`, `i`, a prop |
| Logic | `a && b`, `a \|\| b`, `!a`, `a ? b : c` (also `and`, `or`, `not`) |
| Compare | `==`, `!=`, `>`, `>=`, `<`, `<=` |
| Math | `+`, `-`, `*`, `/`, `%`; `+` also joins text: `'CPU ' + n` |
| Cases | `match state { 'R' \| 'D': $ok, 'Z': $danger, _: $faint }` (the `_` arm is required, and last) |
| Format | `bytes(n)` → `1.5 KB`, `thousands(n)` → `1,234`, `duration(secs)` → `3h 2m`, `fixed(n, 1)` → `12.3`, `clock12('14:30')` → `2:30 PM`, `format_date(page.due, 'D MMM YYYY')` → `9 Mar 2026` ([masks](helpers.md#dates)) |
| Numbers | `percent(part, whole)`, `round`, `floor`, `ceil`, `abs`, `min(a, b)`, `max(a, b)`, `clamp(x, lo, hi)`, `snap(x, step, from)` (the nearest step, without float noise: `0.7`, not `0.70000005`) |
| Lists | `list.len`, `count(list, 'done')`, `find(list, 'id', value, 'name')`, `join(list, 'done', 'name')`, `sum(list, 'price')`, `cell(row, 'price')`: [all about them](reference.md#lists-in-expressions) |
| Letters | `letter(text, n)`: the character at place `n`, from 0; `replace(text, '/', ' to ')`; `mask(text)`: a dot for each; `masked(text, 'phone')`: in an [input mask](components/input.md#masks) |
| Lines | `lines(text)`: how many; `line(text, n)`: one, from 0; `file_name(text)`: the last part of a path, of several with commas |
| Colors | `$token/20` (a fifth of its opacity), `alpha(color, 0.5)`, `mix(a, b, t)`, `light-dark(#fff, #000)` |
| Theme | `is_dark()` |
| Words | `word('cancel')`: what the kit says by itself, in [the app's language](theming.md#the-kits-words). `part('a\|b', 1)`: a part of a list |

Keep raw numbers in stores and format them in the template. Then Rust only copies plain facts, comparing numbers costs nothing, and text is formatted only when its value changed.

### Stores are Rust

```rust
#[derive(ruvi::Store)]
pub struct Notes {
    pub query: String,              // state: any pub field
    pub total: usize,
    #[ruvi(max = 500)]               // how many rows the UI has room for (default 100)
    pub all: Vec<Row>,              // a list, for v-for
    #[ruvi(default = "Ready")]       // a starting value
    pub status: String,
    cache: Vec<Note>,               // private: not visible to the template
}

#[derive(ruvi::Item)]
pub struct Row {
    pub title: String,
    pub selected: bool,
}

impl Notes {
    pub fn init(&mut self) -> Result<(), Error> { /* runs once, before the window opens */ }
    pub fn searching(&self) -> bool { !self.query.is_empty() }   // a getter
    pub fn open(&mut self, index: usize) -> Result<(), Error> { /* an action */ }
    pub fn on_error(&mut self, error: String) { self.status = error; }
}
```

- **Names.** The store's name in templates is the struct's name in snake_case (`SystemStats` → `system_stats`), or `#[ruvi(name = "sys")]`. From Rust it is a field of `UiState`: `ui.notes.query`.
- **Fields.** `f32` and every other number type (read as `f32`), `bool`, `String` / `&'static str` / `Cow<str>`, `ruvi::Color` / `[f32; 4]`, and `Vec<Item>` where `Item` has `#[derive(ruvi::Item)]`. Items can have `&self` getters too.
- **Stores in stores.** A `pub` field can be another store: `pub player: Player` in `App` is `app.player.volume`, `v-for="s in app.player.queue"` and `@click="app.player.next"` in templates, and `self.player` in the actions of `App`. `Player` is then a part of `App`, not a store of its own. It starts first, so `App::init` finds it ready. An item can have a struct as a field in the same way, `note.author.name`; derive `ruvi::Item` for that one too.
- **Getters** are `pub fn x(&self) -> T`. ruvi reads their bodies to see which fields they use, through private helpers too, so `searching` is recomputed only when `query` changes. A getter that reads private fields is recomputed when anything in the store changes.
- **Actions** are `pub fn x(&mut self)`, and can take numbers, bools, text and colors: `@click="notes.tag(i, 'urgent', n.level + 1)"`. The name of a `v-for` index alone, as the first value, is the item that was clicked. An action may return `Result`; use `?` freely, and errors go to `pub fn on_error(&mut self, error: String)` (or are printed, if there is none). An index from a click is checked against the list first, so a click on a row that just went away does nothing.
- **Checked at build time:** a missing or private method, a getter used as an action, a field of the wrong type, an action outside `v-for` that needs an index. The error says what the store does have.
- The derives write `Clone`, `PartialEq` and `Default` for you (ruvi needs them to see changes), and `Self::ALL_MAX` for each list.

There are no setters and nothing to refresh by hand.

### Background work

Actions run on the UI thread, so a slow one freezes the window. Put slow work in a `ruvi::Background` field: `self.load.run(|| fetch())` runs it on a thread of its own, and when it is done ruvi calls the store's `pub fn on_background(&mut self)`, where `self.load.take()` gives the result. `sender()` is for work that reports more than once. For HTTP there is `ruvi-net`; [an example](devkit.md#network-requests).

### Choosing files

`ruvi::Files` opens the desktop's own dialogs. The answer comes like that of background work, and is empty if the user cancelled:

```rust
#[derive(ruvi::Store)]
pub struct Photos {
    pub photo: String,
    #[ruvi(skip)]
    chosen: ruvi::Background<Vec<std::path::PathBuf>>,
}

impl Photos {
    pub fn choose(&mut self) {
        ruvi::Files::new()
            .filter("Pictures", &["png", "jpg", "webp"])
            .open(&self.chosen);
    }
    pub fn on_background(&mut self) {
        while let Some(files) = self.chosen.take() {
            if let Some(file) = files.first() {
                self.photo = file.display().to_string();
            }
        }
    }
}
```

`open_many`, `folder` and `save` ask for the other things, and [`write`](helpers.md#saving-a-file) saves text or bytes; `title`, `start_in` and `name` set up the dialog. In a test no dialog opens: `screen.choose_files(["a.png"])` says what the next one answers.

For a form, the kit has [`<file>`](components/file.md) and [`<uploader>`](components/uploader.md).

### Dropped files

`@drop-files` on any box runs when files are dropped on it. `$event` is a `String` with a path in each line; an action written alone gets it, and `ruvi::paths` takes it apart. `@drag-files` says that files are held over the window (`$event` is true), and that they aren't any more.

`Files::open_here` and `open_many_here`, in the action of a `@click`, open a dialog whose answer goes to the `@drop-files` of the box that was clicked, or the nearest around it. So both ways end in one place:

```html
<col @drop-files="album.add" @drag-files="album.over = $event" :border="album.over ? '2 ' + $primary : '2 ' + $line">
    <btn label="Choose pictures" @click="album.choose" />
</col>
```

```rust
pub fn choose(&mut self) {
    ruvi::Files::new().filter("Pictures", &["png", "jpg"]).open_many_here();
}
pub fn add(&mut self, files: String) {
    self.photos.extend(ruvi::paths(&files).map(Photo::new));
}
```

No system says where over the window the files are. So:

- With one such box in sight, a drop anywhere in the window is for it.
- With several, it goes to the innermost one that the pointer is on when it next moves, which is right after the drop. All of them hear `@drag-files`.
- While a dialog is open, only what is in the dialog counts.

[Where files can be dropped](platforms.md#files-that-are-dropped) depends on the system, so always have a button too. In a test, `screen.drop_files("Drop pictures here", ["a.png"])` drops some, and `screen.hold_files(true)` holds them over the window.

### Gestures

`@swipe`, `@pan`, `@hold` and `@click.repeat` go on any box, and work with a finger and with the mouse:

```html
<box @swipe.horizontal="album.turn($event.direction)" />
<box @pan.down="sheet.pull($event.y, $event.end)" />
<box @hold="page.menu = true" />
<btn icon="add" aria-label="More" @click.repeat="page.count += 1" />
```

<div class="demo" data-demo="gestures-basic" data-title="Swipe, pan and hold" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/gestures-basic.rui">
<div class="demo-stage" style="height:350px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub at: i32,
    pub pulled: f32,
    pub count: i32,
    pub said: String,
}

impl Page {
    pub fn turn(&mut self, by: i32) {
        self.at = (self.at + by).clamp(0, 3);
    }
    pub fn pull(&mut self, x: f32, end: bool) {
        self.pulled = if end { 0.0 } else { x.clamp(-80.0, 80.0) };
    }
    pub fn swiped(&mut self, way: &str) {
        self.turn(if way == "left" { 1 } else { -1 });
    }
}
</rscript>

<template title="Swipe, pan and hold" height="350">
    <col class="p-6 gap-4">
        <box class="h-28 w-full rounded-xl bg-surface border border-line items-center justify-center overflow-hidden cursor-grab"
             @pan.horizontal="page.pull($event.x, $event.end)" @swipe.horizontal="page.swiped($event.direction)">
            <col class="items-center gap-1" :translate-x="page.pulled">
                <text class="h2">Page {{ page.at + 1 }} of 4</text>
                <text class="text-sm text-muted">Swipe to the left or the right</text>
            </col>
        </box>
        <row class="gap-2 justify-center">
            <btn outline dense icon="chevron-left" aria-label="Back" :disable="page.at == 0" @click="page.turn(-1)" />
            <btn outline dense icon="chevron-right" aria-label="Next" :disable="page.at == 3" @click="page.turn(1)" />
        </row>
        <row class="gap-3 items-center flex-wrap">
            <btn label="Keep me pressed" @click.repeat="page.count += 1" />
            <text class="body">{{ page.count }}</text>
            <btn outline label="Hold to clear" @click="page.said = 'Hold it a little longer'" @hold="page.count = 0; page.said = 'Cleared'" />
            <text class="text-sm text-muted">{{ page.said }}</text>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Swipe, pan and hold" height="350">
    <col class="p-6 gap-4">
        <box class="h-28 w-full rounded-xl bg-surface border border-line items-center justify-center overflow-hidden cursor-grab"
             @pan.horizontal="page.pull($event.x, $event.end)" @swipe.horizontal="page.swiped($event.direction)">
            <col class="items-center gap-1" :translate-x="page.pulled">
                <text class="h2">Page {{ page.at + 1 }} of 4</text>
                <text class="text-sm text-muted">Swipe to the left or the right</text>
            </col>
        </box>
        <row class="gap-2 justify-center">
            <btn outline dense icon="chevron-left" aria-label="Back" :disable="page.at == 0" @click="page.turn(-1)" />
            <btn outline dense icon="chevron-right" aria-label="Next" :disable="page.at == 3" @click="page.turn(1)" />
        </row>
        <row class="gap-3 items-center flex-wrap">
            <btn label="Keep me pressed" @click.repeat="page.count += 1" />
            <text class="body">{{ page.count }}</text>
            <btn outline label="Hold to clear" @click="page.said = 'Hold it a little longer'" @hold="page.count = 0; page.said = 'Cleared'" />
            <text class="text-sm text-muted">{{ page.said }}</text>
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub at: i32,
    pub pulled: f32,
    pub count: i32,
    pub said: String,
}

impl Page {
    pub fn turn(&mut self, by: i32) {
        self.at = (self.at + by).clamp(0, 3);
    }
    pub fn pull(&mut self, x: f32, end: bool) {
        self.pulled = if end { 0.0 } else { x.clamp(-80.0, 80.0) };
    }
    pub fn swiped(&mut self, way: &str) {
        self.turn(if way == "left" { 1 } else { -1 });
    }
}
```

</div>

</div>

The first few pixels decide what a press becomes, and it stays that until it is let go:

- The innermost box with a gesture for that way gets it. Then nothing is clicked.
- A finger scrolls instead when the way is one that the gesture doesn't name. So a row in a list takes `@pan.horizontal`, and the list still scrolls up and down.
- A `<scroll>` inside the box goes first, as long as it can go further that way. At its top, `@pan.down` around it begins.
- A gesture inside a `<scroll>` goes before scrolling. With `.edge` it waits until that is at its end: `@pan.down.edge` in a list begins only at the list's top.
- `@drag`, and selecting text in a field with the mouse, go before any gesture.

`@pan` counts from where it was told apart from a click, so what follows it doesn't jump. What moves in the element goes along at once, also if it has a `transition`; that eases it back when it is let go. It always gets an `$event.end`, also when the system takes the finger away.

A gesture can't be seen, and not everyone can make it. Whatever one does needs a button, a menu or a key too. In a test, `screen.swipe(from, to)` is a finger and `screen.drag_at(from, to)` the mouse; `screen.hold(from, to)`, `screen.wait(0.6)` and `screen.let_go()` do it slowly.

### Files and components

#### Imports

As in a Vue file, imports go at the top of the `<rscript>`, and take the components you name:

```html
<rscript>
import { btn, checkbox } from "ruvi:kit";
import todo-item from "components/todo-item.rui";
import { todos-page, about-page } from "pages";
import "theme.rui";
import "@/stores/todos.rs";
</rscript>
```

- From `ruvi:kit`, only the components you name are loaded, with what they use.
- From a folder, `{ todos-page }` is the file `todos-page.rui` in it. From a `.rui` file that holds several, it is a `<component>` of it.
- Without names, everything in the file: its tokens, classes, components and stores.
- A `.rs` file is a store, shared by every file that imports it, like `<rscript src="...">`.
- `@/` is the project's root, its `ui/` folder, so the path is the same from every file: `@/components/todo-item.rui`. What isn't in `ui/` is looked for in the project's own folder.
- A component keeps its own name: `import card from "big-card.rui"` is an error. `TodoItem` is another way to write `todo-item`.
- `<import src="..." />` outside the `<rscript>` does the same for a whole file.

Each file is read once, however many files import it, so a file can import what it uses. What one file imports can be used in all of them. Other paths are relative to the importing file.

#### Components

A file with a `<template>` is a component named after the file, like a Vue single-file component. Its `<rscript>` declares what it takes and sends, like `defineProps` and `defineEmits`, and can give it state of its own. `components/confirm-button.rui`:

```html
<rscript>
import "../theme.rui";
import action-button from "action-button.rui";

/// What the parent passes in, like Vue's `defineProps`.
#[derive(ruvi::Props)]
pub struct Props {
    pub label: String,
    #[ruvi(default = "Sure?")]
    pub ask: String,
}

/// What it tells the parent, like Vue's `defineEmits`.
#[derive(ruvi::Emits)]
pub enum Emits {
    Confirmed,
}

/// Its own state: each <confirm-button> has one.
#[derive(ruvi::Store)]
pub struct ConfirmButton {
    pub asking: bool,
}
</rscript>

<template>
    <row class="w-fit gap-2">
        <action-button v-if="!asking" :label="label" @click="asking = true" />
        <action-button v-if="asking" :label="ask" @click="asking = false; $emit('confirmed')" />
        <action-button v-if="asking" label="No" @click="asking = false" />
    </row>
</template>
```

```html
<rscript>
import confirm-button from "components/confirm-button.rui";
</rscript>
...
<confirm-button label="Reset" @confirmed="counter.reset" v-if="counter.count != 0" />
```

- **Props.** Each field is a prop: `label` is `label="..."` or `:label="expr"` at the use site, and `{{ label }}` / `:bg="tone"` inside. `#[ruvi(default = ...)]` gives a default; a `bool` prop defaults to `false` and can be written bare (`<btn flat/>`); any other prop without a default must be given. Values written as text are checked against the field's type at build time: `size="big"` for an `f32` is an error, and so is `:size="user.name"`. Text, numbers, colors, and flags like `selected` or `loading` can follow state (`:color="note.hot ? $negative : $primary"`). Props that decide a component's shape (`size`, `dense`, `flat`, `align`) are settled when the app is built, so they cost nothing at run time; binding one to state is a build error that names the prop.
- **Events.** Each variant of the `Emits` enum is an event, in kebab case (`ValueChanged` is `@value-changed`). `$emit('confirmed')` sends it; the use site handles it like `@click`. An event the component doesn't declare is an error at the use site.
- **Events with a value.** Give the variant a type, `Picked(i32)`, and send it with `$emit('picked', id)`. As in Vue, the handler reads it as `$event` (`@picked="page.at = $event"`), and a method written alone gets it: `@picked="page.pick"` calls `fn pick(&mut self, id: i32)`. In `v-for`, the index comes first: `@picked="page.pick(i, $event)"`. The value is a number, `bool`, `String`, `ruvi::Color` or a list's item: `Opened(Todo)`, sent with `$emit('opened', todo)`, has its fields in `$event.name` and goes to `fn open(&mut self, todo: &Todo)`. `Moved(i32, i32)` carries two: `$emit('moved', from, to)`, read as `$event.0` and `$event.1`.
- **v-model.** A prop named `model` is what `v-model="store.field"` binds; setting it in the component (`model = !model`) changes the field. For more than one, name the prop: `v-model:title="store.title"` binds `title`. It works on a field of a `v-for` item too: `<checkbox v-for="t in page.todos" v-model="t.done" />`.
- **Who can change a prop.** Only a use with `v-model` lets the component change the page's data. A prop given as `:open="page.open"` is read-only: if the component sets it, the build fails there. To decide yourself what a change does, take it with `@update`: `:open="page.open" @update:open="page.asked($event)"`. A prop with a default that isn't given is the component's own: `<fold-box label="More" />` opens and closes by itself.
- **Optional props.** `pub note: Option<String>` need not be given. Inside, `v-if="note.is_some()"` tells whether it was, and `{{ note }}` is its value. Numbers, `bool` and `ruvi::Color` can be optional too.
- **Props from a component around.** `#[ruvi(from = "btn-group")]` on a prop: when it isn't given, it takes the value of the same prop of the nearest `<btn-group>` around it. So `<btn-group flat>` makes all its buttons flat, and `<btn :flat="false">` in it is not. Name several with spaces, `from = "list table"`; the nearest counts. Both props need the same type. It is what `provide` and `inject` do in Vue, worked out when the app is built. A pub field of that component's own store counts as well, so parts can follow its state.
- **Props from the parts inside.** `#[ruvi(each = "my-tab.name")]` on a `String` prop collects an attribute of each `<my-tab>` right in the component, a line for each, also of those by `v-if` and `v-for`. `line(names, 0)` is the first.
- **Colors.** A `ruvi::Color` prop written as text takes a token by its name, `color="primary"`, or `#hex`. Bound, a token has its `$`: `:color="page.hot ? $negative : $primary"`.
- **State.** A `#[derive(ruvi::Store)]` in a component is its own state, used by bare name inside (`asking`). Every use gets its own copy, also in `v-for` rows. A store in its own file (`<rscript src="..." />`) is shared by all of them instead.
- **Fallthrough.** Attributes that aren't props (`@click`, `id`, `v-if`, `class`, ...) go on the component's root element, as in Vue. A handler there runs after the component's own for the same event. Classes add up, and yours win over the component's: `<btn class="w-40" />`. When the root is an `<overlay>`, they go on what it shows.
- `Props` and `Emits` exist only for the compiler: the props are filled in at build time and cost nothing at run time.
- The older short form, `<template props="label tone=$accent" emits="confirmed">`, still works for small components.
- To keep several components in one file, use `<component name="...">` blocks, each with its own `<rscript>` or `props`.

#### Slots

`<slot/>` is where a component shows the children it was given. A named slot is one more such place, as in Vue. `components/panel.rui`:

```html
<template>
    <col class="card">
        <row v-if="$slots.header"><slot name="header" /></row>
        <slot><text>Nothing here yet.</text></slot>
        <slot name="footer" />
    </col>
</template>
```

```html
<panel>
    <template #header><text class="h2">Notes</text></template>
    <text>What isn't in a template goes in the plain slot.</text>
</panel>
```

- What is inside a `<slot>` shows when nothing was given for it.
- `$slots.header` tells whether it was given, `$slots['top-bar']` for a name with a `-`, and `$slots.default` for the plain one. It is known when the app is built, so an empty header costs nothing.
- `<template v-slot:header>` is the long way to write `<template #header>`. A `v-if` on it can't follow state, unlike in Vue: put that one on what is in it.
- Names in it mean what they mean where it is written: the page's stores, the item of the `v-for` it is in.
- A component can pass a slot on: `<panel><template #header><slot name="title" /></template></panel>`.
- A slot can hand values to the use, each a plain name: `<slot name="row" :item="it" :index="i" />` is taken with `<template #row="{ item, index }">`. One that is a field of a store or a prop can be changed there, with `v-model="value"`.
- A name the component doesn't have, the same one twice, and children for a component without a `<slot/>` are errors, at your line. (In Vue they are dropped, with a warning at most.)

### The built-in kit

`import { btn, input } from "ruvi:kit";` brings in those two and the kit's theme, and `import "ruvi:kit";` all 86 components: buttons, inputs, lists, cards, tabs, dialogs, menus and more. The [component pages](components.md) have them all with their props and examples, and `cargo run -p gallery` shows them.

`ruvi:theme` is just the theme, and `ruvi:kit/buttons` one section. Each component is a file like yours, with its props in `<rscript>`, so [its source](https://github.com/prolaxu/ruvi/blob/main/crates/ruvi-build/kit) is also an example to copy.

The theme's colors have names like `bg`, `surface`, `text`, `muted` and `primary`: [all of them](theming.md#the-kits-colors). Its classes include `h1`, `h2`, `body`, `label` and `sub` for text. Declare a token, class or component with the same name and yours replaces the kit's everywhere, inside its components too: `<style><color name="primary" value="#f472b6"/></style>` recolors every button. If something you pass to a kit component is wrong, the error points at your line.

### Setting up your look

Put it in one file that the others import, `ui/theme.rui`:

```html
<import src="ruvi:kit" />

<style>
    <theme mode="auto" />                                           <!-- dark, light, or the system's -->
    <color name="primary" value="#fb7185" light="#be123c" />        <!-- the brand, in dark and light mode -->
    <font name="sans" src="fonts/Inter-Regular.ttf" />              <!-- goes into the binary -->
    <defaults for="notify" position="bottom" timeout="3" />         <!-- for every <notify> that doesn't say -->
</style>
```

Without a `<theme>` an app is dark. A store changes the mode with `ruvi::theme::set(Mode::Light)`, and a color with `ruvi::theme::set_color("primary", color)`. In a template there are `is_dark()` and the utilities `dark:` and `light:`. [Your look](theming.md) has all of it.

### Effects are optional

A plain element with `@click` has no effects; add the ones you want, like `class="ripple press:scale-95 hover:bg-white/5 transition"`. Kit components come with theirs. To go without:

```html
<btn label="Save" no-ripple />                       <!-- one component -->
<col no-animation>...</col>                          <!-- a part of the page -->
<template title="App" no-ripple>                     <!-- the whole app -->
<template title="App" :no-animation="settings.calm"> <!-- a setting of the user's -->
```

To change how the whole kit answers a press, redeclare its class: `<class name="pressable" apply="press:scale-97 ripple transition-160" />`.

### Text input

`v-model="store.field"` makes a box a text field editing that `String`:

- Click it (or Tab to it) to focus it, then type. `autofocus` focuses it at start.
- It has a caret and a selection: click or use the arrows to move, Shift to select, double-click for a word, Ctrl+A/C/X/V (or Ctrl+Insert, Shift+Delete and Shift+Insert), Home/End, Ctrl+arrows and Ctrl+Backspace by word.
- `multiline` makes a field that wraps and takes several lines: Enter adds a line, Ctrl+Enter submits. The kit's `<textarea>` is one.
- Tab and Shift+Tab move between fields and buttons, and Esc leaves the field. A click anywhere else takes the focus away.
- Ctrl+Z undoes, a word at a time, and Ctrl+Shift+Z or Ctrl+Y redoes.
- `caret="store.caret"` keeps a `pub caret: ruvi::Sel` field at the caret, as bytes of the text. Set it to move the caret; `ruvi::edit::insert` writes at it.
- `highlight="crate::sql::colors"` on the `<text>` inside colors parts of it: a Rust function from the text to `Vec<(Range<usize>, ruvi::Color)>`, called when the text changes.
- `@keydown.enter.capture="store.enter"` comes before the field uses the key. If the method returns a `bool`, `false` hands the key on: a list of suggestions takes Enter only while it is open. Put that list in `<overlay v-if="..." position="caret">`, which follows the caret while typing goes on.
- From an action, `ruvi::focus("notes.title")` gives a field the keyboard, `ruvi::focus_all` also selects its text, and `ruvi::copy(text)` fills the clipboard.
- `@submit="store.action"` runs on Enter, and `@change` after each edit; with `debounce="300"`, once the typing stops for that many milliseconds. `@focus` and `@blur` run when the keyboard comes and goes.
- `readonly` leaves only selecting and copying, and `accept="number"` takes only what a number is written with.
- `mask="##/##"` puts what is typed in a form, like a date or a [phone number](components/input.md#masks).
- `maxlength="80"` limits the length.
- `v-model.trim` takes the spaces around the text away when the field is left or submitted.
- In a `v-for`, `v-model="todo.name"` edits that row's field. `ruvi::focus("page.todos[2].name")` goes to the third.
- Input methods for Chinese, Japanese and other languages work: what is being composed shows at the caret, and is in the store once it is finished.
- Inside the box, `focused` is a bool, for the caret and focus styles: `<box v-if="focused" .../>`.

To check what is typed, a kit field takes `rules`, and a [`<form>`](components/form.md) looks at all of them before it is sent.

From Rust, `ui.focus(Some("notes.title"))` moves the keyboard to a field, and `ui.focused_input()` tells you which field has it.

### Lists

```html
<col gap="2">
    <row v-for="(p, i) in table.procs" id="proc" :bg="p.tint" hover-bg="#ffffff0a">
        <text>{{ i + 1 }}. {{ p.name }}</text>
        <box :width="p.cpu + '%'" height="6" bg="$accent" />
    </row>
</col>
```

The template is compiled once. The runtime creates `max` copies of its boxes when the app starts; slots beyond the current items are hidden. After an event, only the rows that differ from what is shown are rewritten. In Rust the list is a plain `Vec`; `ruvi::assign` refills it in place, keeping its allocation:

```rust
ruvi::assign(&mut self.procs, rows.iter().take(Self::PROCS_MAX), |p| ProcRow { name: p.name.clone(), cpu: p.cpu });
```

- The repeated element is laid out like its siblings: put it in a `<row>` to lay items side by side.
- A click on an element with an `id` in a row reports that `id`, with the row's index.

A list's rows can have a list of their own: repeat a `Vec` field of the outer item, or any store's list. Inside, all items and indexes around can be read, and an action can take the indexes:

```html
<col v-for="(g, gi) in board.groups">
    <text>{{ g.name }} ({{ g.tasks.len }})</text>
    <row v-for="(t, ti) in g.tasks" v-if="g.open" @click="board.toggle(gi, ti)">
        <text>{{ t.title }}</text>
    </row>
</col>
```

```rust
#[derive(ruvi::Item)]
pub struct Group {
    pub name: String,
    pub open: bool,
    #[ruvi(max = 12)]
    pub tasks: Vec<Task>,
}

impl Board {
    pub fn toggle(&mut self, group: usize, task: usize) { /* ... */ }
}
```

A component with its own `<rscript>` state can be repeated by `v-for` too: each row slot gets its own copy, so `<expansion-item v-for="g in s.groups" :label="g.name">` opens one row at a time. From Rust the store is a `Vec`, one per slot: `ui.expansion_item_1[2].open`. Without a key the state stays with the slot, not the item, as in Vue, so it can't be in a `virtual` list. With `:key="g.id"` next to the `v-for` it goes with the item instead, when rows are moved, added or removed. The key is a member of the item that no other item has.

Every outer row has room for the inner list's `max` items, so keep the `max`es small (their product is at most 4,000). Lists can be 8 deep, and a nested list can't be `virtual` itself. In a virtual list it can be the cells of its rows: 64 rows have room, so up to 125 cells each. A click event's `item` for an inner row is `outer * max + inner`.

A row can have a popup: an `<overlay>` with a `v-if` on the item, like `v-if="t.menu"`, or a component with one, such as `<menu>`, `<select>`, `<tooltip>` or `<date>`. One is open at a time: the first row whose `v-if` holds.

**A list longer than `max` shows only its first `max` items.** `ruvi dev` and `Screen::check` call that an error, and every build, a release too, prints it once: `ruvi: board.cards has 120 items but shows only the first 100`. If a list has no limit of its own, make it `virtual`. If it is cut on purpose, say so on the page:

```html
<text v-if="board.cards.len > 100">{{ board.cards.len - 100 }} more</text>
```

For long lists add `virtual`, and put the list in a `<scroll>`:

```html
<scroll class="h-80">
    <row v-for="r in files.rows" virtual class="h-10 px-4 items-center">
        <text>{{ r.name }}</text>
    </row>
</scroll>
```

`<scroll sideways>` scrolls left and right (the wheel with Shift, or a touchpad). It needs no height: without one it is as tall as its content. For a table that is wider than its place, put the header and a `<scroll height="fill">` with the rows in one: the header then moves sideways with the rows, and stays when they go up and down. `examples/db-client` has one.

Only the rows on screen (64 slots) are laid out and drawn, however long the `Vec` is; `max` doesn't apply.

Rows with a fixed height, as here, cost the least. Without one each is as tall as what is in it, like the messages of a chat. ruvi learns a row's height when it first comes into view and takes the others to be like those it knows, so the scrollbar can move a little as you go; the rows on screen stay where they are.

### Placing things freely

`left` and `top` take an element out of the flow and put it where you say, and `<line>` joins two points. With what `@drag` tells, that is enough for a chart, a board or a node editor:

```html
<box class="h-80 overflow-hidden">
    <line v-for="w in graph.wires" :x1="w.x1" :y1="w.y1" :x2="w.x2" :y2="w.y2" stroke="2 $line" curve />
    <box v-for="(n, i) in graph.nodes" class="w-40 p-3 rounded-xl bg-surface" :left="n.x" :top="n.y"
         @drag="graph.slide(i, $event.dx, $event.dy)">
        <text>{{ n.name }}</text>
    </box>
</box>
```

What comes later covers what comes before it, labels too. Places in percent follow the size of the parent, so a chart drawn with them stretches with the window: `:x1="p.x + '%'"`. `examples/mission-control` has all three.

### Screen readers

People who can't see the window use it through a screen reader, like Orca. ruvi tells it what is on screen, and most of a page needs nothing for that: a box with `@click` is a button named by the text in it, a `v-model` box a text field, a `v-for` a list, and the components of `ruvi:kit` say what they are. Two things need words:

- **A button with only an icon** has no name. Put a `<tooltip>` on it, or an `aria-label`.
- **A control of your own** looks like something it doesn't say it is. Give it a `role` and its state:

```html
<box role="switch" aria-label="Dark mode" :aria-checked="page.dark" @click="page.dark = !page.dark">
```

A picture has an `alt`. [All attributes](reference.md#screen-readers). A test can check what is said: `screen.read_out()` is the page as a reader gets it, one element a line, and `screen.reader_press("Save")` presses a button by the name it is read with. The `no-label` problem that [`check()`](devkit.md#problems-it-finds) hints at is a control without a name.

### Scroll areas and images

`<scroll class="h-80">` is a column whose content scrolls inside it, with its own scrollbar. It needs a height (`h-80`, `h-[320]`, `h-full`), or a `max-h-80` (or `max-h-screen`) to be as tall as its content until that. The wheel scrolls the area under the pointer until it reaches its end, then the one around it, then the page. In a `v-for`, each row's `<scroll>` scrolls on its own, like the columns of a board.

`@scroll` tells a store how far it is, and `ruvi::scroll_to("log", f32::MAX)` goes to the end of `<scroll id="log">`. `@visible` on something in it says when that comes into view, and `sticky top-0` keeps a title at the top: see [Layout, grid and classes](layout-grid.md#knowing-about-scrolling-and-sizes).

`<img src="assets/logo.png" class="w-12 h-12 rounded-full">` shows a PNG, JPEG or WebP picture, embedded in the binary at build time. Of a GIF it shows the first frame. `:src="store.photo"` shows the file whose path is in a `String` of a store, loaded once it is on screen, on another thread: until then its place is empty. `fit="cover"` (default) fills the box and crops; `fit="contain"` shows the whole picture.

A picture that isn't on screen yet, in a dialog or on another page, is only read when it is shown, so it can come in a moment late. `<img preload ...>` reads and decodes it in the background from the start, even inside a `v-if` that is false. For pictures only your code knows, call `ruvi::preload(path)` ahead of time:

```rust
pub fn show(&mut self, i: usize) {
    self.current = self.photos[i].path.clone();
    // The next one appears without a wait.
    if let Some(next) = self.photos.get(i + 1) {
        ruvi::preload(&next.path);
    }
}
```

What is on screen is read first. Pictures from files are kept on the GPU up to 128 MB together; above that, those not shown for the longest go, and nothing more is preloaded.

**Video** is not there, neither a player nor a way to show frames that your code makes in memory: a picture is a file, embedded or read by its path, and it is kept by that path, so writing a new frame to the same file doesn't show it. A short animation of a few pictures works: give each a file of its own, `ruvi::preload` them, and change the path with `@timer`. For anything longer, open the file in the user's own player.

## Utilities

[Helpers](helpers.md) has what is more than a function: settings that stay, links, dates, waiting, files to save, and the window.

For store code:

| Helper | What it does |
| --- | --- |
| `ruvi::Query` | A search box's text, lowercased once: `q.matches(&title)`, `q.any([&*title, &*body])`. Empty matches everything. |
| `ruvi::Items` | `Vec` methods that take an index and can't panic: `edit(i, f)`, `take(i)`, `move_up(i)`, `move_down(i)`; also `push_capped(x, max)`, `push_front_capped(x, max)` (a history), and `mark(\|r\| &mut r.selected, \|r\| r.id == open)`. |
| `ruvi::assign` | Refills a list from an iterator, keeping its allocation. |
| `ruvi::clip`, `ruvi::preview` | `clip(text, 40)` cuts to 40 characters with `…`; `preview` takes the first line too. |
| `ruvi::fmt` | `bytes(1536)` → `1.5 KB`, `thousands(1234567)` → `1,234,567`, `duration(secs)` → `3h 2m`, `clock12("14:30")` → `2:30 PM`, `percent(part, whole)`. Same as the template functions. |
| `ruvi::date` | [Dates](helpers.md#dates): `Date::parse(&text)`, `format`, `add`, `diff`. |
| `ruvi::uid` | An id that nobody else has. |
| `ruvi::color` | `const RED: Color = color::hex("#ef4444")`, checked at compile time; `alpha`, `mix`, `steps`. |

For apps with their own event code (timers, keys; see below):

| Helper | What it does |
| --- | --- |
| `TextInput` | A text field's contents: typing, Backspace, Ctrl+Backspace, Ctrl+U and a length limit. |
| `Selection<K>` | The selected item, kept by key so it survives re-sorting. `step` handles ↑ ↓, `toggle` handles clicks, `retain` drops a selection whose item is gone. |
| `Sort<C>` | The sorted column and direction: `click`, `order`, `header`. |
| `KeyPress` | `is(NamedKey::Enter)`, `ctrl_char('s')`, `typed()`. |

### Apps with their own event code

Some state doesn't belong in a store: system samples, open files, a socket. For an app like that, implement [`ruvi::App`](https://github.com/prolaxu/ruvi/blob/main/crates/ruvi/src/app/mod.rs) and override only the handlers you need. The handlers change your own state; `view` copies it into the stores, writing everything every time. That is cheap, because only differences reach the screen.

```rust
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

`examples/rs-process-manager` is built this way. `ruvi::run(window, state, |ui, event, control| ...)` is the lowest level: one closure gets every [`Event`](reference.md#events).

### Before the window closes

`close` runs when the user closes the window. Save there what must not be lost, or keep the window open and ask:

```rust
fn close(&mut self, ui: &mut ui::UiState, ctl: &mut Control) {
    if ui.notes.unsaved() {
        ui.notes.asking = true;  // opens a <confirm v-model="notes.asking">
        ctl.stay_open();
    }
}
```

`ruvi::close()` in an action closes it for good: `@ok="notes.discard"` in that dialog would call it. `ruvi::exit()` ends the whole app. `examples/db-client` does this. A test closes the window with `screen.close()`, and `screen.exited()` tells whether it did.

### More windows

Each window is a `.rui` file of its own, compiled in `build.rs` and included in a module. `ruvi::open_window` opens one from an action, with its state and an `App` (or `()`), as `ruvi::launch` does for the first:

```rust
pub mod settings {
    ruvi::include_ui!("settings");
}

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

Windows have separate states. To tell another one something, give it a `sender()` of a `Background`, as above: what it sends arrives in `on_background`. `ruvi::close()` closes the window an action is in, `ruvi::exit()` ends the app, and the app also ends with its last window. `ruvi dev` shows the first window only.

In a test no window opens; `screen.opened::<settings::UiState, ()>()` gives a `Screen` of the one that would have. `examples/two-windows` has all of this.

## Testing

`ruvi::testing::Screen` runs a UI without a window and drives it the way a user would, like Vue Test Utils: find what is shown by its text, click it, type, drag, then check the state and the screen.

```rust
#[cfg(test)]
mod tests {
    use ruvi::testing::Screen;

    #[test]
    fn adds_a_todo() {
        let mut s = Screen::new(super::ui::UiState::new());
        s.click("What needs doing?"); // focuses the input
        s.type_text("Write tests");
        s.press(ruvi::NamedKey::Enter);
        assert!(s.shows("Write tests"));
        s.click("Write tests");
        assert!(s.ui().todos.items[0].done);
    }
}
```

| Method | Does |
| --- | --- |
| `click(text)`, `click_nth(text, n)` | Clicks the label showing `text` (the `n`th from the top): the element under it with `@click` runs its handler. |
| `type_text(text)`, `press(NamedKey)` | Types into the focused text field. |
| `hold(from, to)`, `let_go()` | Drags from one point of the window to another and keeps holding, to check what that looks like. |
| `drag(label, x)` | Drags the slider labeled `label` to `x`, 0 to 1 across it. |
| `shows(text)`, `count(text)`, `texts()` | What is shown: hidden (`v-if`) and clipped labels are not. |
| `ui()`, `ui_mut()` then `update()` | The state, to check it or change it. |
| `check()` | Fails if something shown is cut off, out of reach, hard to read or overlapping, in windows of several widths. [What it finds](devkit.md#problems-it-finds). |
| `monkey(seed, steps)` | Clicks, types, drags and scrolls at random, and fails if anything breaks. |
| `read_out()`, `reader_press(name)`, `reader_set(name, value)`, `reader_step(name, up)` | What a [screen reader](#screen-readers) is told, and what it can do. |
| `choose_files(paths)` | What the next [file dialog](#choosing-files) answers. |
| `settle()` | Waits for `ruvi::Background` work and shows what it brought. |
| `resize(w, h)` | Another window size (`md:` styles start at 768). |

### Testing a component

Mount a component on a test page of its own, with the props you want to test, as Vue Test Utils' `mount(Component, { props })` does. A store on the page counts the events it sends. `tests/ui/confirm-button.rui`:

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

Compile the test pages in `build.rs` with `ruvi_build::compile_dir("tests/ui")`, and include each one in `tests/components.rs`:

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

### Testing an app with its own events

`Screen::with_app(ui::UiState::new(), MyApp::default())` also runs your `ruvi::App`: `tick()` fires its timer, `app()` reads it, and `exited()` tells whether it closed itself. `Screen` can also `hover`, turn the `wheel`, `press` keys (`press_with` for Ctrl and Shift) and read the `clipboard`. It runs the same code as a real window, so a click under an open dialog lands on the dialog's backdrop.
