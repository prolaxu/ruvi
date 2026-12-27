# Shipping an app

What to do between "it works here" and "it works for others".

## Build it

```sh
cargo build --release
```

A new app's `Cargo.toml` already asks for a small binary: `lto`, one codegen unit, and no symbols. Pictures given with `src="..."`, the icons you use and the UI are inside the binary, so it is the only file you need to ship. A `:src` path is read when shown, and has to exist on the user's machine.

The hot reload link and the inspector are left out of release builds. Of the icon font, only the icons that your pages name are in it: a few kilobytes instead of 160, and of [your own](theming.md#icons-of-your-own) a few hundred bytes each. A program with dozens of `.rui` files of its own can share the whole font instead, with `ruvi_build::share_icons()` before `ruvi_build::compile`.

### Leave out what you don't need

Three parts of ruvi are features, on unless you say otherwise:

| Feature | What it is for |
| --- | --- |
| `dialogs` | `ruvi::Files`: the desktop's dialogs to open and save files. Without it they answer at once, with nothing chosen. |
| `screen-readers` | Tells screen readers what is on screen, and lets them use it. Leave it in if anybody but you will use the app: without it, blind people can't. |
| `system-theme` | On Linux: `<theme mode="auto">` asks the desktop whether it is dark. Without it, `auto` is dark there. Shares its library with `screen-readers`. |

An app that never asks for a file:

```toml
[dependencies]
ruvi = { version = "0.2", default-features = false, features = ["screen-readers", "system-theme"] }
```

## Name it

```html
<template title="Notes" app-id="org.example.Notes" icon="icon.png">
```

`app-id` ties the window to its `.desktop` file, which gives it its icon and name in docks and task switchers. Without it, it is the crate's name. `icon` is a PNG, JPEG or WebP for the title bar on X11; Wayland only looks at the `.desktop` file.

`/usr/share/applications/org.example.Notes.desktop`, named after the `app-id`:

```ini
[Desktop Entry]
Type=Application
Name=Notes
Exec=notes
Icon=org.example.Notes
StartupWMClass=org.example.Notes
Categories=Utility;
```

The icon itself goes to `/usr/share/icons/hicolor/256x256/apps/org.example.Notes.png`.

## What it needs

- On Linux, Wayland or X11. For other systems see [platforms](platforms.md).
- For `ruvi::Files`, a desktop portal (`xdg-desktop-portal`, which GNOME and KDE have) or `zenity`.
- Vulkan, or else OpenGL ES 3 through EGL. Mesa has both, and a software Vulkan for machines without a GPU (`mesa-vulkan-drivers` on Debian and Ubuntu).
- Fonts: ruvi uses the system's, and ships only the icons. A minimal container has none; depend on one, like `fonts-dejavu-core`.
- A glibc as new as the one you built with. Build on the oldest system you support.

## Before a release

- **Unsaved work.** Handle [`close`](app-events.md#before-the-window-closes), or what the user typed goes with the window.
- **Errors.** `ruvi::launch` returns an `Err` if there is no display or GPU. A `main` that returns it prints it, which nobody sees when the app was started from a menu; write it to a log too.
- **Slow work** goes to [`ruvi::Background`](state.md#background-work), so the window doesn't freeze. If the work panics there is no result, so return a `Result` and show what went wrong.
- **Tests.** End them with `screen.check()`, and run `screen.monkey(seed, steps)` on a copy of real data.
- **Screen readers.** Go through the app once with Orca (Super+Alt+S on GNOME), and see that every button has a [name](accessibility.md#screen-readers).

A GPU that is lost while the app runs, after a driver reset or a suspend, is opened again with the state as it was. If that fails five times in a row, `ruvi::launch` returns `Error::Lost`.
