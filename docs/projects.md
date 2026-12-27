# Your project

Where each part of an app goes, how to add a page, and how to put ruvi in a project you have already.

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

| To add | Write |
| --- | --- |
| A page | A file in `ui/pages/`, and a line in `ui/app.rui`: [below](#add-a-page). |
| A part that pages use | [A component](own-components.md) in `ui/components/`. |
| State that several pages share | [A store](state.md) in `ui/stores/`. |
| State that one component needs | A store in the `<rscript>` of [that component](own-components.md#state-of-its-own). |
| Colors, fonts, classes | `ui/theme.rui`: [your look](theming.md). |
| Files, network, a database | Plain Rust modules in `src/`. Stores call them as `crate::...`. `examples/notes` does so with its database. |

A small app can be a single `ui/app.rui`, with its store in `<rscript>`.

### Add a page

A page is a component that fills the window. A store says which one is open, `ui/stores/nav.rs`:

```rust
#[derive(ruvi::Store)]
pub struct Nav {
    #[ruvi(default = "todos")]
    pub page: String,
}
```

`ui/app.rui` imports the pages and shows one of them:

```html
<rscript>
import "theme.rui";
import "stores/nav.rs";
import { todos-page, about-page } from "pages";
</rscript>

<template title="My App" width="720" height="640" bg="$bg">
    <page>
        <tabs>
            <tab v-model="nav.page" name="todos" label="Todos" />
            <tab v-model="nav.page" name="about" label="About" />
        </tabs>
        <todos-page v-if="nav.page == 'todos'" />
        <about-page v-else />
    </page>
</template>
```

- `ui/pages/about-page.rui` is `<about-page>`: a file's name is its tag.
- Let the names of pages end in `-page`. A file named like one of the kit's components takes that one's place.
- Any page or button can open another: `@click="nav.page = 'about'"`.
- With more than a few pages, or for a way back, use [routes](routes.md).

### Share a store

A store in a file of its own is shared, like a Pinia store. Every page or component that uses it imports it, and all of them get the same one:

```html
<rscript>
import "@/stores/todos.rs";
</rscript>
```

`<rscript src="../stores/todos.rs" />` is another way to write that.

## Add ruvi to a project

**1.** In `Cargo.toml`:

```toml
[dependencies]
ruvi = "0.2"

[build-dependencies]
ruvi-build = "0.2"
```

`cargo add ruvi` and `cargo add --build ruvi-build` write the same.

**2.** In `build.rs`:

```rust
fn main() {
    ruvi_build::compile("ui/app.rui");
}
```

It finds and watches the files that `app.rui` imports, stores too.

**3.** In `src/main.rs`:

```rust
ruvi::main!("app");
```

That is all for an app in one file. `ruvi::main!` is short for:

```rust
mod ui {
    ruvi::include_ui!("app"); // WINDOW, UiState, your stores, colors::*, ...
}

fn main() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ()) // `()`: no event code of its own
}
```

Write it out to [handle events in Rust](app-events.md), or to put `mod ui` in `src/lib.rs`, where tests and [Android](platforms.md#one-app-for-all-of-them) can use it. An app from `ruvi new` has it there.

## Run it

| Command | What it does |
| --- | --- |
| `ruvi dev` | Opens the app again after every change, with its state, beside a window with an inspector, live state, problems and requests: [dev kit](devkit.md). |
| `cargo run` | Just runs it. |
| `ruvi check` | Looks the first page over for problems, without a window. With files, `ruvi check ui/app.rui`, it only checks those. |
| `cargo test` | [Tests](testing.md) it, without a window. |
| `cargo build --release` | Builds it to [give to others](shipping.md). |

In a checkout of ruvi's repository there are examples to run. There, `ruvi` is `cargo run -p ruvi-cli --`:

```sh
cargo run -p counter
cargo run -p notes
cargo run -p rs-process-manager
cargo run -p ruvi-cli -- dev -p counter
```

### Draw it to a file

`RUVI_SNAPSHOT=out.png cargo run` draws one frame to a PNG file and exits, without opening a window. These variables set it up:

| Variable | What it does |
| --- | --- |
| `RUVI_WINDOW_SIZE=800x600` | The size. It also counts for a real window. |
| `RUVI_SNAPSHOT_SCROLL=600` | Scrolls the page first. |
| `RUVI_SNAPSHOT_AREA=300` | Scrolls every `<scroll>` first. |
| `RUVI_SNAPSHOT_CURSOR=x,y` | Puts the pointer there, to see what hovering does. |
| `RUVI_SNAPSHOT_THEME=light` | Light or `dark`, whatever the app is set to. |
| `RUVI_SNAPSHOT_SCALE=2` | Draws it sharper. |

In a test, `screen.screenshot(&ui::WINDOW, "menu.png")` saves what is on screen after your clicks.

`RUVI_REDUCED_MOTION=1` turns animations off, in a window too.
