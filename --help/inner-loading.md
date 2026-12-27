# Inner loading

Covers a part of the page while it loads. What is under it can still be seen, but not clicked. For a whole list that isn't there yet, use a [skeleton](skeleton.md).

Put it last in a box, a card or a column: it covers that one.

<div class="demo" data-demo="inner-loading-basic" data-title="Over a card" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/inner-loading-basic.rui">
<div class="demo-stage" style="height:290px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub loading: bool,
}
</rscript>

<template title="Over a card" height="290">
    <col class="p-6 gap-4">
        <card class="overflow-hidden">
            <card-section title="Quarterly numbers" caption="From the server"><text class="text-sm text-muted">What is under the cover can't be clicked.</text></card-section>
            <card-actions><btn label="Open" flat /></card-actions>
            <inner-loading :showing="page.loading" label="Loading" />
        </card>
        <btn :label="page.loading ? 'Finish loading' : 'Load again'" outline dense @click="page.loading = !page.loading" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Over a card" height="290">
    <col class="p-6 gap-4">
        <card class="overflow-hidden">
            <card-section title="Quarterly numbers" caption="From the server"><text class="text-sm text-muted">What is under the cover can't be clicked.</text></card-section>
            <card-actions><btn label="Open" flat /></card-actions>
            <inner-loading :showing="page.loading" label="Loading" />
        </card>
        <btn :label="page.loading ? 'Finish loading' : 'Load again'" outline dense @click="page.loading = !page.loading" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub loading: bool,
}
```

</div>

</div>

What is inside it replaces the spinner:

```html
<inner-loading :showing="page.loading"><text>One moment</text></inner-loading>
```

## API

### `<inner-loading>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `showing` | yes or no | no | Whether it is there. |
| `label` | text | none | The text under the spinner. |
| `size` | number | `42` | The width and height of the spinner, in pixels. |
| `color` | color | `primary` | The color of the spinner: a token's name, or any color. |

What is inside it is its content.
