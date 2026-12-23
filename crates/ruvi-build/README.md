# ruvi-build

The compiler of [ruvi](https://crates.io/crates/ruvi), for native apps in Rust that are written like Vue. It turns `.rui` files into Rust from your `build.rs`:

```rust,no_run
fn main() {
    ruvi_build::compile("ui/app.rui");
}
```

A mistake in a `.rui` file fails the build at its line, saying how to fix it. The component kit, `ruvi:kit`, is in here too.

`ruvi new my-app` sets this up for you: `cargo install ruvi-cli`.

[Website](https://prolaxu.github.io/ruvi/) | [Guide](https://prolaxu.github.io/ruvi/docs/guide.html) | [Components](https://prolaxu.github.io/ruvi/docs/components.html) | [Source](https://github.com/prolaxu/ruvi)

MIT.
