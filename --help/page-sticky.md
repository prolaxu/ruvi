# Page sticky

Keeps its place while the page scrolls: a round button in the corner, or a bar at the top.

<div class="demo" data-demo="page-sticky-basic" data-title="In a corner" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/page-sticky-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub added: i32,
}
</rscript>

<template title="In a corner" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">{{ page.added }} notes added. Scroll: the button keeps its place, and so does the line at the top.</text>
        <box class="h-[600] rounded-lg bg-surface-2" />
        <page-sticky position="top" expand><box class="h-1 bg-primary" /></page-sticky>
        <page-sticky offset-x="18" offset-y="18">
            <btn round icon="add" aria-label="Add a note" @click="page.added += 1" />
        </page-sticky>
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In a corner" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">{{ page.added }} notes added. Scroll: the button keeps its place, and so does the line at the top.</text>
        <box class="h-[600] rounded-lg bg-surface-2" />
        <page-sticky position="top" expand><box class="h-1 bg-primary" /></page-sticky>
        <page-sticky offset-x="18" offset-y="18">
            <btn round icon="add" aria-label="Add a note" @click="page.added += 1" />
        </page-sticky>
    </scroll>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub added: i32,
}
```

</div>

</div>

In a [layout](layout.md)'s page it stays between the header and the footer and beside the drawers, and follows them when they come and go. Elsewhere it goes by the `<scroll>` around it, or the window.

## Nine places

`offset-x` and `offset-y` are how far it is from the edges. `expand` makes it reach from side to side, or from top to bottom at the `left` and `right`.

<div class="demo" data-demo="page-sticky-positions" data-title="Nine places" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/page-sticky-positions.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Nine places" height="240">
    <box class="h-full">
        <page-sticky position="top-left" offset-x="8" offset-y="8"><chip label="top-left" /></page-sticky>
        <page-sticky position="top" offset-y="8"><chip label="top" /></page-sticky>
        <page-sticky position="top-right" offset-x="8" offset-y="8"><chip label="top-right" /></page-sticky>
        <page-sticky position="left" offset-x="8"><chip label="left" /></page-sticky>
        <page-sticky position="center"><chip label="center" /></page-sticky>
        <page-sticky position="right" offset-x="8"><chip label="right" /></page-sticky>
        <page-sticky position="bottom-left" offset-x="8" offset-y="8"><chip label="bottom-left" /></page-sticky>
        <page-sticky position="bottom" offset-y="8"><chip label="bottom" /></page-sticky>
        <page-sticky position="bottom-right" offset-x="8" offset-y="8"><chip label="bottom-right" /></page-sticky>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Nine places" height="240">
    <box class="h-full">
        <page-sticky position="top-left" offset-x="8" offset-y="8"><chip label="top-left" /></page-sticky>
        <page-sticky position="top" offset-y="8"><chip label="top" /></page-sticky>
        <page-sticky position="top-right" offset-x="8" offset-y="8"><chip label="top-right" /></page-sticky>
        <page-sticky position="left" offset-x="8"><chip label="left" /></page-sticky>
        <page-sticky position="center"><chip label="center" /></page-sticky>
        <page-sticky position="right" offset-x="8"><chip label="right" /></page-sticky>
        <page-sticky position="bottom-left" offset-x="8" offset-y="8"><chip label="bottom-left" /></page-sticky>
        <page-sticky position="bottom" offset-y="8"><chip label="bottom" /></page-sticky>
        <page-sticky position="bottom-right" offset-x="8" offset-y="8"><chip label="bottom-right" /></page-sticky>
    </box>
</template>
```

</div>

</div>

It takes no room, so leave some at the end of the page if it would cover the last thing there.

## API

### `<page-sticky>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `position` | text | `bottom-right` | `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom` or `bottom-right`. |
| `offset-x` | number | `0` | How far from the side it is, in pixels. |
| `offset-y` | number | `0` | How far from the top or bottom it is, in pixels. |
| `expand` | yes or no | no | From side to side, at `top` or `bottom`; from top to bottom, at `left` or `right`. |

What is inside it is its content.
