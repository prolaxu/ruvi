# Page scroller

A button that comes after some scrolling and goes back to the top.

<div class="demo" data-demo="page-scroller-basic" data-title="Back to the top" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/page-scroller-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Back to the top" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">Scroll down a little, and a button comes that takes you back here.</text>
        <box class="h-[900] rounded-lg bg-surface-2" />
        <page-scroller scroll-offset="100" />
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Back to the top" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">Scroll down a little, and a button comes that takes you back here.</text>
        <box class="h-[900] rounded-lg bg-surface-2" />
        <page-scroller scroll-offset="100" />
    </scroll>
</template>
```

</div>

</div>

It goes by the page of the [layout](layout.md) or the `<scroll>` it is in. It is placed like [page-sticky](page-sticky.md), and is a button named "Back to top" for the keyboard and a screen reader.

## To the end

`reverse` shows it while the end is far, and goes there: for a chat. What is in it shows instead of the arrow.

<div class="demo" data-demo="page-scroller-reverse" data-title="To the newest" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/page-scroller-reverse.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="To the newest" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">A chat starts far from its end.</text>
        <box class="h-[900] rounded-lg bg-surface-2" />
        <text class="body">The newest message.</text>
        <page-scroller reverse scroll-offset="60" position="bottom" offset-y="12">
            <chip label="New messages" icon="arrow_downward" />
        </page-scroller>
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="To the newest" height="260">
    <scroll class="h-full p-4 gap-3">
        <text class="body">A chat starts far from its end.</text>
        <box class="h-[900] rounded-lg bg-surface-2" />
        <text class="body">The newest message.</text>
        <page-scroller reverse scroll-offset="60" position="bottom" offset-y="12">
            <chip label="New messages" icon="arrow_downward" />
        </page-scroller>
    </scroll>
</template>
```

</div>

</div>

## API

### `<page-scroller>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `scroll-offset` | number | `1000` | How far down the page it comes, in pixels; with `reverse`, how far from its end. |
| `reverse` | yes or no | no | Goes to the end of the page, for a chat. |
| `position` | text | `bottom-right` | As for `<page-sticky>`: a corner, a side or the center. |
| `offset-x` | number | `18` | How far from the side it is, in pixels. |
| `offset-y` | number | `18` | How far from the top or bottom it is, in pixels. |
| `expand` | yes or no | no | As wide as the page, at `top` or `bottom`. |
| `color` | color | `primary` | The color of the button without a slot. |
| `text-color` | color | `on-primary` | The color of the arrow on it. |
| `aria-label` | text | none | What a screen reader calls it, if it isn't "Back to top" or "To the end". |

| Event | When |
| --- | --- |
| `@scrolled` | It was clicked, and the page scrolls. |

What is inside it is its content.
