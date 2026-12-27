# Architecture

How ruvi works inside, for people changing it. For how to use it, see the [guide](guide.md).

## The idea

```text
app.rui ──(build.rs: ruvi-build)──▶ $OUT_DIR/ruvi/app.rs ──(rustc)──▶ binary ──(ruvi runtime)──▶ window
```

All the work that can be done before the app runs is done by the compiler, `ruvi-build`. The template becomes Rust: one function per element with its sizes baked in, flat arrays of boxes and labels, and a `UiState` struct that compares the state with what is shown. The runtime, `ruvi`, only lays out, animates and draws; it never reads a `.rui` file.

So a new feature usually means:

- the compiler learns the syntax, checks it and generates code for it;
- the runtime gets the smallest helper the generated code needs.

## Crates

| Crate | Job |
| --- | --- |
| `crates/ruvi-build` | The compiler. `compile("ui/app.rui")` from `build.rs`. |
| `crates/ruvi` | The runtime: window, event loop, layout helpers, animation, drawing. |
| `crates/ruvi-tests` | Behavior tests of the two together: a `.rui` page per feature in `ui/`, driven in `tests/`. |
| `crates/ruvi-cli` | The `ruvi` command: `new` (an app from `template/`), `dev` (hot reload that keeps the state, and the tools window: [dev kit](devkit.md)), `check` (errors for editors and CI), `android` and `ios`. |
| `crates/ruvi-net` | HTTP requests for apps, optional. |
| `crates/ruvi-macros` | `#[derive(ruvi::Store)]` / `#[derive(ruvi::Item)]`: `Clone`, `PartialEq`, `Default`, field defaults and `FIELD_MAX` constants. |
| `editors/vscode-ruvi` | The editor extension. `schema.js` lists elements and attributes; keep it in step with the compiler. |

## The compiler (`crates/ruvi-build/src`)

`lib.rs` runs the steps: read and check the file into a `model::Ui`, then generate Rust from it.

### Reading: `parse/`

| Module | What it does |
| --- | --- |
| `names` | The words of the language: attributes, tags, reserved names, defaults and limits. |
| `context` | `Ctx`, what is known so far while reading, and errors at the right line. |
| `prepare` | Turns `.rui` text into XML `roxmltree` can read (Vue shorthands like `:attr` and `@click`, `{{ }}` text) and loads imported files, including the built-in `ruvi:` modules. |
| `document` | The top-level sections: `<template>`, `<rscript>`, `<style>` and tokens. It links each `<rscript>` to its component and takes the component's `Props` / `Emits` (blanked from the compiled Rust). |
| `stores` | Stores from `<rscript>` structs (read with `syn` in `rust.rs`): fields, lists, getters, actions. A component's own store gets one copy per use, or per list row. |
| `component` | Components are expanded at each use site, with their props, slots, events and fallthrough attributes. |
| `element` | The layout tree: `row`, `col`, `box`, `text`, `icon`, `img`, `scroll`, `v-if` chains, sizes and interaction. |
| `list` | `v-for`: the row template, its slots, virtual lists, lists in another list's rows, and `v-by`, rows in the order of another list. |
| `overlay`, `input`, `action` | `<overlay>`, `v-model` text fields, and event handlers. |
| `resolve` | Names in expressions: store fields, getters, list items, indexes. |
| `attrs` | Attributes and classes: reading, checking, utilities (via `utility.rs`) and values. |

Other modules: `expr.rs` parses expressions, `utility.rs` expands Tailwind-style classes into attributes, `icons.rs` maps icon names to characters, `svg.rs` reads an app's own icons as outlines, which `region.rs` joins and `subset.rs` adds to the cut icon font, `kit.rs` holds the built-in `ruvi:` modules (`kit/<section>/<component>.rui`, and `kit/<section>.rui`, which imports a section's components).

Every element gets a range in two flat arrays: boxes (`GenBox`) and text labels (`GenText`). A list reserves all its row slots up front: slot 0 is parsed, and the rest are copies.

### Writing: `codegen/`

