# Bar

The thin bar at the top of a window or a dialog, with its title and small buttons.

<div class="demo" data-demo="bar-basic" data-title="A window&#x27;s bar" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/bar-basic.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="A window's bar" height="220">
    <col class="p-4 gap-4">
        <card class="p-0 gap-0 overflow-hidden">
            <bar>
                <icon name="file" class="text-sm text-muted" />
                <text class="text-sm">Notes.txt</text>
                <space />
                <btn flat round size="xs" icon="close" aria-label="Close" />
            </bar>
            <box class="p-4"><text class="body">Buy bread. Call Ada.</text></box>
        </card>
        <card class="p-0 gap-0 overflow-hidden">
            <bar dense color="primary"><text class="text-xs text-on-primary">Lower, and in a color</text></bar>
            <box class="p-4"><text class="body">Learn ruvi.</text></box>
        </card>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A window's bar" height="220">
    <col class="p-4 gap-4">
        <card class="p-0 gap-0 overflow-hidden">
            <bar>
                <icon name="file" class="text-sm text-muted" />
                <text class="text-sm">Notes.txt</text>
                <space />
                <btn flat round size="xs" icon="close" aria-label="Close" />
            </bar>
            <box class="p-4"><text class="body">Buy bread. Call Ada.</text></box>
        </card>
        <card class="p-0 gap-0 overflow-hidden">
            <bar dense color="primary"><text class="text-xs text-on-primary">Lower, and in a color</text></bar>
            <box class="p-4"><text class="body">Learn ruvi.</text></box>
        </card>
    </col>
</template>
```

</div>

</div>

It is a little darker than what it is on in light mode, and a little lighter in dark mode. If it is on something that is always dark, say so with `dark`; `color` fills it with something else. For the main bar of an app, use a [toolbar](toolbar.md); for one that moves and closes the window, a [window bar](window-bar.md).

## API

### `<bar>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `dense` | yes or no | no | Lower. |
| `dark` | yes or no | none | Whether it is on something dark, and so lighter than that. Not given: as the app is. |
| `color` | color | none | What it is filled with instead. |

What is inside it is its content.
