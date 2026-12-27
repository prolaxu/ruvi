# Knob

A number on a ring, picked by turning it.

## Basic

Drag round it, or click a place on it. `show-value` writes the number in the middle, and `label` under it says what it is for.

<div class="demo" data-demo="knob-basic" data-title="Knobs" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/knob-basic.rui">
<div class="demo-stage" style="height:180px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Mixer {
    #[ruvi(default = 60)]
    pub volume: f32,
    #[ruvi(default = 2.5)]
    pub gain: f32,
}
</rscript>

<template title="Knobs" height="180">
    <row class="p-6 gap-6 flex-wrap items-start">
        <knob v-model="mixer.volume" label="Volume" show-value size="80" />
        <knob v-model="mixer.gain" label="Gain" show-value max="10" step="0.5" color="positive" />
        <knob v-model="mixer.gain" label="Off" show-value max="10" disable />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Knobs" height="180">
    <row class="p-6 gap-6 flex-wrap items-start">
        <knob v-model="mixer.volume" label="Volume" show-value size="80" />
        <knob v-model="mixer.gain" label="Gain" show-value max="10" step="0.5" color="positive" />
        <knob v-model="mixer.gain" label="Off" show-value max="10" disable />
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Mixer {
    #[ruvi(default = 60)]
    pub volume: f32,
    #[ruvi(default = 2.5)]
    pub gain: f32,
}
```

</div>

</div>

It stops at both ends: a drag past the top doesn't jump from the largest number to the smallest. `@change` runs when it is let go or a key moved it; `@drag-value` at each step of a drag, with the number.

## Limits, start and content

The ring goes from `min` to `max`. `inner-min` and `inner-max` keep the number within a part of it. `angle` turns the start, in degrees from the top, and `reverse` fills it the other way.

What it holds is shown in the middle, instead of the number.

<div class="demo" data-demo="knob-more" data-title="Limits, start and content" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/knob-more.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Room {
    #[ruvi(default = 21)]
    pub heat: f32,
    #[ruvi(default = 40)]
    pub light: f32,
    #[ruvi(default = -0.4)]
    pub balance: f32,
}
</rscript>

<template title="Limits, start and content" height="300">
    <row class="p-6 gap-6 flex-wrap items-start">
        <knob v-model="room.heat" label="16 to 26 degrees" min="0" max="40" inner-min="16" inner-max="26" step="0.5" size="112" thickness="12" angle="180" color="negative" center-color="surface-2">
            <text class="text-lg font-semibold">{{ fixed(room.heat, 1) }}°</text>
        </knob>
        <knob v-model="room.light" label="Backward" reverse show-value size="80" thickness="4" />
        <knob v-model="room.balance" label="Balance" min="-1" max="1" step="0.1" show-value size="80" thickness="20" font-size="12" color="info" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Limits, start and content" height="300">
    <row class="p-6 gap-6 flex-wrap items-start">
        <knob v-model="room.heat" label="16 to 26 degrees" min="0" max="40" inner-min="16" inner-max="26" step="0.5" size="112" thickness="12" angle="180" color="negative" center-color="surface-2">
            <text class="text-lg font-semibold">{{ fixed(room.heat, 1) }}°</text>
        </knob>
        <knob v-model="room.light" label="Backward" reverse show-value size="80" thickness="4" />
        <knob v-model="room.balance" label="Balance" min="-1" max="1" step="0.1" show-value size="80" thickness="20" font-size="12" color="info" />
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Room {
    #[ruvi(default = 21)]
    pub heat: f32,
    #[ruvi(default = 40)]
    pub light: f32,
    #[ruvi(default = -0.4)]
    pub balance: f32,
}
```

</div>

</div>

`size`, `thickness` and `font-size` are in pixels.

## Keyboard and wheel

| Key | |
| --- | --- |
| Right, Up | A `step` more. |
| Left, Down | A `step` less. |
| Page Up, Page Down | A tenth of the way. |
| Home, End | The smallest and the largest. |

The wheel turns it by steps too, but only once it was clicked or reached with Tab. Else a page that scrolls under the pointer would change it.

For how far something is, without a way to change it, there is [circular-progress](progress.md).

## API

### `<knob>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The number. |
| `min` | number | `0` | The smallest value, at the start of the ring. |
| `max` | number | `100` | The largest value, all round. |
| `inner-min` | number | none | The smallest it can be set to, on a ring that starts lower. |
| `inner-max` | number | none | The largest it can be set to, on a ring that goes on. |
| `step` | number | `1` | What values are a multiple of, counted from `min`; 0 for any, and a hundredth of the way for a key. |
| `label` | text | none | What it is for, under it. |
| `show-value` | yes or no | no | The number, in the middle. |
| `font-size` | number | `14` | The size of that text, in pixels. |
| `size` | number | `64` | Its width and height, in pixels. |
| `thickness` | number | `8` | The width of the ring, in pixels. |
| `angle` | number | `0` | Where the ring starts, in degrees, clockwise from the top. |
| `reverse` | yes or no | no | Fills it the other way round. |
| `color` | color | `primary` | The color of the filled part. |
| `track-color` | color | `track` | The color of the rest of the ring. |
| `center-color` | color | none | The color inside the ring. |
| `readonly` | yes or no | no | Only shows it: no drags, keys, wheel or focus. |
| `disable` | yes or no | no | Grayed out: no drags, keys, wheel or focus. |

| Event | When |
| --- | --- |
| `@change` | It was let go after a drag, or a key or the wheel moved it. |
| `@drag-value` | It is being dragged: the number now. |

What is inside it is its content.