| Module | What it generates |
| --- | --- |
| `consts` | `WINDOW`, color tokens, box and label ids, the `<rscript>` code. |
| `arrays` | `initial_boxes()` / `initial_texts()` (list slots copied from the first), and `META`, which tells the runtime ids, interaction, lists, overlays, images and scroll areas. |
| `layout` | `n{k}` (lay out at the origin, return the size) and `w{k}` (the width wanted in a row) for every element, with `md:` variants. |
| `state` | `UiState`: the stores, `ruvi_prev` (what is shown), `sync()` (compare by change slot), `ruvi_apply` and `ruvi_fill_{list}` (write changed values into boxes and labels). |
| `events` | Text fields and keys, `@click` / `@drag` dispatch, and what handler steps run. |
| `view` | The rest of `ruvi::View`: virtual list windows, image sources. |
| `expr` | Rust for expressions, in layout code (`v.store.x`, `[cx.slot]`) or in methods (`self.store.x`, `it`). |

Change tracking works on **slots**: one per store field, one per list, one per store whose getters read private fields, and one for focus. `sync()` compares each slot with `ruvi_prev`, then only the bindings that read a changed slot are recomputed. A layout follows only if a changed slot takes part in it (`layout_slots`: texts, lists, and every expression layout code reads, which `Gen::code` records); colors, borders and corners just repaint. Expressions are simplified as they are parsed (`Expr::simplify`), so what a component's fixed props decide never reaches the generated code. A nested list and a component's per-row store use their list's slot.

## The runtime (`crates/ruvi/src`)

```text
winit events ──▶ app/window ──▶ engine ──▶ Frame ──▶ render ──▶ GPU
tests ─────────▶ testing::Screen ──▲
```

The engine has no window, GPU, fonts or clipboard of its own: it gets text measuring and the clipboard through two small traits, and the time as an argument. The window and the tests drive the same engine, so a test's click is a user's click. Keep it that way: behavior goes in `engine/`, and `app/window.rs` only translates.

| Module | Job |
| --- | --- |
| `app/` | The public API (`run`, `launch`, `App`, `Event`, `Control`) in `mod.rs`; `view` is the `View` trait generated code implements; `window` is the real windows, each with an engine of its own; `snapshot` is `RUVI_SNAPSHOT`. |
| `engine/` | Everything between input and drawing. `hit` (what is at a point), `regions` (what scrolls and clips which boxes; hit testing and drawing both go by it), `pointer`, `touch`, `keyboard`, `roving` (arrow keys in tabs, radio groups and toolbars), `scrolling` (areas and virtual lists), `text` (caret and clipboard), `motion` (hover, press, transitions, ripples), `scroll` (one scrolling thing) and `sound` (what has to hold after any input). |
| `engine/audit.rs`, `engine/inspect.rs` | Debug builds: what is wrong with what is shown, and what is where. |
| `dev/`, `app/link.rs` | Debug builds: the table of where elements were written, saving and loading state, and the line to `ruvi dev`. |
| `aria.rs`, `engine/access.rs` | What a screen reader is told (an AccessKit tree, made from `Meta::aria` and what is interactive) and what it asks for. `app/window.rs` only passes both on. |
| `background.rs` | `ruvi::Background`: work off the UI thread. |
| `files.rs` | `ruvi::Files`: the desktop's file dialogs. |
| `saved.rs`, `links.rs`, `csv.rs` | `ruvi::Saved`, `ruvi::open_url` (which links are allowed; `app/system.rs` opens them) and `ruvi::Csv`. |
| `date.rs`, `clock.rs` | `ruvi::date`, also the calendar of `<date>`, and what time it is here. |
| `controls.rs`, `platform.rs` | The window's size and buttons, and what the app runs on. |
| `render/` | `wgpu`. `frame` is what to draw and in which order, `types` the boxes and labels, `fonts` fonts and shaped text, `image` pictures, `capture` screenshots, `drivers` which Vulkan drivers to load. |
| `meta.rs` | `Meta`: the tables codegen writes. |
| `layout.rs` | Helpers the generated layout calls: stacks, rows that wrap, lists, virtual windows, overlay placement. |
| `table.rs` | `ruvi::Column`, a list in the order of another (`v-by`), and the sorting and filtering of `<data-table>`. |
| `edit.rs`, `cluster.rs` | The caret, selection and editing keys of text fields, and what counts as one character for them. |
| `kit.rs`, `util.rs` | Helpers for app code (`assign`, `TextInput`, `Items`, formatting). |
| `testing.rs` | `Screen`: drives the engine by what is shown. `testing/stress.rs` drives it at random. |

