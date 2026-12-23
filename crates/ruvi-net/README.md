# ruvi-net

HTTP requests for [ruvi](https://crates.io/crates/ruvi) apps:

```rust,ignore
self.load.run(|| ruvi_net::get("https://example.com/posts").send()?.json());
```

`ruvi dev` lists every request, and can answer it with something else, slow it down or make it fail. Tests do the same with `ruvi_net::fake`, and then never touch the network.

[Website](https://prolaxu.github.io/ruvi/) | [Guide](https://prolaxu.github.io/ruvi/docs/guide.html) | [Components](https://prolaxu.github.io/ruvi/docs/components.html) | [Source](https://github.com/prolaxu/ruvi)

MIT.
