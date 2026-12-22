# Changelog

## Unreleased

First version.

### Language

- Vue-style `.rui` files: `<template>`, `<rscript>` (Rust, inline or `src=`), `<style>`, imports and components with props, slots, events and their own state.
- Component files like Vue SFCs: `#[derive(rui::Props)]` and `#[derive(rui::Emits)]` in `<rscript>`, like `defineProps` / `defineEmits`, checked at build time (types, required props, unknown events).
- Events with a value, `Picked(i32)`: `$emit('picked', id)`, read as `$event` or passed to a method. `v-model:title="..."` binds the prop `title`, for components with several models.
- Pinia-style stores in Rust: `#[derive(rui::Store)]` fields, getters and actions; `#[derive(rui::Item)]` list items.
- `v-if` / `v-else-if` / `v-else`, `v-for` (nested two deep, `virtual` for long lists), `v-model`, `@click`, `@drag`, inline handlers.
- `:border`, `:radius`, and `:class` entries with `border-…` and `rounded-…` can follow state. Binding a prop that is settled at build time is an error that names the prop.
- Tailwind-style utility classes with `hover:`, `press:`, `focus:` and `md:` variants.
- Elements: `row`, `col`, `box`, `text`, `icon` (874 names), `img` (PNG, JPEG), `scroll`, `overlay`.

### Runtime

- GPU drawing with `wgpu`: rounded boxes, gradients, shadows, text, images.
- Text editing with a caret, selection, the clipboard and multi-line fields.
- Keyboard focus, eased transitions, ripples, page and area scrolling.
- Redraws only what changed; idle apps sleep.
- A change of colors, borders or corners repaints without a layout. Updates write labels in place, and a layout allocates a couple of times instead of once or more per container.
- Text off screen stays shaped through animations and scrolling, so the next change after one doesn't shape the page again.

### Kit

- 63 Quasar-style components in `rui:kit`: buttons, inputs, lists, cards, tabs, dialogs, drawers, menus, selects, sliders and more.

- One file per component, each with its own `Props` and `<template>`; import one alone with `<import src="rui:kit/buttons/btn" />`. Props are checked: `rows="many"` or a missing `v-model` is a build error.

### Testing

- `rui::testing::Screen`: drive a UI without a window by what it shows (`click("Save")`, `type_text`, `drag`, `shows`), like Vue Test Utils.
- `Screen` runs the same engine as a real window. New: `with_app`, `tick`, `hover`, `point_at`, `wheel`, `press_with`, `clipboard`.
- `rui_build::compile_dir("tests/ui")`: a test page per component, to test each one on its own.

### Tools

- `rui-check` and `rui-new` (a new app comes with a component and its tests), and a VS Code / Cursor extension.

### Fixed

- `<list>` without `bordered` or `separator` compiles.
- `notify` no longer blocks (or, at the bottom, dims) the page while it shows. For your own toasts: `<overlay passive>`.
- A `loading` button ignores clicks. For your own elements: `:disabled="..."`.
- `<btn :color>`, `<badge :color :outline>`, `<radio :color>`, `<step :color>`, `<confirm :color>`, `<card :bordered>` and `<input>` / `<select>` with a bound `:label` work with state.
- Sliders, ranges and number inputs with fractional steps show `0.7`, not `0.70000005`, and count from `min`.
- `<card-section caption>` without a title shows the caption; a `<field error>` without a message keeps its hint. `<item-label lines>`, which did nothing, is gone.
- `<card-actions>` keeps clear of a separator above it, and an active `<item>` in a list with separators has the right tint.
- A checked `<checkbox>` is its color to the edge. `<timeline-entry>`'s line reaches the next entry, and `last` leaves it out.
- `items-center` in a row of fixed height centers what is taller than it, so slider and range knobs sit on their track.
- `skeleton kind="circle"` is a circle, a `textarea`'s placeholder is on the first line, and a `banner`'s action is at its end.
- A label hidden by `v-if` or `v-for` shows again when it isn't inside a box with a background or border.
- A `select` or `menu` inside a `dialog` opens in the right place, above it, and Esc closes it first.
- Clicks in a dialog on a scrolled page reach the dialog, not the page.
- A click on a dialog's empty space no longer closes it.
- Enter no longer presses a button again after its dialog closed, and Tab skips the backdrop.
- A click's ripple no longer disturbs scroll areas, overlays and pictures while it plays; the focus ring shows in dialogs and follows scroll areas.
- `rui-check` reports a missing file as `file:line:col`.
