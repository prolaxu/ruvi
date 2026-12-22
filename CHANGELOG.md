# Changelog

## Unreleased

First version.

### Language

- Vue-style `.rui` files: `<template>`, `<rscript>` (Rust, inline or `src=`), `<style>`, imports and components with props, slots, events and their own state.
- Pinia-style stores in Rust: `#[derive(rui::Store)]` fields, getters and actions; `#[derive(rui::Item)]` list items.
- `v-if` / `v-else-if` / `v-else`, `v-for` (nested two deep, `virtual` for long lists), `v-model`, `@click`, `@drag`, inline handlers.
- Tailwind-style utility classes with `hover:`, `press:`, `focus:` and `md:` variants.
- Elements: `row`, `col`, `box`, `text`, `icon` (874 names), `img` (PNG, JPEG), `scroll`, `overlay`.

### Runtime

- GPU drawing with `wgpu`: rounded boxes, gradients, shadows, text, images.
- Text editing with a caret, selection, the clipboard and multi-line fields.
- Keyboard focus, eased transitions, ripples, page and area scrolling.
- Redraws only what changed; idle apps sleep.

### Kit

- 63 Quasar-style components in `rui:kit`: buttons, inputs, lists, cards, tabs, dialogs, drawers, menus, selects, sliders and more.

### Tools

- `rui-check` and `rui-new`, and a VS Code / Cursor extension.
