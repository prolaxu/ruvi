# Progress

How much of something is done, as a bar or a ring. `value` goes from 0 to 1; what is outside of that is cut off.

<div class="demo" data-demo="progress-basic" data-title="How far it is" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/progress-basic.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 0.4)]
    pub done: f32,
}
</rscript>

<template title="How far it is" height="190">
    <col class="p-6 gap-5">
        <linear-progress :value="page.done" />
        <row class="gap-6 items-center">
            <circular-progress :value="page.done" size="64" color="positive">
                <text class="text-xs font-semibold text-text">{{ round(page.done * 100) }}%</text>
            </circular-progress>
            <circular-progress indeterminate />
        </row>
        <row class="gap-3">
            <btn label="Less" outline dense @click="page.done = clamp(page.done - 0.1, 0, 1)" />
            <btn label="More" dense @click="page.done = clamp(page.done + 0.1, 0, 1)" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="How far it is" height="190">
    <col class="p-6 gap-5">
        <linear-progress :value="page.done" />
        <row class="gap-6 items-center">
            <circular-progress :value="page.done" size="64" color="positive">
                <text class="text-xs font-semibold text-text">{{ round(page.done * 100) }}%</text>
            </circular-progress>
            <circular-progress indeterminate />
        </row>
        <row class="gap-3">
            <btn label="Less" outline dense @click="page.done = clamp(page.done - 0.1, 0, 1)" />
            <btn label="More" dense @click="page.done = clamp(page.done + 0.1, 0, 1)" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 0.4)]
    pub done: f32,
}
```

</div>

</div>

## Bars

`buffer` is a second, lighter value, for what is loaded but not played yet. Use `indeterminate` while nobody knows how much there is.

<div class="demo" data-demo="progress-linear" data-title="Bars" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/progress-linear.rui">
<div class="demo-stage" style="height:166px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Bars" height="166">
    <col class="p-6 gap-5">
        <linear-progress value="0.3" :buffer="0.6" />
        <linear-progress value="0.6" color="positive" size="14" />
        <linear-progress value="0.6" color="warning" :rounded="false" reverse />
        <linear-progress value="0.6" color="info" track-color="surface-2" />
        <linear-progress indeterminate color="secondary" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Bars" height="166">
    <col class="p-6 gap-5">
        <linear-progress value="0.3" :buffer="0.6" />
        <linear-progress value="0.6" color="positive" size="14" />
        <linear-progress value="0.6" color="warning" :rounded="false" reverse />
        <linear-progress value="0.6" color="info" track-color="surface-2" />
        <linear-progress indeterminate color="secondary" />
    </col>
</template>
```

</div>

</div>

## Rings

`min` and `max` change what a full ring is. `show-value` writes the percent in the middle; what is inside the ring goes there too.

<div class="demo" data-demo="progress-circular" data-title="Rings" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/progress-circular.rui">
<div class="demo-stage" style="height:196px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Rings" height="196">
    <row class="p-6 gap-5 items-center flex-wrap">
        <circular-progress value="0.4" size="64" show-value />
        <circular-progress value="22" min="10" max="30" size="64" color="positive" show-value font-size="16" />
        <circular-progress value="0.7" size="64" thickness="12" color="warning" track-color="surface-2" />
        <circular-progress value="0.7" size="64" color="info" center-color="surface-2"><icon name="arrow_downward" class="text-base text-text" /></circular-progress>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rings" height="196">
    <row class="p-6 gap-5 items-center flex-wrap">
        <circular-progress value="0.4" size="64" show-value />
        <circular-progress value="22" min="10" max="30" size="64" color="positive" show-value font-size="16" />
        <circular-progress value="0.7" size="64" thickness="12" color="warning" track-color="surface-2" />
        <circular-progress value="0.7" size="64" color="info" center-color="surface-2"><icon name="arrow_downward" class="text-base text-text" /></circular-progress>
    </row>
</template>
```

</div>

</div>

## API

### `<linear-progress>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `value` | number | `0` | How full it is, from 0 to 1. |
| `buffer` | number | none | How much more is there already, from 0 to 1, like the loaded part of a film: shown lighter. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `track` | color | `track` | The color of the part that isn't full. |
| `track-color` | color | none | The same as `track`, by its name in Quasar. |
| `size` | number | `6` | Its height, in pixels. |
| `rounded` | yes or no | yes | Round ends. |
| `reverse` | yes or no | no | Fills from right to left. |
| `indeterminate` | yes or no | no | Nobody knows how long it takes: the bar fades out and in. |
| `instant-feedback` | yes or no | no | Jumps to a new `value`, instead of moving there. |

What is inside it is its content.

### `<circular-progress>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `value` | number | `0` | How full it is, from `min` to `max`. |
| `min` | number | `0` | The `value` of an empty ring. |
| `max` | number | `1` | The `value` of a full one. |
| `show-value` | yes or no | no | How full it is in the middle, as `40%`. |
| `font-size` | number | `12` | The size of that text, in pixels. |
| `size` | number | `48` | Its width and height, in pixels. |
| `thickness` | number | `5` | The width of the ring. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `track` | color | `track` | The color of the part that isn't full. |
| `track-color` | color | none | The same as `track`, by its name in Quasar. |
| `center-color` | color | none | The color inside the ring. |
| `indeterminate` | yes or no | no | Just turns, when nobody knows how long it takes. |
| `instant-feedback` | yes or no | no | Jumps to a new `value`, instead of moving there. |

What is inside it is its content.
