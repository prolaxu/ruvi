# Window bar

The title bar of a window that has none from the system, so that it looks like the rest of the app.

[Example: Two window bars](../../site/live/demos/layout/window-bar-basic.rui)

Here it has no buttons: a browser's page has no window to put away. On a desktop it has three.

## Instead of the system's

`frameless` on the app's `<template>` takes the system's title bar and frame away. Then put a `<window-bar>` at the top of the page:

```html
<template title="Notes" width="900" height="600" frameless>
    <col class="h-full">
        <window-bar title="Notes" />
        <col class="flex-1 p-6">...</col>
    </col>
</template>
```

- Dragging it moves the window, and a double click makes it as big as there is room, or as it was.
- The slot comes after the title: a menu, tabs, a search field. What is in there gets its clicks.
- `:minimize="false"` and `:maximize="false"` leave these buttons out. The one that closes asks [the app](../app-events.md#before-the-window-closes) first, as the system's does.
- At its sides and corners the window is still resized, unless it has `resizable="false"`.

A window without the system's frame also has no shadow, no round corners and no menu on a right click where the system draws these with the title bar. On a Mac, people look for the buttons on the left. Think twice before you use it.

This is new, and was only tried in tests, not in real windows of every system.

## A bar of your own

`ruvi::drag_window()`, `minimize()`, `toggle_maximized()`, `is_maximized()` and `try_close()` are what it is made of; see [the window](../helpers.md#the-window). For a bar that is only decoration, there is [`<bar>`](bar.md).

## API

[API: window-bar](../../crates/ruvi-build/kit/layout/window-bar.rui)
