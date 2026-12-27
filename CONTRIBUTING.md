# Contributing

## Set up

You need Rust 1.90 or newer, a Linux desktop with Vulkan or OpenGL, and Node.js for the editor extension's tests.

```sh
cargo run -p gallery          # every component on one page
```

Read [docs/architecture.md](docs/architecture.md) first: it says where each part of the compiler and runtime lives and what to change for a new feature.

## Before you commit

The same checks as CI:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
RUSTFLAGS="-D warnings" cargo test --workspace
cargo run -q -p ruvi-cli -- check -- $(git ls-files '*.rui')
node editors/vscode-ruvi/test/run.js
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo build -p counter && ci/window.sh     # needs xvfb, xdotool and Mesa
cargo build -p two-windows && ci/two-windows.sh
```

`ci/window.sh` covers what the tests can't: a real window, on Vulkan and on the OpenGL fallback, that opens, draws and closes.

Debug builds leave out most debug info, to keep them small: each test program holds all of `wgpu`. Set `debug = true` in `[profile.dev]` to step through one in a debugger.

### When building slows down the computer

- `.cargo/config.toml` allows four compilers at once, so there is memory left for everything else. With 32 GB or more, set `CARGO_BUILD_JOBS=16`; with 8 GB, `CARGO_BUILD_JOBS=2`.
- `nice -n 19 cargo build` only takes the processor time nobody else wants.
- Without `-p` or `--workspace`, cargo leaves out the bigger examples and what only they need. Name what you work on: `cargo test -p ruvi-tests --test components buttons`. What is typed, picked and dragged is in `--test inputs`, and pages for the language and the engine in `--test pages`.
- `--workspace` compiles the biggest packages at the same time and can take over 5 GB of memory. With 16 GB or less, test them one after another: `ruvi-tests`, `ruvi-live`, `ruvi-cli`, `mission-control`, then the others.
- `target/` only ever grows. When it is over 20 GB, `cargo clean` it; the next build takes a few minutes.

For a change that could cost speed, compare `RUVI_BENCH=300 cargo run --release -p mission-control -- live` (or `traces`, `board`, `graph`) before and after.

For a change you can see, look at it too: `RUVI_SNAPSHOT=out.png cargo run -p gallery` renders one frame to a file, without opening a window (`RUVI_SNAPSHOT_SCROLL=1200` scrolls first, `RUVI_SNAPSHOT_CURSOR=x,y` hovers).

## Conventions

- **The compiler does the work.** The runtime draws; anything that can be decided at build time is decided in `ruvi-build`, and a mistake in a `.rui` file is a build error at its line, saying how to fix it.
- **Vue first.** Syntax follows Vue (`v-if`, `:attr`, `@click`, slots, `$emit`); the kit follows Quasar's names and props.
- **Small and cheap at run time.** No allocation per frame where it can be avoided, and nothing is redrawn that didn't change.
- **Tests with every change.** Compiler output and error messages in `crates/ruvi-build/src/tests/`; behavior in `crates/ruvi-tests`, a page per feature driven by `ruvi::testing::Screen`, which clicks and reads the UI by its text without a window. End a test with `s.check()`: it finds text that is cut off, controls out of reach and the like. A component gets a test page of its own (`examples/counter/tests/`).
- **Docs with every change.** New syntax goes in [docs/reference.md](docs/reference.md) and on the page of the [guide](docs/guide.md) that it belongs to, like [docs/templates.md](docs/templates.md), new components on a page in `docs/components/` with an example in `site/live/demos/` (the site doesn't build without) and in the gallery, new attributes in the editor's `schema.js`, and user-visible changes in [CHANGELOG.md](CHANGELOG.md).
- **Commits** do one thing, with a subject in the imperative ("Add nested v-for") and a body that says why.
