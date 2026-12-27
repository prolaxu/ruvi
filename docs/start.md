# Getting started

With ruvi you write desktop apps the way you write Vue: a template, some state, and classes for the look. It becomes one native program, with no browser inside.

You need [Rust](https://rustup.rs) 1.90 or newer. On Linux, Vulkan or OpenGL has to work, which it does on any desktop.

## Make an app

```sh
cargo install ruvi-cli
ruvi new my-app
cd my-app
ruvi dev
```

The first build takes a few minutes, as all of the graphics library is compiled; later ones take seconds. `ruvi dev` opens the app, and shows every change you save. On Windows, use `cargo run` for now.

## What a page looks like

This is a whole app in one file: the template says what is shown, the script what it remembers. Type something and press Enter.

[Example: A to-do list](../site/live/demos/inputs/input-submit.rui)

**Copy file** over an example copies all of it. Paste it over `ui/app.rui` in your new app and save, and you have it in a window of your own.

## What next

| | |
| --- | --- |
| **[Build your first app](tutorial.md)** | Start here. Four steps, each running on the page. |
| **[Showcase](showcase.md)** | Whole screens to try and to copy from. |
| **[Components](components.md)** | Over 100, with examples, props and events. |
| **[Guide](guide.md)** | "I want to ..." and where it says how. |
| **[Reference](reference.md)** | Every element, attribute and event. |