A frame:

1. An event comes in. Its handler runs (`View::action`), then `View::sync` finds what changed.
2. If that can move something (`View::dirty`), the generated `layout` runs with the window size and writes target rectangles.
3. `motion` eases the shown boxes toward their targets, then page and area scrolling are applied. What the runtime adds (ripples, focus ring, scrollbars) is kept apart in `Frame::extras`, so box indexes never shift.
4. `render` draws the boxes, text and images. When nothing moves, the app sleeps until the next event.
5. After a layout or scrolling, `hover_after_frame` looks again at what is under a pointer that didn't move.

A window nobody can see (covered, minimized, a canvas out of view) draws no frames; only its layout keeps up, because timeouts and scrolling go by it. Shortly after the last frame, `Renderer::rest` lets the GPU library free what the frames were sent in, which it otherwise only does when the next one comes.

## Where to change things

| To add | Change |
| --- | --- |
| A kit component | A file `crates/ruvi-build/kit/<section>/<component>.rui`, a line for it in `kit/<section>.rui` and `src/kit.rs`, its page and test in `crates/ruvi-tests` (`ui/kit/<section>/`, `tests/kit/<section>.rs`; a test fails while they are missing), a page in `docs/components/` with an example in `site/live/demos/` (the website fails to build while they are missing), the gallery (`examples/gallery/ui/app.rui`). |
| A utility class | `crates/ruvi-build/src/utility.rs`, and `editors/vscode-ruvi/utility.js` for completion. |
| An attribute on elements | The attribute lists in `parse/mod.rs`, reading it in `parse/element.rs` or `parse/attrs.rs`, a field in `model.rs`, its code in `codegen/`, and `editors/vscode-ruvi/schema.js`. |
| Something in a new app | A file in `crates/ruvi-cli/template/`, and its line in `src/new.rs`. |
| A runtime feature | A small function in `crates/ruvi`, called by generated code, with the data it needs in `Meta`. |

## Where tests go

| To test | Put it in |
| --- | --- |
| Compiler output and error messages | `crates/ruvi-build/src/tests/` |
| What the UI does: clicks, keys, focus, scrolling, overlays | `crates/ruvi-tests`: a page in `ui/`, a file in `tests/` |
| What `ruvi dev` finds wrong | `crates/ruvi-tests/ui/checks.rui`, `tests/checks.rs` |
| The dev kit | `crates/ruvi-cli/tests/`: `window` (the tools, fed messages), `socket` and `state` (real apps, without a window), `check` and `command` (the program, as people and editors run it) |
| A kit component | `crates/ruvi-tests`: its page in `ui/kit/<section>/`, its test in `tests/kit/<section>.rs` (one program for the kit, `tests/components.rs`, and one for the rest, `tests/main.rs`: a new file needs a `mod` line) |
| That a page takes any input without breaking | `holds_up_under_stress` in its file in `crates/ruvi-tests/tests/`, with how an app would change its lists. `RUVI_STRESS=500 cargo test -p ruvi-tests stress` tries more seeds. |
| One function of the runtime | `#[cfg(test)]` beside it |
| An app or its components | The example's `tests/`, with component pages in `tests/ui/` (as in `examples/counter`) |

How it looks is checked with a screenshot (`RUVI_SNAPSHOT=out.png cargo run -p gallery`).

Every prop and event of a kit component must be used on its page in `crates/ruvi-tests/ui/kit/`; `every_prop_and_event_is_used` fails otherwise. Assert what it does, not only that it compiles.
