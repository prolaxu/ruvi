# rui

A small UI library for Linux desktop apps. If you know Vue, you know how to write it: a `.rui` file has a `<template>`, an `<rscript>` with the state in plain Rust, and a `<style>`. It is compiled to Rust at build time and drawn on the GPU with `wgpu`.

```text
app.rui  ──(build.rs: rui-build)──▶  generated Rust  ──(cargo build)──▶  binary
```

Nothing is parsed or interpreted at run time. The template becomes Rust: one layout function per element, with every size, padding and gap baked in as a literal, taking the window size as input so the UI reflows when you resize. Bindings become Rust expressions, type-checked by rustc against your structs.

State works like [Pinia](https://pinia.vuejs.org) stores, with no runtime cost:

- **State** is the `pub` fields of a struct with `#[derive(rui::Store)]`.
- **Getters** are its `&self` methods.
- **Actions** are its `&mut self` methods, called with `@click`, `@submit` and `@change`.

After each event, rui compares the state with what is on screen and updates only the boxes and labels bound to what changed.

## Start an app

```sh
cargo run -p rui-build --bin rui-new -- ~/code/my-app
cd ~/code/my-app && cargo run
```

You get a working todo app. All of it is `ui/app.rui`; `src/main.rs` is one line, `rui::main!("app");`.

```html
<rscript>
use rui::Items;

#[derive(rui::Store)]
pub struct Todos {
    pub draft: String,
    #[rui(max = 200)]
    pub items: Vec<Todo>,
}

#[derive(rui::Item)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

impl Todos {
    pub fn left(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }

    pub fn add(&mut self) {
        let text = self.draft.trim();
        if !text.is_empty() {
            self.items.push(Todo { text: text.into(), done: false });
            self.draft.clear();
        }
    }

    pub fn toggle(&mut self, index: usize) {
        self.items.edit(index, |t| t.done = !t.done);
    }
}
</rscript>

<import src="rui:kit" />

<template title="My App" width="720" height="640" bg="$bg">
    <page max="720">
        <heading title="My App" :sub="todos.left + ' left of ' + todos.items.len" />
        <card>
            <row gap="8">
                <text-input v-model="todos.draft" placeholder="What needs doing?" @submit="todos.add" autofocus />
                <button label="Add" @click="todos.add" />
            </row>
            <list-row v-for="(todo, i) in todos.items" @click="todos.toggle(i)">
                <text class="body" :color="todo.done ? $faint : $text">{{ todo.text }}</text>
            </list-row>
            <empty-state v-if="todos.items.len == 0" title="Nothing to do" />
        </card>
    </page>
</template>
```

A mistake fails the build, at the line in the `.rui` file:

```text
error: ui/app.rui:52:13: @click: Todos has no method 'ad'; its actions are: add, toggle
error: ui/app.rui:48:13: undefined color or gradient token '$surfac'
```

Rust in `<rscript>` is compiled by rustc as it is. Inline code is copied to `target/` with its lines where they are in the `.rui` file, so rustc's line numbers match yours.

The runtime handles interaction for you:

- hover and press states with eased transitions
- a springy press, and click ripples
- animated state changes
- keyboard focus with a focus ring (Tab / Shift+Tab, Enter / Space)
- a pointer cursor over clickable elements
- smooth page scrolling when content is taller than the window

### Efficient by default

These defaults apply to every rui app, with no setup:

- **Drawing:** a frame is drawn only when something changed or is animating. An idle app sleeps until the next input or timer, and transitions stop as soon as further change would not be visible.
- **GPU memory:** wgpu is asked for small memory blocks (`MemoryHints::MemoryUsage`). The default reserves large blocks, which cost over 100 MB of driver memory in a small UI.
- **Drivers:** Vulkan is tried first, and OpenGL is loaded only if Vulkan fails. The Vulkan loader is limited to drivers for the GPUs in the machine (from `/sys/class/drm`), so unused Mesa drivers and LLVM aren't loaded. It is left alone if you set any `VK_LOADER_*`, `VK_DRIVER_FILES` or `VK_ICD_FILENAMES` variable yourself.
- **Fonts:** the system font list is indexed, but a font file is read only when text first uses it. No thread pool is started for it.
- **Text and lists:** text is shaped once per distinct string and size, then cached. Hidden list slots and off-screen boxes and text are skipped when drawing.
- **State:** after an event, only bindings whose inputs changed are recomputed, through getters too. If nothing changed, nothing is laid out or drawn.

The process manager example uses about 100 MB of memory, mostly the NVIDIA driver, and 6 threads. It refreshes its full process table every second. Per tick, the UI work (copying into stores, diffing, layout) takes about 0.2 ms; reading `/proc` takes about 8 ms; total CPU is 1–4% of one core, mostly drawing.

## Layout

| Path | What it is |
| --- | --- |
| `crates/rui-build` | The compiler: `.rui` → Rust. Use it from `build.rs`. Also `rui-check` (errors, for editors and CI) and `rui-new`. |
| `crates/rui` | The runtime: opens the window, runs the generated layout, animates, and draws boxes (one instanced SDF shader) and text (`glyphon`). Also the helpers in [Utilities](#utilities). |
| `crates/rui-macros` | `#[derive(rui::Store)]` and `#[derive(rui::Item)]`. |
| `examples/counter` | A store in its own file (`<rscript src="counter.rs"/>`), one component per file, getters, actions with an index. No event code. |
| `examples/notes` | A SQLite notes app in one `.rui` file (store inline in `<rscript>`) built from `rui:kit`: search, text fields, a list, errors shown in the UI. |
| `examples/rs-process-manager` | A Linux process manager: live CPU, memory and per-core charts, a sortable and filterable process table, ending processes. Uses `rui::App` for its timer and keys. |
| `editors/vscode-rui` | The VS Code / Cursor extension. |

## Use it

`Cargo.toml`:

```toml
[dependencies]
rui = { path = "../rui/crates/rui" }

[build-dependencies]
rui-build = { path = "../rui/crates/rui-build" }
```

`build.rs` (imports and `<rscript src>` files are found and watched automatically):

```rust
fn main() {
    rui_build::compile("ui/app.rui");
}
```

`src/main.rs`:

```rust
rui::main!("app");
```

`rui::main!` is short for:

```rust
mod ui {
    rui::include_ui!("app"); // WINDOW, UiState, your stores, colors::*, ...
}

fn main() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ()) // `()`: no event code of its own
}
```

Run the examples:

```sh
cargo run -p counter
cargo run -p notes
cargo run -p rs-process-manager
```

Environment variables:

- `RUI_WINDOW_SIZE=800x600`: start at this size.
- `RUI_SNAPSHOT=out.ppm`: render one frame to a file and exit.
- `RUI_REDUCED_MOTION=1`: turn animations off.

## A `.rui` file

A file is a list of sections, like a Vue single-file component:

| Section | What it holds |
| --- | --- |
| `<rscript>` ... `</rscript>` | Rust: stores, their items, helpers, `use`s. Or `<rscript src="store.rs"/>` to keep it in its own file. |
| `<import src="..."/>` | Another `.rui` file: its tokens, classes, components and stores. `rui:kit` and `rui:theme` are built in. |
| `<style>` | `<color>`, `<gradient>` and `<shadow>` tokens, and `<class>`es (which may `apply` utilities). |
| `<template>` | The layout. In the app's main file it is the window, and takes `title`, `width`, `height`, `min-width`, `min-height`, `bg`, `resizable` and `focus-color`. In an imported file it is a component named after the file. |
| `<component name="..." props="...">` | A component, for files that hold several. |

```html
<style>
    <color name="surface" value="#1e293b" />
    <gradient name="brand" from="#4f46e5" to="#7c3aed" />
    <shadow name="card" x="0" y="10" blur="28" color="#00000066" />
    <class name="card" apply="p-6 gap-3 rounded-2xl bg-surface shadow-card hover:lift-3" />
</style>
```

### Template syntax

| Vue | rui | |
| --- | --- | --- |
| `{{ expr }}` | `{{ expr }}` | In `<text>`: `<text>{{ notes.total }} notes</text>`. |
| `:attr="expr"` | `:attr="expr"` | Binds `bg`, text `color`, `width`, `height`, and component props. |
| `@click="fn"` | `@click="store.action"` | Also `@submit` and `@change` on inputs. Inside `v-for`, `store.action(i)` passes the index. |
| `v-if` / `v-else-if` / `v-else` | same | A hidden element takes no space and no gap, draws nothing and can't be clicked. |
| `v-for="(item, i) in list"` | `v-for="(p, i) in store.list"` | The element repeats; siblings' layout applies. `i` is a number in expressions. |
| `v-model="field"` | `v-model="store.field"` | A text field editing a `String` field. |
| props | props | Used by name in expressions: `{{ title }}`, `:bg="tone"`. |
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

| Utilities | Becomes |
| --- | --- |
| `p-4`, `px-2`, `py-1`, `pt-0`, `pr-`, `pb-`, `pl-`; `m-…` | `padding`, `margin` (×4 px; `0.5` steps, `px` = 1, `[13]` = 13) |
| `gap-3` | `gap` |
| `w-64`, `w-full`, `w-fit`, `w-1/2`, `h-10`, `h-full` | `width`, `height` |
| `min-w-48`, `max-w-xl` (`xs` … `7xl`), `min-h-…` | `min-width`, `max-width`, `min-height` |
| `flex-row`, `flex-col`, `flex-wrap` | direction, `wrap` |
| `justify-between`, `items-center` | `justify`, `align` |
| `hidden`, `block` | not shown / shown |
| `rounded`, `rounded-lg`, `rounded-full`, `rounded-[10]` | `radius` |
| `bg-surface`, `bg-accent/50`, `bg-[#1e293b]`, `bg-white/5`, `bg-transparent` | `bg`: any color or gradient token; `/50` is opacity |
| `border`, `border-2`, `border-line` | `border` |
| `shadow-card`, `shadow-none` | `shadow` (a shadow token) |
| `text-sm` … `text-7xl`, `text-[13]`, `text-muted` | text `size`, `color` |
| `font-medium`, `font-bold`, … `font-black` | `weight` |
| `transition`, `duration-300` | `transition` |
| `ripple-none`, `ripple-accent/20` | `ripple` |

Variants:

| Variant | |
| --- | --- |
| `hover:bg-…`, `hover:border-…`, `hover:shadow-…`, `hover:scale-105`, `hover:lift-2` | on hover |
| `press:bg-…`, `press:scale-95` (also `active:`) | while pressed |
| `focus:bg-…` | in a `v-model` box, while it has the keyboard |
| `sm:` `md:` `lg:` `xl:` `2xl:` | from a window width of 640 / 768 / 1024 / 1280 / 1536 px on, mobile first: `class="flex-col gap-3 md:flex-row md:gap-6"` |

Colors, gradients and shadows are your tokens (`bg-danger` is `$danger`), so utilities follow your theme and the kit's.

- **Precedence:** an element's own attributes beat its utilities, which beat its named classes. `class="card pt-0"` keeps the card's other padding.
- **Classes from utilities:** `<class name="card" apply="p-5 rounded-2xl bg-surface" radius="18"/>`. The class's own attributes beat its `apply`.
- **Dynamic classes**, as in Vue: `:class="{ 'bg-accent': on, 'bg-danger': failed }"` compiles to `:bg="failed ? $danger : on ? $accent : <the static bg>"`. Only what can be bound changes this way: `bg` and text color.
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
| Format | `bytes(n)` → `1.5 KB`, `thousands(n)` → `1,234`, `duration(secs)` → `3h 2m`, `fixed(n, 1)` → `12.3` |
| Numbers | `percent(part, whole)`, `round`, `floor`, `ceil`, `abs`, `min(a, b)`, `max(a, b)`, `clamp(x, lo, hi)` |
| Colors | `alpha(color, 0.5)`, `mix(a, b, t)` |

Keep raw numbers in stores and format them in the template. Then Rust only copies plain facts, comparing numbers costs nothing, and text is formatted only when its value changed.

### Stores are Rust

```rust
#[derive(rui::Store)]
pub struct Notes {
    pub query: String,              // state: any pub field
    pub total: usize,
    #[rui(max = 500)]               // how many rows the UI has room for (default 100)
    pub all: Vec<Row>,              // a list, for v-for
    #[rui(default = "Ready")]       // a starting value
    pub status: String,
    cache: Vec<Note>,               // private: not visible to the template
}

#[derive(rui::Item)]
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

- **Names.** The store's name in templates is the struct's name in snake_case (`SystemStats` → `system_stats`), or `#[rui(name = "sys")]`. From Rust it is a field of `UiState`: `ui.notes.query`.
- **Fields.** `f32` and every other number type (read as `f32`), `bool`, `String` / `&'static str` / `Cow<str>`, `rui::Color` / `[f32; 4]`, and `Vec<Item>` where `Item` has `#[derive(rui::Item)]`. Items can have `&self` getters too.
- **Getters** are `pub fn x(&self) -> T`. rui reads their bodies to see which fields they use, through private helpers too, so `searching` is recomputed only when `query` changes. A getter that reads private fields is recomputed when anything in the store changes.
- **Actions** are `pub fn x(&mut self)`, optionally taking `index: usize` (inside `v-for`). An action may return `Result`; use `?` freely, and errors go to `pub fn on_error(&mut self, error: String)` (or are printed, if there is none). An index from a click is checked against the list first, so a click on a row that just went away does nothing.
- **Checked at build time:** a missing or private method, a getter used as an action, a field of the wrong type, an action outside `v-for` that needs an index. The error says what the store does have.
- The derives write `Clone`, `PartialEq` and `Default` for you (rui needs them to see changes), and `Self::ALL_MAX` for each list.

There are no setters and nothing to refresh by hand.

### Files and components

Each file is read once, however many files import it, so a file can import what it uses. Paths are relative to the importing file.

A file with a `<template>` is a component named after the file, as in Vue. `components/stat-card.rui`:

```html
<import src="../theme.rui" />

<template props="title tone=$accent">
    <box class="card" :bg="tone">
        <text class="label">{{ title }}</text>
        <slot />
    </box>
</template>
```

```html
<import src="components/stat-card.rui" />
...
<stat-card title="CPU"><text>{{ fixed(system.cpu, 0) }}%</text></stat-card>
<stat-card :title="system.swap_label" tone="$warn" v-if="system.has_swap" id="swap" />
```

- `props` lists the prop names. `name=value` gives a default; a prop with no default must be given. An empty default (`sub=`) makes it optional.
- A static prop (`title="CPU"`) is text, a token, a color or a number; a bound one (`:title="..."`) is an expression.
- To keep several components in one file (a library, like the kit), use `<component name="..." props="...">` blocks.

### The built-in kit

`<import src="rui:kit"/>` brings in a dark theme and these components. `rui:theme` is just the theme.

| Component | Props (`=` marks a default) |
| --- | --- |
| `page` | `max=1080`: a centered column, padded |
| `heading` | `title sub=` |
| `card`, `panel` | `width=fill`; `panel` adds a `title` |
| `labeled` | `label`: a small label above its children |
| `button`, `ghost-button` | `label width=fit`; `button` takes `tone=$accent fg=$on-accent`, `ghost-button` takes `fg=$text` |
| `chip` | `label on`: filled while `on` is true |
| `text-input` | `v-model placeholder= maxlength= width=fill`, `@submit`, `@change`, `autofocus` |
| `list-row` | `selected=false`: a hoverable row, for `v-for` |
| `stat`, `meter`, `badge`, `banner` | `label value`; `pct tone`; `text tone`; `text tone` |
| `empty-state` | `title note=` |
| `divider` | |

Its tokens are `bg`, `surface`, `surface-2`, `line`, `track`, `text`, `muted`, `faint`, `accent`, `on-accent`, `ok`, `warn` and `danger`. Its classes include `h1`, `h2`, `body`, `label` and `sub` for text. Declare a token, class or component with the same name and yours replaces the kit's everywhere, inside its components too: `<style><color name="accent" value="#f472b6"/></style>` recolors every button. If something you pass to a kit component is wrong, the error points at your line.

### Text input

`v-model="store.field"` makes a box a text field editing that `String`:

- Click it (or Tab to it) to focus it, then type. `autofocus` focuses it at start.
- It has a caret and a selection: click or use the arrows to move, Shift to select, double-click for a word, Ctrl+A/C/X/V, Home/End, Ctrl+arrows and Ctrl+Backspace by word.
- `multiline` makes a field that wraps and takes several lines: Enter adds a line, Ctrl+Enter submits. The kit's `<textarea>` is one.
- Tab and Shift+Tab move between fields and buttons, and Esc leaves the field. A click anywhere else takes the focus away.
- `@submit="store.action"` runs on Enter, and `@change` after each edit.
- `maxlength="80"` limits the length.
- Inside the box, `focused` is a bool, for the caret and focus styles: `<box v-if="focused" .../>`.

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

The template is compiled once. The runtime creates `max` copies of its boxes when the app starts; slots beyond the current items are hidden. After an event, only the rows that differ from what is shown are rewritten. In Rust the list is a plain `Vec`; `rui::assign` refills it in place, keeping its allocation:

```rust
rui::assign(&mut self.procs, rows.iter().take(Self::PROCS_MAX), |p| ProcRow { name: p.name.clone(), cpu: p.cpu });
```

- The repeated element is laid out like its siblings: put it in a `<row>` to lay items side by side.
- A click on an element with an `id` in a row reports that `id`, with the row's index.

A list's rows can have a list of their own: repeat a `Vec` field of the outer item. Inside, both items and both indexes can be read, and an action can take both indexes:

```html
<col v-for="(g, gi) in board.groups">
    <text>{{ g.name }} ({{ g.tasks.len }})</text>
    <row v-for="(t, ti) in g.tasks" v-if="g.open" @click="board.toggle(gi, ti)">
        <text>{{ t.title }}</text>
    </row>
</col>
```

```rust
#[derive(rui::Item)]
pub struct Group {
    pub name: String,
    pub open: bool,
    #[rui(max = 12)]
    pub tasks: Vec<Task>,
}

impl Board {
    pub fn toggle(&mut self, group: usize, task: usize) { /* ... */ }
}
```

A component with its own `<rscript>` state can be repeated by `v-for` too: each row slot gets its own copy, so `<expansion-item v-for="g in s.groups" :label="g.name">` opens one row at a time. From Rust the store is a `Vec`, one per slot: `ui.expansion_item_1[2].open`. The state stays with the slot, not the item (as in Vue without `:key`), so it can't be in a `virtual` list.

Every outer row has room for the inner list's `max` items, so keep both `max`es small (their product is at most 4,000). Lists go two deep; a nested list can't be `virtual`, nor inside a virtual one. A click event's `item` for an inner row is `outer * max + inner`.

For long lists add `virtual` to rows of a fixed height, and put the list in a `<scroll>`:

```html
<scroll class="h-80">
    <row v-for="r in files.rows" virtual class="h-10 px-4 items-center">
        <text>{{ r.name }}</text>
    </row>
</scroll>
```

Only the rows on screen (64 slots) are laid out and drawn, however long the `Vec` is; `max` doesn't apply.

### Scroll areas and images

`<scroll class="h-80">` is a column whose content scrolls inside it, with its own scrollbar. It needs a height (`h-80`, `h-[320]`, `h-full`). The wheel scrolls the area under the pointer until it reaches its end, then the page.

`<img src="assets/logo.png" class="w-12 h-12 rounded-full">` shows a PNG or JPEG, embedded in the binary at build time. `:src="store.photo"` shows a `rui::ImageSrc` from a store (a file path or bytes), loaded once it is on screen. `fit="cover"` (default) fills the box and crops; `fit="contain"` shows the whole picture.

## Utilities

For store code:

| Helper | What it does |
| --- | --- |
| `rui::Query` | A search box's text, lowercased once: `q.matches(&title)`, `q.any([&*title, &*body])`. Empty matches everything. |
| `rui::Items` | `Vec` methods that take an index and can't panic: `edit(i, f)`, `take(i)`, `move_up(i)`, `move_down(i)`; also `push_capped(x, max)`, `push_front_capped(x, max)` (a history), and `mark(\|r\| &mut r.selected, \|r\| r.id == open)`. |
| `rui::assign` | Refills a list from an iterator, keeping its allocation. |
| `rui::clip`, `rui::preview` | `clip(text, 40)` cuts to 40 characters with `…`; `preview` takes the first line too. |
| `rui::fmt` | `bytes(1536)` → `1.5 KB`, `thousands(1234567)` → `1,234,567`, `duration(secs)` → `3h 2m`, `percent(part, whole)`. Same as the template functions. |
| `rui::color` | `const RED: Color = color::hex("#ef4444")`, checked at compile time; `alpha`, `mix`, `steps`. |

For apps with their own event code (timers, keys; see below):

| Helper | What it does |
| --- | --- |
| `TextInput` | A text field's contents: typing, Backspace, Ctrl+Backspace, Ctrl+U and a length limit. |
| `Selection<K>` | The selected item, kept by key so it survives re-sorting. `step` handles ↑ ↓, `toggle` handles clicks, `retain` drops a selection whose item is gone. |
| `Sort<C>` | The sorted column and direction: `click`, `order`, `header`. |
| `KeyPress` | `is(NamedKey::Enter)`, `ctrl_char('s')`, `typed()`. |

### Apps with their own event code

Some state doesn't belong in a store: system samples, open files, a socket. For an app like that, implement [`rui::App`](crates/rui/src/app.rs) and override only the handlers you need. The handlers change your own state; `view` copies it into the stores, writing everything every time. That is cheap, because only differences reach the screen.

```rust
impl rui::App<ui::UiState> for Monitor {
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

fn main() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), Monitor::new())
}
```

`examples/rs-process-manager` is built this way. `rui::run(window, state, |ui, event, control| ...)` is the lowest level: one closure gets every [`Event`](#events).

## Reference

### Elements

| Element | Meaning |
| --- | --- |
| `<col>` | Stacks children top to bottom. |
| `<row>` | Stacks children left to right. Children without a width share the space left over. With `wrap="true"`, children move to a new line when they no longer fit at their `min-width`. |
| `<box>` | A column that draws itself: background, border, corner radius, shadow. A `row` or `col` also draws itself if it has `bg`, `shadow`, `border` or `id`. |
| `<text>` | Text, with `{{ expr }}` for values. It wraps when it doesn't fit, unless `whitespace-nowrap`. |
| `<icon name="search">` | An icon from the built-in set (Font Awesome 4.7, plus Material names). |
| `<img src="...">` | A PNG or JPEG picture. |
| `<scroll>` | A column with a height whose content scrolls. |
| `<overlay>` | Content on top of the page: dialogs, drawers, menus, tooltips. |
| `<slot/>` | In a component: the children it was given. |
| `<my-component>` | A component, with its props as attributes. |

Every element also takes `v-if`, `v-else-if`, `v-else` and `v-for`.

### Layout attributes

These go on `row`, `col` and `box`, or in a `<class>`. Attributes on the element override its class.

| Attribute | Values |
| --- | --- |
| `width` | `fill` (default: the available width; flexible in a row), `fit` (as wide as the content), a number, `50%`, or bound: `:width="x"`, `:width="x + '%'"`. |
| `min-width`, `max-width` | Numbers. In a wrapping row, `min-width` is where the element wraps; it never pushes content past the window edge. |
| `height` | Default: the content height. Also a number, `:height="x"`, or `fill`: a share of the parent's leftover height, and at least the content. |
| `min-height` | Number. |
| `padding`, `margin` | 1–4 numbers, as in CSS. |
| `gap` | Space between children. |
| `justify` | Main axis: `start`, `center`, `end`, `between`. |
| `align` | Cross axis: `start`, `center`, `end`. |
| `wrap` | `true` on a `<row>`. |

### Style attributes

| Attribute | Values |
| --- | --- |
| `bg` | `#hex`, `$color`, `$gradient`, `linear(#a, #b)`, `transparent`, or bound: `:bg="on ? $accent : transparent"`. |
| `border` | `width color`, like `1 #334155` or `1 $line`. |
| `radius` | Corner radius. |
| `shadow` | `x y blur color`, `$shadow`, or `none`. |
| `transition` | Milliseconds. State changes ease instead of jumping. |
| `id` | snake_case. Clicks report it, Tab can focus it, and it generates a `BOX_<ID>` index. |
| `class` | Name of a `<class>`. |

### Interaction attributes

Any of these makes a box interactive:

| Attribute | Values |
| --- | --- |
| `hover-bg`, `press-bg` | Same values as `bg`. |
| `hover-border` | A color. |
| `hover-shadow` | Same values as `shadow`. |
| `hover-scale`, `press-scale` | Like `1.02` or `0.96`. The box's contents scale with it. |
| `hover-lift` | Pixels the box rises on hover. |
| `ripple` | A color, `true`, or `none`. |
| `@click` | An action: `store.name`, or `store.name(i)` inside `v-for`. See [Stores](#stores-are-rust). |

An interactive box with an `id` or `@click` is clickable. By default it presses to 0.97 scale, ripples, shows a pointer cursor, and is reachable with Tab. Hover changes take 160 ms unless `transition` says otherwise.

### Text

`<text>` takes:

- `size`
- `color`: `#hex`, `$color`, or bound: `:color="..."`
- `weight`: `normal`, `medium`, `semibold`, `bold`, or 100–900
- `id` and `class`

A weight the font doesn't have falls back to the nearest one it does, as in CSS. Colors are sRGB: `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.

### Generated API

| From | You get |
| --- | --- |
| the main `<template>` | `ui::WINDOW` and `ui::UiState::new()` |
| a store `Notes` | a `pub notes: Notes` field on `UiState` |
| a `Vec` field `all` | `Notes::ALL_MAX` |
| `<color>` tokens | `ui::colors::NAME`, as `[f32; 4]` |
| an `id` | `ui::BOX_ID` / `ui::TEXT_ID` (outside lists) |
| `v-model` fields | `ui.focus(Some("notes.title"))`, `ui.focused_input()` |

### Events

| Event | Meaning |
| --- | --- |
| `Event::Start` | The window opened, before the first frame. Load data here, and start a timer with `control.set_tick(Some(duration))`. |
| `Event::Tick` | The timer fired. |
| `Event::Click { x, y, target, item }` | A press and release on the same element, or Enter / Space on the focused element. `target` is the `id` of the topmost box with an id; `item` is its row index when it is inside a list. |
| `Event::Hover { target, item }` | The cursor moved onto a different box with an id. |
| `Event::Key { key, text, modifiers }` | A key the runtime didn't use for focus or scrolling. |
| `Event::Resize { width, height }` | The window was resized. |

With `rui::launch`, each of these calls the `App` method of the same name. `view` is called after `start`, `tick`, `click` and `key`; `@click` actions run before `click`.

### Keyboard

| Key | Action |
| --- | --- |
| Tab / Shift+Tab | Move focus. The focus ring appears only when you use the keyboard. |
| Enter / Space | Activate the focused element. |
| Esc | Hide the focus ring. Once it is hidden, Esc goes to your app. |
| Arrows, Home / End, Ctrl+A/C/X/V | Move the caret and edit, in a text field. |
| Page Up / Page Down / Home / End | Scroll. |

## Editor support

`editors/vscode-rui` is an extension for VS Code and Cursor:

- syntax highlighting, with Rust highlighting inside `<rscript>`
- errors from the compiler while you type, including errors in imported files
- completion of tags, attributes, `v-` directives, tokens, components and props, store fields, getters and actions read from your Rust, and utility classes (with what each expands to)
- go to definition across files, color pickers, an outline and snippets

```sh
python3 editors/vscode-rui/pack.py
cursor --install-extension editors/vscode-rui/rui-lang-0.6.0.vsix   # or: code --install-extension ...
cargo build --release -p rui-build --bin rui-check                  # for live errors
```

`rui-check FILE...` also works on its own, for example in CI or a pre-commit hook. It prints `file:line:col: error: message` and exits with status 1 if there are errors. Component files are checked on their own too.

## Limits

These are deliberate, for now:

- The tree is fixed at build time. Lists vary only in length, up to their `max` (or without limit when `virtual`), and nest two deep. A component's own `<rscript>` state inside `v-for` belongs to the row slot, not the item, and its store can't hold a list.
- A `<scroll>` can't be inside another one or inside `v-for`.
- No screen reader support yet.
- `border`, `radius`, padding, gap and shadow can't be bound to state (they can change with window width, through `md:` utilities); `bg`, text `color`, sizes and `v-if` can. Ids are static.
- A `<text>`'s size and color don't change with window width; only its visibility does (`md:hidden`).
- Store fields must be plain values or `Vec`s of items; a store can't hold another store.
- Linux only (Vulkan, with an OpenGL fallback).

## Develop

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```
