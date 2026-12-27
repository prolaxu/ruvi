# Rating

Five stars, or as many as `max` says, up to ten. A click on the last lit one clears them, unless it has `no-reset`. The arrow keys, Home and End change them too.

<div class="demo" data-demo="rating-basic" data-title="Stars" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/rating-basic.rui">
<div class="demo-stage" style="height:120px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 4)]
    pub stars: i32,
}
</rscript>

<template title="Stars" height="120">
    <row class="p-6 gap-4 items-center">
        <rating v-model="page.stars" />
        <text class="text-sm text-muted">{{ page.stars }} of 5</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Stars" height="120">
    <row class="p-6 gap-4 items-center">
        <rating v-model="page.stars" />
        <text class="text-sm text-muted">{{ page.stars }} of 5</text>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 4)]
    pub stars: i32,
}
```

</div>

</div>

## An average, and other icons

`readonly` only shows it. With `icon-half`, 3.5 is three and a half.

<div class="demo" data-demo="rating-more" data-title="An average, and other icons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/rating-more.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3.5)]
    pub average: f32,
    #[ruvi(default = 2)]
    pub love: i32,
    #[ruvi(default = 6)]
    pub pain: i32,
}
</rscript>

<template title="An average, and other icons" height="230">
    <col class="p-6 gap-4">
        <rating v-model="page.average" readonly icon-half="star-half-empty" aria-label="Average" />
        <rating v-model="page.love" max="3" icon="favorite_border" icon-selected="favorite" color="negative" size="lg" aria-label="Love" />
        <rating v-model="page.pain" max="10" icon="circle" size="sm" no-reset color="info" aria-label="From 1 to 10" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="An average, and other icons" height="230">
    <col class="p-6 gap-4">
        <rating v-model="page.average" readonly icon-half="star-half-empty" aria-label="Average" />
        <rating v-model="page.love" max="3" icon="favorite_border" icon-selected="favorite" color="negative" size="lg" aria-label="Love" />
        <rating v-model="page.pain" max="10" icon="circle" size="sm" no-reset color="info" aria-label="From 1 to 10" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3.5)]
    pub average: f32,
    #[ruvi(default = 2)]
    pub love: i32,
    #[ruvi(default = 6)]
    pub pain: i32,
}
```

</div>

</div>

## API

### `<rating>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The stars, from 0 to `max`. |
| `max` | number | `5` | How many there are, up to 10. |
| `icon` | text | `star` | What is shown for each. |
| `icon-selected` | text | none | What is shown for a lit one; the same as `icon` if not given. |
| `icon-half` | text | none | What is shown for a half, as in 3.5: `star-half-empty`. Without it, halves aren't lit. |
| `color` | color | `warning` | The color of the lit ones. |
| `no-dimming` | yes or no | no | The others have that color too, not gray. |
| `no-reset` | yes or no | no | Clicking the last lit one doesn't clear it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `readonly` | yes or no | no | Only shows it: no clicks, keys or focus. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
