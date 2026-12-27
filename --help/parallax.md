# Parallax

A picture behind its content that scrolls slower than the page.

<div class="demo" data-demo="parallax-basic" data-title="Scroll it" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/parallax-basic.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Scroll it" height="330">
    <col class="p-6">
        <scroll class="h-72 bg-surface">
            <col class="p-6 gap-2">
                <text class="text-lg font-semibold">Up to the lake</text>
                <text class="text-sm text-muted">Scroll down: the picture goes slower than the page, as if it were further away.</text>
                <box class="h-28" />
            </col>
            <parallax src="../../pictures/lake.jpg" alt="A lake below mountains" :height="200">
                <box class="w-fit px-4 py-2 rounded-lg bg-black/60"><text class="text-xl font-semibold text-white">The lake</text></box>
            </parallax>
            <col class="p-6 gap-2">
                <text class="text-sm text-muted">Two hours from the last stop of the bus, and worth every step.</text>
                <box class="h-60" />
            </col>
        </scroll>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Scroll it" height="330">
    <col class="p-6">
        <scroll class="h-72 bg-surface">
            <col class="p-6 gap-2">
                <text class="text-lg font-semibold">Up to the lake</text>
                <text class="text-sm text-muted">Scroll down: the picture goes slower than the page, as if it were further away.</text>
                <box class="h-28" />
            </col>
            <parallax src="../../pictures/lake.jpg" alt="A lake below mountains" :height="200">
                <box class="w-fit px-4 py-2 rounded-lg bg-black/60"><text class="text-xl font-semibold text-white">The lake</text></box>
            </parallax>
            <col class="p-6 gap-2">
                <text class="text-sm text-muted">Two hours from the last stop of the bus, and worth every step.</text>
                <box class="h-60" />
            </col>
        </scroll>
    </col>
</template>
```

</div>

</div>

It goes by the `<scroll>` it is in, or by the page. `speed` is how much slower the picture goes: with 0 it goes with the page. The picture fills a place half as high again as the parallax at most, so one that is wide and not very high loses something at its sides.

What is inside is in the middle, on top of the picture. Give text a background of its own, so that it can be read on any part of it.

For an effect of your own, use `@scroll`: `$event.at` is how far an element is below the top of what shows.

## API

### `<parallax>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `src` | text | **needed** | The picture: a file. |
| `alt` | text | none | What a screen reader says of it. |
| `height` | number | `500` | How high it is, in pixels. |
| `speed` | number | `1` | How much slower it goes, from 0, as the page, to 1, half a picture behind. |

What is inside it is its content.
