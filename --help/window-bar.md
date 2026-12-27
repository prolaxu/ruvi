# Window bar

The title bar of a window that has none from the system, so that it looks like the rest of the app.

<div class="demo" data-demo="window-bar-basic" data-title="Two window bars" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/window-bar-basic.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Notes" height="240" frameless>
    <col class="p-4 gap-4">
        <card class="p-0 gap-0 overflow-hidden">
            <window-bar title="Notes"><space /><chip dense label="Saved" /></window-bar>
            <box class="p-4"><text class="body">Buy bread. Call Ada.</text></box>
        </card>
        <card class="p-0 gap-0 overflow-hidden">
            <window-bar dense color="primary" text-color="on-primary" :maximize="false" title="Lower, and in a color" />
            <box class="p-4"><text class="body">Learn ruvi.</text></box>
        </card>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Notes" height="240" frameless>
    <col class="p-4 gap-4">
        <card class="p-0 gap-0 overflow-hidden">
            <window-bar title="Notes"><space /><chip dense label="Saved" /></window-bar>
            <box class="p-4"><text class="body">Buy bread. Call Ada.</text></box>
        </card>
        <card class="p-0 gap-0 overflow-hidden">
            <window-bar dense color="primary" text-color="on-primary" :maximize="false" title="Lower, and in a color" />
            <box class="p-4"><text class="body">Learn ruvi.</text></box>
        </card>
    </col>
</template>
```

</div>

</div>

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
- `:minimize="false"` and `:maximize="false"` leave these buttons out. The one that closes asks [the app](../guide.md#before-the-window-closes) first, as the system's does.
- At its sides and corners the window is still resized, unless it has `resizable="false"`.

A window without the system's frame also has no shadow, no round corners and no menu on a right click where the system draws these with the title bar. On a Mac, people look for the buttons on the left. Think twice before you use it.

This is new, and was only tried in tests, not in real windows of every system.

## A bar of your own

`ruvi::drag_window()`, `minimize()`, `toggle_maximized()`, `is_maximized()` and `try_close()` are what it is made of; see [the window](../helpers.md#the-window). For a bar that is only decoration, there is [`<bar>`](bar.md).

## API

### `<window-bar>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | none | The name of the window. |
| `dense` | yes or no | no | Lower. |
| `dark` | yes or no | none | Whether it is on something dark, and so lighter than that. Not given: as the app is. |
| `color` | color | none | What it is filled with instead. |
| `text-color` | color | none | The color of the title and the buttons. Not given: as on the page, or light with `dark`. |
| `minimize` | yes or no | yes | Has a button that puts the window away. |
| `maximize` | yes or no | yes | Has a button that makes the window as big as there is room, which a double click does too. |

What is inside it is its content.
