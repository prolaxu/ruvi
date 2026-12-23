# ruvi

Native apps in Rust, written like Vue. A `.rui` file has a `<template>`, a `<style>` and an `<rscript>` with the state in plain Rust. It is compiled to Rust at build time and drawn on the GPU: no webview, no JavaScript, and nothing parsed at run time.

![Mission Control, one of the examples: moving charts and a heat map](https://prolaxu.github.io/ruvi/assets/live.webp)

[Website](https://prolaxu.github.io/ruvi/) | [Guide](https://prolaxu.github.io/ruvi/docs/guide.html) | [Components](https://prolaxu.github.io/ruvi/docs/components.html) | [Source](https://github.com/prolaxu/ruvi)

```sh
cargo install ruvi-cli
ruvi new my-app
cd my-app
ruvi dev
```

A counter, in one file:

```html
<rscript>
#[derive(ruvi::Store)]
pub struct Counter { pub value: i32 }

impl Counter {
    pub fn add(&mut self) { self.value += 1; }
}
</rscript>

<import src="ruvi:kit" />

<template title="Counter" width="320" height="200">
    <col class="p-6 gap-4">
        <text class="text-2xl">{{ counter.value }}</text>
        <btn label="Add one" @click="counter.add" />
    </col>
</template>
```

This crate is what an app needs at run time: the window, input, layout, drawing, screen reader support, and [`testing`](https://docs.rs/ruvi/latest/ruvi/testing/), which clicks through an app without a window. [`ruvi-build`](https://crates.io/crates/ruvi-build) compiles the `.rui` files.

It is a beta: good to try and to build tools with on Linux and Windows. [Platforms](https://prolaxu.github.io/ruvi/docs/platforms.html) says what works where.

MIT. The icon font is under the OFL.
