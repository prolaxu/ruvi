# rui for VS Code and Cursor

Language support for `.rui` files, the UI files of the rui library. A `.rui`
file reads like a Vue single-file component:

```html
<rscript>
#[derive(rui::Store)]
pub struct Notes { pub query: String, #[rui(max = 500)] pub all: Vec<Row> }
impl Notes { pub fn open(&mut self, index: usize) { /* ... */ } }
</rscript>

<import src="rui:kit" />

<template title="Notes">
    <text-input v-model="notes.query" placeholder="Search" />
    <list-row v-for="(n, i) in notes.all" @click="notes.open(i)">
        <text>{{ n.title }}</text>
    </list-row>
</template>
```

- **Highlighting**, including the Rust inside `<rscript>` (with the editor's Rust grammar), `{{ expressions }}`, `:bound` attributes, `@events` and `v-if` / `v-else-if` / `v-else` / `v-for` / `v-model`.
- **Live errors.** The compiler's own checks run while you type, through `rui-check`, and the error is underlined in place.
- **Completion from your Rust stores.** Structs with `#[derive(rui::Store)]`, inline or in `<rscript src="...rs">`, are read for:
  - `store.field`, getters (`&self` methods) and `store.list.len` in `{{ }}`, `:attr` and `v-if`, with values of the right type first
  - actions (`&mut self` methods) after `@click`, `@submit` and `@change`, with `(i)` for ones that take an index
  - `String` fields for `v-model`, lists for `v-for`, and the `v-for` alias's fields (`note.title`) inside it
- **Tailwind-style utilities** in `class="..."` and `<class apply="...">`: completion of named classes, variants (`hover:`, `press:`, `focus:`, `sm:` … `2xl:`) and utilities, including ones made from your tokens and the kit's (`bg-surface`, `text-muted`, `border-line`, `shadow-card`). After a variant, only what it takes. Each completion shows what it sets (`p-4` → `padding="16"`), and so does hovering a utility. Variant prefixes are highlighted.
- **Context-aware completion** of sections, elements, attributes (`:` for bound ones, `@` for events), component props, `$tokens`, classes and files to import.
- **Imports are followed**: tokens, stores and components (including file components, named after their file) from imported files, whether with `<import>` or `import { btn } from "rui:kit";` in an `<rscript>`, and `@/...` paths.
- **Hover docs** for elements, attributes, directives, keywords, functions, tokens, store fields, getters, actions and components.
- **Go to definition** (F12) for tokens, classes, components, imported files, and store fields, getters and actions (into the Rust).
- **Color swatches and a color picker** for every `#hex` value.
- **Outline** of imports, stores (fields, getters, actions), style, components and ids.
- **Snippets:** `app`, `sfc` (a component file), `component`, `rscript`, `style`, `template`, `for`, `if`, `ifelse`, `model`, `{{`, `row`, `col`, `box`, `text`, `button`, `progress`, `import` and `?`.

## Install

```sh
python3 pack.py
cursor --install-extension rui-lang-0.7.0.vsix   # or: code --install-extension rui-lang-0.7.0.vsix
```

Live errors need `rui-check`. The extension looks for it in these places, in order:

1. the `rui.checkPath` setting
2. `target/release` or `target/debug` in the workspace
3. `PATH`

Build or install it with either command:

```sh
cargo build --release -p rui-build --bin rui-check
cargo install --path crates/rui-build
```

## Develop

Two test scripts:

- `node test/run.js` tests the providers. It uses a stand-in for the editor API, so it needs no editor.
- `node test/grammar.js` tests the highlighting with the TextMate engine that VS Code and Cursor use. It loads that engine (and the Rust grammar) from Cursor's installation by default; pass another `node_modules` folder that contains `vscode-textmate` to use a different one.

When the format changes in `crates/rui-build/src/parse.rs` or `utility.rs`, update `schema.js` or `utility.js` to match. `rui-check` always reports the real errors.
