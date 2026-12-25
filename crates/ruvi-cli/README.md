# ruvi-cli

The `ruvi` command, for native apps in Rust that are written like Vue.

```sh
cargo install ruvi-cli
ruvi new my-app
cd my-app
ruvi dev
```

| Command | What it does |
| --- | --- |
| `ruvi new my-app` | Makes an app, with two pages, a store, a theme and tests. |
| `ruvi dev` | Runs it, and again after each change with its state kept, beside a window with an inspector. On Windows it is new, and not tried on a real one yet. |
| `ruvi check` | Looks for mistakes, without opening a window. For CI and editors too. |
| `ruvi android --run` | Makes an `.apk`, without Gradle or Java code, and starts it on the phone that is connected. |
| `ruvi ios --run` | Makes an app for the iOS simulator and starts it, on a Mac. |

`ruvi <command> --help` says more about one.

[Website](https://prolaxu.github.io/ruvi/) | [Guide](https://prolaxu.github.io/ruvi/docs/guide.html) | [Components](https://prolaxu.github.io/ruvi/docs/components.html) | [Source](https://github.com/prolaxu/ruvi)

MIT.
