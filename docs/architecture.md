# Architecture

How rui works inside, for people changing it. For how to use it, see the [guide](guide.md).

## The idea

```text
app.rui ──(build.rs: rui-build)──▶ $OUT_DIR/rui/app.rs ──(rustc)──▶ binary ──(rui runtime)──▶ window
```

All the work that can be done before the app runs is done by the compiler, `rui-build`. The template becomes Rust: one function per element with its sizes baked in, flat arrays of boxes and labels, and a `UiState` struct that compares the state with what is shown. The runtime, `rui`, only lays out, animates and draws; it never reads a `.rui` file.

So a new feature usually means:

- the compiler learns the syntax, checks it and generates code for it;
- the runtime gets the smallest helper the generated code needs.

## Crates

| Crate | Job |
| --- | --- |
| `crates/rui-build` | The compiler. `compile("ui/app.rui")` from `build.rs`. Also `rui-check` (errors for editors and CI) and `rui-new` (a new app). |
| `crates/rui` | The runtime: window, event loop, layout helpers, animation, drawing. |
| `crates/rui-macros` | `#[derive(rui::Store)]` / `#[derive(rui::Item)]`: `Clone`, `PartialEq`, `Default`, field defaults and `FIELD_MAX` constants. |
| `editors/vscode-rui` | The editor extension. `schema.js` lists elements and attributes; keep it in step with the compiler. |

## The compiler (`crates/rui-build/src`)

`lib.rs` runs the steps: read and check the file into a `model::Ui`, then generate Rust from it.

### Reading: `parse/`

| Module | What it does |
| --- | --- |
| `prepare` | Turns `.rui` text into XML `roxmltree` can read (Vue shorthands like `:attr` and `@click`, `{{ }}` text) and loads imported files, including the built-in `rui:` modules. |
| `document` | The top-level sections: `<template>`, `<rscript>`, `<style>` and tokens. It links each `<rscript>` to its component and takes the component's `Props` / `Emits` (blanked from the compiled Rust). |
| `stores` | Stores from `<rscript>` structs (read with `syn` in `rust.rs`): fields, lists, getters, actions. A component's own store gets one copy per use, or per list row. |
| `component` | Components are expanded at each use site, with their props, slots, events and fallthrough attributes. |
| `element` | The layout tree: `row`, `col`, `box`, `text`, `icon`, `img`, `scroll`, `v-if` chains, sizes and interaction. |
| `list` | `v-for`: the row template, its slots, virtual lists and lists in another list's rows. |
| `overlay`, `input`, `action` | `<overlay>`, `v-model` text fields, and event handlers. |
| `resolve` | Names in expressions: store fields, getters, list items, indexes. |
| `attrs` | Attributes and classes: reading, checking, utilities (via `utility.rs`) and values. |

Other modules: `expr.rs` parses expressions, `utility.rs` expands Tailwind-style classes into attributes, `icons.rs` maps icon names to characters, `kit.rs` holds the built-in `rui:` modules (`kit/*.rui`).

Every element gets a range in two flat arrays: boxes (`GenBox`) and text labels (`GenText`). A list reserves all its row slots up front: slot 0 is parsed, and the rest are copies.

### Writing: `codegen/`

| Module | What it generates |
| --- | --- |
| `consts` | `WINDOW`, color tokens, box and label ids, the `<rscript>` code. |
| `arrays` | `initial_boxes()` / `initial_texts()` (list slots copied from the first), and `META`, which tells the runtime ids, interaction, lists, overlays, images and scroll areas. |
| `layout` | `n{k}` (lay out at the origin, return the size) and `w{k}` (the width wanted in a row) for every element, with `md:` variants. |
| `state` | `UiState`: the stores, `rui_prev` (what is shown), `sync()` (compare by change slot), `rui_apply` and `rui_fill_{list}` (write changed values into boxes and labels). |
| `events` | Text fields and keys, `@click` / `@drag` dispatch, and what handler steps run. |
| `view` | The rest of `rui::View`: virtual list windows, image sources. |
| `expr` | Rust for expressions, in layout code (`v.store.x`, `[cx.slot]`) or in methods (`self.store.x`, `it`). |

Change tracking works on **slots**: one per store field, one per list, one per store whose getters read private fields, and one for focus. `sync()` compares each slot with `rui_prev`, then only the bindings that read a changed slot are recomputed. A nested list and a component's per-row store use their list's slot.

## The runtime (`crates/rui/src`)

| Module | Job |
| --- | --- |
| `app/` | `run` / `launch` and the event loop. `mod.rs` has the public API and the frame; `pointer`, `scrolling`, `text` and `keyboard` handle input. |
| `layout.rs` | Helpers the generated layout calls: stacks, rows that wrap, lists, virtual windows, overlay placement. |
| `motion.rs` | Hover and press states, eased transitions, ripples, and `Meta` (the tables codegen writes). |
| `scroll.rs` | Page and `<scroll>` area scrolling. |
| `render.rs` | `wgpu`: boxes as instanced SDF quads (`shaders/box.wgsl`), text with `glyphon`, clipping. |
| `image.rs` | PNG and JPEG decoding, textures, drawing pictures in order. |
| `edit.rs` | The caret, selection and editing keys of text fields. |
| `kit.rs`, `util.rs` | Helpers for app code (`assign`, `TextInput`, `Items`, formatting). |
| `testing.rs` | `Screen`: runs a `View` without a window for tests, hit-testing clicks as the event loop does. |

A frame:

1. An event comes in. Its handler runs (`View::action`), then `View::sync` finds what changed.
2. If anything did, the generated `layout` runs with the window size and writes target rectangles.
3. `motion` eases the shown boxes toward their targets, then page and area scrolling are applied.
4. `render` draws the boxes, text and images. When nothing moves, the app sleeps until the next event.

## Where to change things

| To add | Change |
| --- | --- |
| A kit component | `crates/rui-build/kit/<section>.rui`, `docs/components.md`, the gallery (`examples/gallery/ui/app.rui`). |
| A utility class | `crates/rui-build/src/utility.rs`, and `editors/vscode-rui/utility.js` for completion. |
| An attribute on elements | The attribute lists in `parse/mod.rs`, reading it in `parse/element.rs` or `parse/attrs.rs`, a field in `model.rs`, its code in `codegen/`, and `editors/vscode-rui/schema.js`. |
| A runtime feature | A small function in `crates/rui`, called by generated code, with the data it needs in `Meta`. |

Every change gets a test: compiler output and errors in `crates/rui-build/src/tests/`, behavior with `rui::testing::Screen` in an example's tests (a component on its own page in `tests/ui/`, as in `examples/counter`), and a look at a screenshot (`RUI_SNAPSHOT=out.ppm cargo run -p gallery`).
