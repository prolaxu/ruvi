# Color picker

Picks a color by hue, saturation and brightness, from swatches, or typed as `#rrggbb`. The value is a `ruvi::Color`.

<div class="demo" data-demo="color-picker-basic" data-title="A color" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/color-picker-basic.rui">
<div class="demo-stage" style="height:460px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ruvi::color::hex("#8b9bff"))]
    pub accent: ruvi::Color,
}
</rscript>

<template title="A color" height="460">
    <col class="p-6 gap-4">
        <color-picker v-model="page.accent" label="Accent" />
        <row class="gap-3">
            <btn label="In that color" :color="page.accent" />
            <btn label="Outline" outline :color="page.accent" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A color" height="460">
    <col class="p-6 gap-4">
        <color-picker v-model="page.accent" label="Accent" />
        <row class="gap-3">
            <btn label="In that color" :color="page.accent" />
            <btn label="Outline" outline :color="page.accent" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ruvi::color::hex("#8b9bff"))]
    pub accent: ruvi::Color,
}
```

</div>

</div>

## A color you can see through

`format-model="hexa"` also asks how opaque it is.

<div class="demo" data-demo="color-picker-alpha" data-title="A color you can see through" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/color-picker-alpha.rui">
<div class="demo-stage" style="height:560px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ruvi::color::hex("#8b9bff80"))]
    pub tint: ruvi::Color,
}
</rscript>

<template title="A color you can see through" height="560">
    <col class="p-6 gap-4">
        <color-picker v-model="page.tint" label="Tint" format-model="hexa" outlined />
        <box class="h-10 rounded-lg" :bg="page.tint" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A color you can see through" height="560">
    <col class="p-6 gap-4">
        <color-picker v-model="page.tint" label="Tint" format-model="hexa" outlined />
        <box class="h-10 rounded-lg" :bg="page.tint" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ruvi::color::hex("#8b9bff80"))]
    pub tint: ruvi::Color,
}
```

</div>

</div>

## API

### `<color-picker>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | color | **needed** | The color. |
| `label` | text | none | What it is for, inside the field. |
| `format-model` | text | `hex` | `hex`, or `hexa` to pick how opaque it is too. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it is open. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `label-color` | color | `muted` | The color of the label while it isn't open. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it is open. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `readonly` | yes or no | no | Only shows it: it can't be opened. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
