# __TITLE__

A [rui](https://prolaxu.github.io/ruvi/) app: Vue-style `.rui` files, with Rust in place of JavaScript.

```sh
cargo run     # open it
rui-dev       # open it with the dev tools, and again after every change (cargo install --git https://github.com/prolaxu/ruvi rui-dev)
rui-dev check # look the first page over for problems, without a window
cargo test    # test it, without a window
```

| Path | What goes there |
| --- | --- |
| `ui/app.rui` | The window: its header, and which page is open. |
| `ui/pages/` | One file per page. |
| `ui/components/` | Parts the pages use, one per file. The file's name is the tag. |
| `ui/stores/` | State the app shares, one Rust file per store, like Pinia. |
| `ui/theme.rui` | Colors and classes. |
| `src/lib.rs` | The app as a library, so tests can use it. Your own Rust (files, network, a database) goes in modules beside it, and stores call it as `crate::...`. |
| `src/main.rs` | Opens the window. |
| `tests/app.rs` | Tests of the whole app. |
| `tests/components.rs` | Tests of single components, each on a page in `tests/ui/`. |

A path like `@/components/todo-item.rui` starts at `ui/`, so it is the same from every file.

To add a page, make `ui/pages/settings-page.rui`, import it in `ui/app.rui`, and add a tab and a `<settings-page v-if="nav.page == 'settings'" />` there.
