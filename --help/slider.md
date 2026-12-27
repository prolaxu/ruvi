# Slider

Picks a number by dragging. The arrow keys move it by a `step`, Page Up and Page Down by a tenth, and Home and End to the ends.

<div class="demo" data-demo="slider-basic" data-title="Sliders" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/slider-basic.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: i32,
    #[ruvi(default = 0.7)]
    pub speed: f32,
}
</rscript>

<template title="Sliders" height="200">
    <col class="p-6 gap-4">
        <slider v-model="page.volume" label="Volume" />
        <slider v-model="page.speed" label="Speed" min="0" max="2" step="0.1" color="positive" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sliders" height="200">
    <col class="p-6 gap-4">
        <slider v-model="page.volume" label="Volume" />
        <slider v-model="page.speed" label="Speed" min="0" max="2" step="0.1" color="positive" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: i32,
    #[ruvi(default = 0.7)]
    pub speed: f32,
}
```

</div>

</div>

## Marks

`markers="20"` puts a mark at every 20 from `min` on, and `marker-labels` their numbers. For marks of your own, `:marks` takes a list whose items have a `value` and a `label`. `label-always` shows the number, or `label-value`, in a bubble at the knob.

A drag goes from step to step. With `:snap="false"` the knob follows the pointer, and goes to the nearest step when it is let go; the value is always at a step.

<div class="demo" data-demo="slider-marks" data-title="Marks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/slider-marks.rui">
<div class="demo-stage" style="height:360px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Mark {
    pub value: f32,
    pub label: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: f32,
    #[ruvi(default = 2)]
    pub speed: f32,
    #[ruvi(max = 3)]
    pub speeds: Vec<Mark>,
    #[ruvi(default = 18)]
    pub heat: f32,
}

impl Page {
    pub fn init(&mut self) {
        let mark = |(value, label): (f32, &str)| Mark {
            value,
            label: label.into(),
        };
        self.speeds = [(1.0, "Slow"), (2.0, "Normal"), (3.0, "Fast")].map(mark).to_vec();
    }
}
</rscript>

<template title="Marks" height="360">
    <col class="p-6 gap-5">
        <slider v-model="page.volume" label="Volume" step="5" markers="20" marker-labels />
        <slider v-model="page.speed" label="Speed" label-value="" min="1" max="3" :marks="page.speeds" />
        <slider v-model="page.heat" label="Heating" label-value="" min="10" max="30" markers="5" marker-labels label-always :snap="false" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Marks" height="360">
    <col class="p-6 gap-5">
        <slider v-model="page.volume" label="Volume" step="5" markers="20" marker-labels />
        <slider v-model="page.speed" label="Speed" label-value="" min="1" max="3" :marks="page.speeds" />
        <slider v-model="page.heat" label="Heating" label-value="" min="10" max="30" markers="5" marker-labels label-always :snap="false" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Mark {
    pub value: f32,
    pub label: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: f32,
    #[ruvi(default = 2)]
    pub speed: f32,
    #[ruvi(max = 3)]
    pub speeds: Vec<Mark>,
    #[ruvi(default = 18)]
    pub heat: f32,
}

impl Page {
    pub fn init(&mut self) {
        let mark = |(value, label): (f32, &str)| Mark {
            value,
            label: label.into(),
        };
        self.speeds = [(1.0, "Slow"), (2.0, "Normal"), (3.0, "Fast")].map(mark).to_vec();
    }
}
```

</div>

</div>

## Limits, direction and size

`inner-min` and `inner-max` keep the value within a part of the track. `@change` runs when the knob is let go or a key moved it, for what shouldn't be done at every step of a drag.

<div class="demo" data-demo="slider-more" data-title="Limits, direction and size" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/slider-more.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: f32,
    #[ruvi(default = 30)]
    pub left: f32,
    #[ruvi(default = 60)]
    pub big: f32,
    pub saved: u32,
}
</rscript>

