# Radio

One of a few choices, all in sight. Those with the same `v-model` belong together. For a list of your store, use an [option group](option-group.md).

<div class="demo" data-demo="radio-basic" data-title="Radio buttons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/radio-basic.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "card")]
    pub pay: String,
}
</rscript>

<template title="Radio buttons" height="190">
    <col class="p-6 gap-2">
        <radio v-model="page.pay" val="card" label="By card" />
        <radio v-model="page.pay" val="bank" label="By bank transfer" />
        <radio v-model="page.pay" val="cash" label="In cash" />
        <text class="text-sm text-muted">Paying with: {{ page.pay }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Radio buttons" height="190">
    <col class="p-6 gap-2">
        <radio v-model="page.pay" val="card" label="By card" />
        <radio v-model="page.pay" val="bank" label="By bank transfer" />
        <radio v-model="page.pay" val="cash" label="In cash" />
        <text class="text-sm text-muted">Paying with: {{ page.pay }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "card")]
    pub pay: String,
}
```

</div>

</div>

## Icons and sizes

The arrow keys go from one to the next.

<div class="demo" data-demo="radio-more" data-title="Icons and sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/radio-more.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "sun")]
    pub sky: String,
}
</rscript>

<template title="Icons and sizes" height="210">
    <col class="p-6 gap-3">
        <radio v-model="page.sky" val="sun" label="Large" size="lg" />
        <radio v-model="page.sky" val="rain" label="Gray until it is picked" :keep-color="false" />
        <radio v-model="page.sky" val="star" label="An icon" checked-icon="star" unchecked-icon="star-half-empty" color="warning" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons and sizes" height="210">
    <col class="p-6 gap-3">
        <radio v-model="page.sky" val="sun" label="Large" size="lg" />
        <radio v-model="page.sky" val="rain" label="Gray until it is picked" :keep-color="false" />
        <radio v-model="page.sky" val="star" label="An icon" checked-icon="star" unchecked-icon="star-half-empty" color="warning" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "sun")]
    pub sky: String,
}
```

</div>

</div>

## API

### `<radio>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The value picked. |
| `val` | text | **needed** | What it sets `model` to. |
| `label` | text | none | The text next to it. |
| `left-label` | yes or no | no | Puts the text in front of it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `keep-color` | yes or no | yes | Keeps the color while it isn't picked; else it is gray then. |
| `checked-icon` | text | none | Shown while it is picked, instead of the circle. |
| `unchecked-icon` | text | none | Shown while it isn't picked, instead of the circle. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `error` | yes or no | no | Something is wrong: a red edge, and `error-message` under the text. |
| `error-message` | text | none | What is wrong. |
| `dense` | yes or no | no | Less space around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

What is inside it is its content.
