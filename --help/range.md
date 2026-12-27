# Range

A slider with two ends, for "from" and "to". The keys of a [slider](slider.md) move the end that was dragged last, and Space goes to the other. It has two models, `v-model:lo` and `v-model:hi`.

<div class="demo" data-demo="range-basic" data-title="From and to" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/range-basic.rui">
<div class="demo-stage" style="height:150px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 20)]
    pub from: f32,
    #[ruvi(default = 70)]
    pub to: f32,
}
</rscript>

<template title="From and to" height="150">
    <col class="p-6 gap-3">
        <range v-model:lo="page.from" v-model:hi="page.to" step="5" />
        <text class="text-sm text-muted">From {{ page.from }} to {{ page.to }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="From and to" height="150">
    <col class="p-6 gap-3">
        <range v-model:lo="page.from" v-model:hi="page.to" step="5" />
        <text class="text-sm text-muted">From {{ page.from }} to {{ page.to }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 20)]
    pub from: f32,
    #[ruvi(default = 70)]
    pub to: f32,
}
```

</div>

</div>

## Moved as a whole

With `drag-range`, a drag between the knobs moves both. `min-range` and `max-range` limit how far they are apart.

<div class="demo" data-demo="range-more" data-title="Moved as a whole" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/range-more.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 9)]
    pub from: f32,
    #[ruvi(default = 17)]
    pub to: f32,
    #[ruvi(default = 40)]
    pub least: f32,
    #[ruvi(default = 60)]
    pub most: f32,
}
</rscript>

<template title="Moved as a whole" height="230">
    <col class="p-6 gap-4">
        <range v-model:lo="page.from" v-model:hi="page.to" label="Open" max="24" drag-range
               :label-value="page.from + ':00 to ' + page.to + ':00'" />
        <range v-model:lo="page.least" v-model:hi="page.most" label="10 to 30 apart" min-range="10" max-range="30" color="positive" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Moved as a whole" height="230">
    <col class="p-6 gap-4">
        <range v-model:lo="page.from" v-model:hi="page.to" label="Open" max="24" drag-range
               :label-value="page.from + ':00 to ' + page.to + ':00'" />
        <range v-model:lo="page.least" v-model:hi="page.most" label="10 to 30 apart" min-range="10" max-range="30" color="positive" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 9)]
    pub from: f32,
    #[ruvi(default = 17)]
    pub to: f32,
    #[ruvi(default = 40)]
    pub least: f32,
    #[ruvi(default = 60)]
    pub most: f32,
}
```

</div>

</div>

## Marks, and upright

`markers`, `marker-labels`, `marks`, `label-always` and `snap` are those of a [slider](slider.md#marks). A `vertical` one is as tall as its `length`, with the higher number at the top.

<div class="demo" data-demo="range-marks" data-title="Marks, and upright" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/range-marks.rui">
<div class="demo-stage" style="height:380px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 9)]
    pub from: f32,
    #[ruvi(default = 17)]
    pub to: f32,
    #[ruvi(default = 18)]
    pub least: f32,
    #[ruvi(default = 23)]
    pub most: f32,
}
</rscript>

<template title="Marks, and upright" height="380">
    <col class="p-6 gap-5">
        <range v-model:lo="page.from" v-model:hi="page.to" label="Open" max="24" markers="6" marker-labels label-always />
        <range v-model:lo="page.least" v-model:hi="page.most" label="Degrees" min="10" max="30" markers="5" marker-labels vertical color="positive" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Marks, and upright" height="380">
    <col class="p-6 gap-5">
        <range v-model:lo="page.from" v-model:hi="page.to" label="Open" max="24" markers="6" marker-labels label-always />
        <range v-model:lo="page.least" v-model:hi="page.most" label="Degrees" min="10" max="30" markers="5" marker-labels vertical color="positive" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 9)]
    pub from: f32,
    #[ruvi(default = 17)]
    pub to: f32,
    #[ruvi(default = 18)]
    pub least: f32,
    #[ruvi(default = 23)]
    pub most: f32,
}
```

</div>

</div>

## API

### `<range>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model:lo` | number | **needed** | The lower number, with `v-model:lo`. |
| `v-model:hi` | number | **needed** | The higher number, with `v-model:hi`. |
| `min` | number | `0` | The smallest value. |
| `max` | number | `100` | The largest value. |
| `step` | number | `1` | What values are a multiple of, counted from `min`; 0 for any, and a hundredth of the way for a key. |
| `min-range` | number | `0` | The least that must be between the two. |
| `max-range` | number | none | The most that can be between the two. |
| `drag-range` | yes or no | no | A drag that starts between the knobs moves both. |
| `markers` | number | `0` | Marks along the track, one every so much from `min` on; 0 for none, and 100 at most. |
| `marker-labels` | yes or no | no | The marks have their number next to them. |
| `marks` | `Option<Vec<_>>` | none | Marks of your own: a list whose items have a `value` and a `label`. |
| `label-always` | yes or no | no | Shows the numbers in bubbles at the knobs. |
| `snap` | yes or no | yes | A drag goes from step to step. Without it the knob follows the pointer, and goes to the nearest step when it is let go. With `drag-range`, both together always go by steps. |
| `vertical` | yes or no | no | Upright, `length` tall, with the higher number at the top. |
| `length` | number | `160` | How tall it is when it is `vertical`. |
| `label` | text | none | What it is for, above it. |
| `label-value` | text | none | Shown next to the label, instead of the numbers. |
| `color` | color | `primary` | The color of the part between. |
| `track-color` | color | `track` | The color of the track. |
| `track-size` | number | `6` | How thick the track is. |
| `thumb-color` | color | none | The color of the knobs; without it `color` in light mode, and that of text in dark. |
| `thumb-size` | number | `16` | How big the knobs are. |
| `dense` | yes or no | no | Less space around it. |
| `readonly` | yes or no | no | Only shows it: no drags, keys or focus. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@change` | It was let go after a drag, or a key moved it. |
