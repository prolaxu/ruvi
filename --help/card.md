# Card

A surface for things that belong together.

<div class="demo" data-demo="card-basic" data-title="A card" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/card-basic.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub joined: bool,
}
</rscript>

<template title="A card" height="240">
    <col class="p-6">
        <card class="max-w-md">
            <card-section title="Rust meetup" caption="Thursday, 18:30">
                <text class="text-sm text-muted">Three short talks, then food.</text>
            </card-section>
            <card-actions>
                <btn label="Details" flat />
                <btn :label="page.joined ? 'Leave' : 'Join'" :outline="false" @click="page.joined = !page.joined" />
            </card-actions>
        </card>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A card" height="240">
    <col class="p-6">
        <card class="max-w-md">
            <card-section title="Rust meetup" caption="Thursday, 18:30">
                <text class="text-sm text-muted">Three short talks, then food.</text>
            </card-section>
            <card-actions>
                <btn label="Details" flat />
                <btn :label="page.joined ? 'Leave' : 'Join'" :outline="false" @click="page.joined = !page.joined" />
            </card-actions>
        </card>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub joined: bool,
}
```

</div>

</div>

## Looks

<div class="demo" data-demo="card-looks" data-title="Looks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/card/card-looks.rui">
<div class="demo-stage" style="height:276px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Looks" height="276">
    <row class="p-6 gap-4 flex-wrap">
        <card class="min-w-48"><card-section title="Standard" /></card>
        <card class="min-w-48" flat><card-section title="Flat" /></card>
        <card class="min-w-48" square><card-section title="Square" /></card>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks" height="276">
    <row class="p-6 gap-4 flex-wrap">
        <card class="min-w-48"><card-section title="Standard" /></card>
        <card class="min-w-48" flat><card-section title="Flat" /></card>
        <card class="min-w-48" square><card-section title="Square" /></card>
    </row>
</template>
```

</div>

</div>

## Side by side

The parts of a `horizontal` section are next to each other, and below each other in a narrow window. `align` and `vertical` say where the actions go.

<div class="demo" data-demo="card-horizontal" data-title="Side by side" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/card/card-horizontal.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Side by side" height="280">
    <col class="p-6">
        <card>
            <card-section horizontal>
                <card-section title="Ada Lovelace" caption="Wrote the first program" />
                <card-section><text class="text-sm text-muted">On a phone, this part goes below the other.</text></card-section>
            </card-section>
            <card-actions align="between"><btn label="Dismiss" flat /><btn label="Follow" /></card-actions>
        </card>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Side by side" height="280">
    <col class="p-6">
        <card>
            <card-section horizontal>
                <card-section title="Ada Lovelace" caption="Wrote the first program" />
                <card-section><text class="text-sm text-muted">On a phone, this part goes below the other.</text></card-section>
            </card-section>
            <card-actions align="between"><btn label="Dismiss" flat /><btn label="Follow" /></card-actions>
        </card>
    </col>
</template>
```

</div>

</div>

## API

### `<card>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `flat` | yes or no | no | Without a shadow. |
| `bordered` | yes or no | yes | A line around it. |
| `square` | yes or no | no | Without round corners. |

What is inside it is its content.

### `<card-section>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | none | The title. |
| `caption` | text | none | A smaller second line. |
| `horizontal` | yes or no | no | Without padding: what is in it goes side by side, and below each other in a window narrower than 640 px. |

What is inside it is its content.

### `<card-actions>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `align` | text | `right` | `left`, `center` or `right`; side by side also `between`, `around` or `evenly`. |
| `vertical` | yes or no | no | Below each other. |

What is inside it is its content.
