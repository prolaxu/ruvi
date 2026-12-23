# Shipping an app

What to do between "it works here" and "it works for others".

## Build it

```sh
cargo build --release
```

A new app's `Cargo.toml` already asks for a small binary: `lto`, one codegen unit, and no symbols. Pictures given with `src="..."`, the icon font and the UI are inside the binary, so it is the only file you need to ship. A `:src` path is read when shown, and has to exist on the user's machine.

The hot reload link and the inspector are left out of release builds.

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

- Linux with Wayland or X11. Apps also build for Windows and macOS, but that is untested: try yours well before you ship it there.
- For `rui::Files`, a desktop portal (`xdg-desktop-portal`, which GNOME and KDE have) or `zenity`.
- Vulkan, or else OpenGL ES 3 through EGL. Mesa has both, and a software Vulkan for machines without a GPU (`mesa-vulkan-drivers` on Debian and Ubuntu).
- Fonts: rui uses the system's, and ships only the icons. A minimal container has none; depend on one, like `fonts-dejavu-core`.
- A glibc as new as the one you built with. Build on the oldest system you support.

## Before a release

- **Unsaved work.** Handle [`close`](guide.md#before-the-window-closes), or what the user typed goes with the window.
- **Errors.** `rui::launch` returns an `Err` if there is no display or GPU. A `main` that returns it prints it, which nobody sees when the app was started from a menu; write it to a log too.
- **Slow work** goes to [`rui::Background`](guide.md), so the window doesn't freeze. If the work panics there is no result, so return a `Result` and show what went wrong.
- **Tests.** End them with `screen.check()`, and run `screen.monkey(seed, steps)` on a copy of real data.
- **Screen readers.** Go through the app once with Orca (Super+Alt+S on GNOME), and see that every button has a [name](guide.md#screen-readers).

A GPU that is lost while the app runs, after a driver reset or a suspend, is opened again with the state as it was. If that fails five times in a row, `rui::launch` returns `Error::Lost`.
