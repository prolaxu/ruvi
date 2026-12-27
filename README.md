# ruvi

[Website](https://prolaxu.github.io/ruvi/) | [Guide](https://prolaxu.github.io/ruvi/docs/guide.html) | [Components](https://prolaxu.github.io/ruvi/docs/components.html)

A small UI library for native apps: Linux first, and Windows, macOS, Android and iOS. If you know Vue, you know how to write it: a `.rui` file has a `<template>`, an `<rscript>` with the state in plain Rust, and a `<style>`. It is compiled to Rust at build time and drawn on the GPU with `wgpu`.

![Mission Control, one of the examples: moving charts and a heat map](site/assets/live.webp)

This is a first beta: good to try and to build tools with on Linux and Windows. See the [limits](#limits) and what each [platform](docs/platforms.md) can't do yet.

```text
app.rui  ──(build.rs: ruvi-build)──▶  generated Rust  ──(cargo build)──▶  binary
```

Nothing is parsed or interpreted at run time. The template becomes Rust: one layout function per element, with every size, padding and gap baked in as a literal, taking the window size as input so the UI reflows when you resize. Bindings become Rust expressions, type-checked by rustc against your structs.

State works like [Pinia](https://pinia.vuejs.org) stores, with no runtime cost:

- **State** is the `pub` fields of a struct with `#[derive(ruvi::Store)]`.
- **Getters** are its `&self` methods.
- **Actions** are its `&mut self` methods, called with `@click`, `@submit` and `@change`.

After each event, ruvi compares the state with what is on screen and updates only the boxes and labels bound to what changed.

## Start an app

```sh
cargo install ruvi-cli
ruvi new my-app
cd my-app
ruvi dev
```

`ruvi dev` opens the app, and opens it again as it was after every change you save. There is one command for everything:

| Command | What it does |
| --- | --- |
| `ruvi new my-app` | Makes an app. |
| `ruvi dev` | Runs it with hot reload, beside a window with an inspector, live state and problems. New on Windows, and not tried on a real one yet. |
| `ruvi check` | Looks for mistakes, without opening a window. Give it `.rui` files to check only those. |
| `ruvi android --run` | Makes an `.apk` and starts it on the phone that is connected. |
| `ruvi ios --run` | Makes an app for the iOS simulator and starts it, on a Mac. |

From a checkout of this repository, `cargo run -p ruvi-cli -- new ~/code/my-app` makes an app that uses that checkout. Coming from 0.1? See [what to change](CHANGELOG.md).

You get a working todo app with two pages, tests, and a folder for each kind of file:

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

A store is plain Rust. `ui/stores/todos.rs`, shortened:

```rust
#[derive(ruvi::Store)]
pub struct Todos {
    pub draft: String,
    pub items: Vec<Todo>,
}

impl Todos {
    // Getters: `&self` methods a page can show.
    pub fn left(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }

    // Actions: `&mut self` methods a page calls with @click, @submit, ...
    pub fn toggle(&mut self, index: usize) {
        self.items.edit(index, |t| t.done = !t.done);
    }
}
```

A page uses it by name. `ui/pages/todos-page.rui`, shortened:

```html
<rscript>
import "../theme.rui";
import "../stores/todos.rs";
import todo-item from "../components/todo-item.rui";
</rscript>

<template>
    <card>
        <card-section title="Todos" :caption="todos.left + ' left of ' + todos.items.len">
            <input v-model="todos.draft" placeholder="What needs doing?" @submit="todos.add" autofocus />
            <todo-item v-for="(todo, i) in todos.items" :text="todo.text" :done="todo.done"
                       @toggle="todos.toggle(i)" />
        </card-section>
    </card>
</template>
```

A small app can be one file: `<rscript>` holds a store just as well.

A mistake fails the build, at the line in the `.rui` file:

```text
error: ui/components/todo-item.rui:23:9: bg: undefined color token '$accnt' in '{todo.done ? $accnt : transparent}'
error: ui/pages/todos-page.rui:15:21: @click: Todos has no method 'ad'; its actions are: add, clear_done, toggle
```

Rust in `<rscript>` is compiled by rustc as it is. Inline code is copied to `target/` with its lines where they are in the `.rui` file, so rustc's line numbers match yours.

The runtime handles interaction for you:

- hover and press states with eased transitions
- a springy press, and click ripples
- animated state changes
- keyboard focus with a focus ring (Tab / Shift+Tab, Enter / Space)
- a pointer cursor over clickable elements
- smooth page scrolling when content is taller than the window

Run the examples:

```sh
cargo run -p gallery
cargo run -p notes
cargo run -p rs-process-manager
cargo run -p counter
```

## Efficient by default

These defaults apply to every ruvi app, with no setup:

- **Drawing:** a frame is drawn only when something changed or is animating. An idle app sleeps until the next input or timer, and transitions stop as soon as further change would not be visible.
- **GPU memory:** wgpu is asked for small memory blocks (`MemoryHints::MemoryUsage`). The default reserves large blocks, which cost over 100 MB of driver memory in a small UI.
- **Drivers:** Vulkan is tried first, and OpenGL is loaded only if Vulkan fails. The Vulkan loader is limited to drivers for the GPUs in the machine (from `/sys/class/drm`), so unused Mesa drivers and LLVM aren't loaded. It is left alone if you set any `VK_LOADER_*`, `VK_DRIVER_FILES` or `VK_ICD_FILENAMES` variable yourself.
- **Fonts:** the system font list is indexed, but a font file is read only when text first uses it. No thread pool is started for it.
- **Text and lists:** text is shaped once per distinct string and size, then cached. Hidden list slots and off-screen boxes and text are skipped when drawing.
- **Boxes:** the even middle of a big box, which is most of a window, is filled by a shader that works out nothing. Only its edges, corners and shadow are worked out per pixel, and boxes with nothing to show aren't sent to the GPU.
- **Unchanged text:** a frame with the same text as the one before, as in most animations, doesn't write it to the GPU again.
- **State:** after an event, only bindings whose inputs changed are recomputed, through getters too. If nothing changed, nothing is laid out or drawn; if only colors, borders or corners did, the page is redrawn without a layout.
- **Generated code:** plain Rust functions with every fixed value worked out at build time. Labels are rewritten in place and a layout shares one buffer, so updates hardly touch the heap.

Measured with version 0.2.0 on an Intel UHD 770 without a window (`RUVI_BENCH`), release builds: the counter takes 36 MB and the gallery, with every component the kit had, 41 MB. About 15 MB of that is memory of the Vulkan driver, 9 MB the program itself, and less than 1 MB what ruvi keeps on the heap for the counter. Laying out the 359 boxes of the gallery takes 0.17 ms. A whole frame of the gallery, 1100 by 1700 pixels, takes about 0.5 ms there and 17 ms on a Galaxy A13, a cheap phone; one of the counter takes 0.4 ms and 7.5 ms.

With an NVIDIA GPU, the process manager example uses about 100 MB of memory, mostly the NVIDIA driver, and 6 threads. It refreshes its full process table every second. Per tick, the UI work (copying into stores, diffing, layout) takes about 0.2 ms; reading `/proc` takes about 8 ms; total CPU is 1–4% of one core, mostly drawing.

## Documentation

- [Getting started](docs/start.md), and [your first app](docs/tutorial.md) in four steps.
- [Showcase](https://prolaxu.github.io/ruvi/docs/showcase.html): six whole screens that run in the browser, with their source.
- [Guide](docs/guide.md): what you want to do, and the page that says how: templates, state, components, lists, files, windows and tests.
- [Reference](docs/reference.md): every element, attribute, event and key.
- [Components](docs/components.md): the kit, a page with examples for each.
- [In a browser](docs/web.md): an app on a web page.
- [Dev kit](docs/devkit.md): `ruvi dev`, with hot reload, the inspector and automatic checks.
- [Shipping](docs/shipping.md): a release build, its icon and `.desktop` file, and what it needs to run.
- [Architecture](docs/architecture.md): how the compiler and runtime work, for contributors.
- [Contributing](CONTRIBUTING.md) and the [changelog](CHANGELOG.md).

## Project layout

| Path | What it is |
| --- | --- |
| `crates/ruvi-build` | The compiler: `.rui` → Rust, used from `build.rs`. `src/parse/` reads files, `src/codegen/` writes Rust, `kit/` is the built-in component kit (one file per component). |
| `crates/ruvi` | The runtime: the window and event loop (`src/app/`), layout helpers, animation, and drawing boxes (one instanced SDF shader), text (`glyphon`) and images. Also the helpers in the [docs](docs/state.md#helpers-for-stores). |
| `crates/ruvi-tests` | Behavior tests, with a page and a test for every kit component. |
| `crates/ruvi-macros` | `#[derive(ruvi::Store)]` and `#[derive(ruvi::Item)]`. |
| `crates/ruvi-cli` | The `ruvi` command. `ruvi dev` is in it, with its tools window ([dev kit](docs/devkit.md)), and `template/` is what `ruvi new` makes. |
| `crates/ruvi-net` | HTTP requests for apps, optional. |
| `examples/mission-control` | What ruvi can take: charts that move every frame, a 100,000-row table, a drag-and-drop board and a node editor. |
| `examples/db-client` | A database client for SQLite and MySQL: a schema tree, an SQL editor with completion, and a grid you can edit. |
| `examples/gallery` | Every kit component, a page per kind; the sidebar switches between them. |
| `examples/counter` | The smallest one: a store, getters, actions with an index, and components with their tests. |
| `examples/two-windows` | An app that opens its settings in a second window. |
| `examples/notes` | A SQLite notes app: two components sharing a store, over a database module that a command line tool also uses. |
| `examples/rs-process-manager` | A Linux process manager: live charts and a sortable, filterable process table, with event code of its own (`ruvi::App`). |
| `editors/vscode-ruvi` | The VS Code / Cursor extension. |
| `docs/` | The [guide](docs/guide.md), the [reference](docs/reference.md), the [components](docs/components.md) and the [architecture](docs/architecture.md). |

## Editor support

`editors/vscode-ruvi` is an extension for VS Code and Cursor:

- syntax highlighting, with Rust highlighting inside `<rscript>`
- errors from the compiler while you type, including errors in imported files
- completion of tags, attributes, `v-` directives, tokens, components and props, store fields, getters and actions read from your Rust, and utility classes (with what each expands to)
- go to definition across files, color pickers, an outline and snippets

```sh
python3 editors/vscode-ruvi/pack.py
cursor --install-extension editors/vscode-ruvi/ruvi-lang-0.12.0.vsix   # or: code --install-extension ...
cargo install ruvi-cli   # for live errors
```

A built extension is on each [release](https://github.com/prolaxu/ruvi/releases). `ruvi check FILE...` also works on its own, for example in CI or a pre-commit hook. It prints `file:line:col: error: message` and exits with status 1 if there are errors. Component files are checked on their own too.

## Limits

These are deliberate, for now:

- The tree is fixed at build time: `v-if` shows and hides what is written, and `v-for` repeats it. A list that isn't `virtual` shows its first `max` rows (100 unless you say otherwise) and prints a warning when it has more, and lists in each other for 4,000 together, 8 deep at most.
- A `virtual` list has no such limit, but only goes top to bottom, and can't be in another list's rows.
- `margin`, `align`, `justify` and a `<text>`'s size can't follow state (they can change with window width, through `md:` utilities). Ids are static.
- A `<text>`'s size and color don't change with window width; only its visibility does (`md:hidden`).
- Store fields are plain values, other stores, or `Vec`s of items; a `Vec` of numbers or text needs an item struct around them.
- Windows don't share stores; they send each other values.
- Made on Linux, and most tried there. What works on [Windows, macOS, Android and iOS](docs/platforms.md), and what doesn't yet.

## Develop

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE), © 2026 Laxman Adhikari. The icon font built into ruvi is Font Awesome 4.7, under the [SIL Open Font License](crates/ruvi/assets/ICONS-LICENSE.md).
