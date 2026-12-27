# Separator

A line between things.

<div class="demo" data-demo="separator-basic" data-title="Lines and space" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/separator-basic.rui">
<div class="demo-stage" style="height:170px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Lines and space" height="170">
    <col class="p-6 gap-3">
        <text class="body">Above</text>
        <separator />
        <row class="h-8 gap-4 items-center">
            <text class="body whitespace-nowrap">Left</text>
            <separator vertical />
            <text class="body whitespace-nowrap">Next to it</text>
            <space />
            <text class="body whitespace-nowrap">At the end</text>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Lines and space" height="170">
    <col class="p-6 gap-3">
        <text class="body">Above</text>
        <separator />
        <row class="h-8 gap-4 items-center">
            <text class="body whitespace-nowrap">Left</text>
            <separator vertical />
            <text class="body whitespace-nowrap">Next to it</text>
            <space />
            <text class="body whitespace-nowrap">At the end</text>
        </row>
    </col>
</template>
```

</div>

</div>

## Inset and colored

`inset` leaves space at both ends, `inset="item"` starts the line where the text of a list's item with an icon does. `size` is in pixels.

<div class="demo" data-demo="separator-inset" data-title="Inset and colored" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/separator-inset.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Inset and colored" height="250">
    <col class="p-6 gap-4">
        <text class="body">From edge to edge</text>
        <separator />
        <text class="body">With space at both ends</text>
        <separator inset />
        <text class="body">Thicker, in a color</text>
        <separator size="3" color="primary" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Inset and colored" height="250">
    <col class="p-6 gap-4">
        <text class="body">From edge to edge</text>
        <separator />
        <text class="body">With space at both ends</text>
        <separator inset />
        <text class="body">Thicker, in a color</text>
        <separator size="3" color="primary" />
    </col>
</template>
```

</div>

</div>

## API

### `<separator>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `vertical` | yes or no | no | From top to bottom, inside a row. |
| `spaced` | yes or no | no | Space on both sides. |
| `inset` | text | `none` | Shorter than what it is in, at both ends. `inset="item"` starts where the text of an &lt;item> with an icon does. |
| `color` | color | `line` | What it is drawn in. |
| `size` | number | `1` | How thick it is, in pixels. |

### `<space>`

It has no props.