<template title="Limits, direction and size" height="300">
    <col class="p-6 gap-4">
        <slider v-model="page.volume" label="Volume" :label-value="page.volume + ' dB'" inner-min="10" inner-max="80" @change="page.saved += 1" />
        <slider v-model="page.left" label="From the right" reverse />
        <slider v-model="page.big" label="Bigger" track-size="12" thumb-size="24" color="positive" />
        <text class="text-sm text-muted">Volume saved {{ page.saved }} times</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Limits, direction and size" height="300">
    <col class="p-6 gap-4">
        <slider v-model="page.volume" label="Volume" :label-value="page.volume + ' dB'" inner-min="10" inner-max="80" @change="page.saved += 1" />
        <slider v-model="page.left" label="From the right" reverse />
        <slider v-model="page.big" label="Bigger" track-size="12" thumb-size="24" color="positive" />
        <text class="text-sm text-muted">Volume saved {{ page.saved }} times</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub volume: f32,
    #[ruvi(default = 30)]
    pub left: f32,
    #[ruvi(default = 60)]
    pub big: f32,
    pub saved: u32,
}
```

</div>

</div>

## Upright

A `vertical` slider is as tall as its `length`.

<div class="demo" data-demo="slider-vertical" data-title="Upright" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/slider-vertical.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 60)]
    pub bass: f32,
    #[ruvi(default = 45)]
    pub mid: f32,
    #[ruvi(default = 70)]
    pub high: f32,
}
</rscript>

<template title="Upright" height="260">
    <row class="p-6 gap-6">
        <slider v-model="page.bass" label="Bass" vertical />
        <slider v-model="page.mid" label="Mid" vertical color="info" />
        <slider v-model="page.high" label="High" vertical color="positive" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Upright" height="260">
    <row class="p-6 gap-6">
        <slider v-model="page.bass" label="Bass" vertical />
        <slider v-model="page.mid" label="Mid" vertical color="info" />
        <slider v-model="page.high" label="High" vertical color="positive" />
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 60)]
    pub bass: f32,
    #[ruvi(default = 45)]
    pub mid: f32,
    #[ruvi(default = 70)]
    pub high: f32,
}
```

</div>

</div>

## API

### `<slider>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The number. |
| `min` | number | `0` | The smallest value. |
| `max` | number | `100` | The largest value. |
| `inner-min` | number | none | The smallest it can be set to, on a track that starts lower. |
| `inner-max` | number | none | The largest it can be set to, on a track that goes on. |
| `step` | number | `1` | What values are a multiple of, counted from `min`; 0 for any, and a hundredth of the way for a key. |
| `label` | text | none | What it is for, above it. |
| `label-value` | text | none | Shown next to the label, instead of the number. |
| `markers` | number | `0` | Marks along the track, one every so much from `min` on; 0 for none, and 100 at most. |
| `marker-labels` | yes or no | no | The marks have their number next to them. |
| `marks` | `Option<Vec<_>>` | none | Marks of your own: a list whose items have a `value` and a `label`. |
| `label-always` | yes or no | no | Shows the number in a bubble at the knob. |
| `snap` | yes or no | yes | A drag goes from step to step. Without it the knob follows the pointer, and goes to the nearest step when it is let go. |
| `reverse` | yes or no | no | From the right to the left, or from the top down. |
| `vertical` | yes or no | no | Upright, `length` tall. |
| `length` | number | `160` | How tall it is when it is `vertical`. |
| `color` | color | `primary` | The color of the filled part. |
| `track-color` | color | `track` | The color of the track. |
| `track-size` | number | `6` | How thick the track is. |
| `thumb-color` | color | none | The color of the knob; without it `color` in light mode, and that of text in dark. |
| `thumb-size` | number | `16` | How big the knob is. |
| `dense` | yes or no | no | Less space around it. |
| `readonly` | yes or no | no | Only shows it: no drags, keys or focus. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@change` | It was let go after a drag, or a key moved it. |
