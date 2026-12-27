# Number input

A number with a button on each side. It can be typed too, which counts on Enter or when the field is left. Up and Down change it by a `step`. Without `min` and `max` it goes from 0 to 100. The field in your store can be of any number type.

<div class="demo" data-demo="number-input-basic" data-title="Numbers" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/number-input-basic.rui">
<div class="demo-stage" style="height:150px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub tickets: i32,
    #[ruvi(default = 0.5)]
    pub zoom: f32,
}
</rscript>

<template title="Numbers" height="150">
    <col class="p-6 gap-4">
        <number-input v-model="page.tickets" label="Tickets" min="1" max="9" />
        <number-input v-model="page.zoom" label="Zoom" min="0" max="2" step="0.1" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Numbers" height="150">
    <col class="p-6 gap-4">
        <number-input v-model="page.tickets" label="Tickets" min="1" max="9" />
        <number-input v-model="page.zoom" label="Zoom" min="0" max="2" step="0.1" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub tickets: i32,
    #[ruvi(default = 0.5)]
    pub zoom: f32,
}
```

</div>

</div>

## Units

`prefix` and `suffix` say what is counted.

<div class="demo" data-demo="number-input-more" data-title="Units" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/number-input-more.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2.5)]
    pub weight: f32,
    #[ruvi(default = 20)]
    pub price: f32,
}
</rscript>

<template title="Units" height="210">
    <col class="p-6 gap-4">
        <number-input v-model="page.weight" label="Weight" step="0.5" suffix="kg" />
        <number-input v-model="page.price" label="Price" max="500" step="10" prefix="$" dense :error="page.price > 100" />
        <text class="text-sm text-muted">{{ page.price > 100 ? 'That is a lot.' : 'Click a number to type it.' }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Units" height="210">
    <col class="p-6 gap-4">
        <number-input v-model="page.weight" label="Weight" step="0.5" suffix="kg" />
        <number-input v-model="page.price" label="Price" max="500" step="10" prefix="$" dense :error="page.price > 100" />
        <text class="text-sm text-muted">{{ page.price > 100 ? 'That is a lot.' : 'Click a number to type it.' }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2.5)]
    pub weight: f32,
    #[ruvi(default = 20)]
    pub price: f32,
}
```

</div>

</div>

## API

### `<number-input>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The number. |
| `step` | number | `1` | How much one click changes. |
| `min` | number | `0` | The smallest value. |
| `max` | number | `100` | The largest value. |
| `label` | text | none | What it is for. |
| `prefix` | text | none | Text in front of the number, like `$`. |
| `suffix` | text | none | Text after the number, like `kg`. |
| `hint` | text | none | Help, under the field. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `dense` | yes or no | no | Less tall. |
| `readonly` | yes or no | no | Only shows it: it can be copied, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
