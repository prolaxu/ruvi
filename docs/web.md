# In a browser

ruvi is made for native apps. It also compiles to WebAssembly and draws on a `<canvas>` with WebGL 2, which is how the examples of this documentation run. That is good for showing an app, or a part of it, on a web page. For a website, write HTML.

## Put an app on a page

Make the app a library that JavaScript can call, `src/lib.rs`:

```rust
use wasm_bindgen::prelude::*;

mod ui {
    ruvi::include_ui!("app");
}

#[wasm_bindgen]
pub fn start(canvas: web_sys::HtmlCanvasElement, font: Vec<u8>) -> Result<(), JsError> {
    ruvi::web::add_font(font);
    ruvi::web::mount(canvas, ui::WINDOW, ui::UiState::new(), ())?;
    Ok(())
}
```

`Cargo.toml` needs, besides `ruvi` and `ruvi-build`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2"
web-sys = { version = "0.3", features = ["HtmlCanvasElement"] }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
```

Build it with [`wasm-bindgen`](https://rustwasm.github.io/docs/wasm-bindgen/), in the version that `Cargo.lock` has:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web target/wasm32-unknown-unknown/release/my_app.wasm
```

And call it from the page:

```html
<canvas id="app" style="width: 100%; height: 400px"></canvas>
<script type="module">
  import init, { start } from "./web/my_app.js";
  await init();
  const font = await (await fetch("Inter-Regular.ttf")).arrayBuffer();
  start(document.getElementById("app"), new Uint8Array(font));
</script>
```

- **Size:** the page's CSS sets it, and the app lays out again when it changes.
- **Fonts:** a browser doesn't lend its fonts. Give ruvi a TTF for each weight you use; without any, only icons are drawn.
- **Several apps:** call `mount` for each canvas. They share one WebAssembly module, and `Opened::close` ends one. Browsers allow about 16 canvases with WebGL at a time.
- **Keys and the wheel** also do what they do in the page. Call `preventDefault` in the page for what should stay in the app, as [`site/live.js`](../site/live.js) does. For the wheel, `ruvi::web::wheel_used()` says whether the app had something to scroll, so the page can go on where the app ends.
- **The whole page:** `ruvi::launch` works too, and covers it.

## What a browser can't do

- **Threads.** The work of a `ruvi::Background` runs a moment later on the page's only thread, which waits until it is done. `ruvi-net` doesn't work.
- **Files.** Dialogs to open files, `<file>` and `<uploader>` answer as if the user cancelled, nothing can be dropped, `ruvi::data_dir` is `None`, and a `:src` path shows nothing. Pictures with `src="..."` are inside the module and work. [`Files::write`](helpers.md#saving-a-file) is a download, and [`ruvi::Saved`](helpers.md#settings-that-stay) keeps settings.
- **Pasting** what was copied outside of the app. Copying works.
- **Phones:** a tap and a drag work, but the keyboard doesn't open.
- **Screen readers** see a canvas and not what is in it. This alone is a reason not to build a website this way.
