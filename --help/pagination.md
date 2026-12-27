# Pagination

Goes through the pages of a long list. For a list that is already in memory, a [virtual list](list.md#thousands-of-rows) needs no pages.

<div class="demo" data-demo="pagination-basic" data-title="Page by page" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/pagination-basic.rui">
<div class="demo-stage" style="height:130px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3)]
    pub at: i32,
}
</rscript>

<template title="Page by page" height="130">
    <col class="p-6 gap-3">
        <pagination v-model="page.at" max="10" />
        <text class="text-sm text-muted">Rows {{ page.at * 20 - 19 }} to {{ page.at * 20 }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Page by page" height="130">
    <col class="p-6 gap-3">
        <pagination v-model="page.at" max="10" />
        <text class="text-sm text-muted">Rows {{ page.at * 20 - 19 }} to {{ page.at * 20 }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3)]
    pub at: i32,
}
```

</div>

</div>

With `max-pages` there is a button for each page near this one, up to 11 in all. `…` is where pages are left out, and goes to the nearest of them. `input` has a field to type the page in.

<div class="demo" data-demo="pagination-numbers" data-title="A button for each page" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/pagination-numbers.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 7)]
    pub at: i32,
}
</rscript>

<template title="A button for each page" height="250">
    <col class="p-6 gap-4">
        <pagination v-model="page.at" max="20" max-pages="5" />
        <pagination v-model="page.at" max="20" max-pages="3" round dense boundary-links color="positive" />
        <pagination v-model="page.at" max="20" input />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A button for each page" height="250">
    <col class="p-6 gap-4">
        <pagination v-model="page.at" max="20" max-pages="5" />
        <pagination v-model="page.at" max="20" max-pages="3" round dense boundary-links color="positive" />
        <pagination v-model="page.at" max="20" input />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 7)]
    pub at: i32,
}
```

</div>

</div>

## API

### `<pagination>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The page, from `min`. |
| `max` | number | **needed** | The last page. |
| `min` | number | `1` | The first page. |
| `max-pages` | number | `0` | How many page buttons there are at most: an odd number up to 11, or 0 for "Page 3 of 10" instead. |
| `boundary-links` | yes or no | no | Buttons to the first and the last page. |
| `direction-links` | yes or no | yes | Buttons to the page before and after. |
| `boundary-numbers` | yes or no | yes | With `max-pages`: always shows the first and the last page. |
| `ellipses` | yes or no | yes | With `max-pages`: "…" where pages are left out. It goes to the nearest of them. |
| `input` | yes or no | no | A field to type the page in, instead of "Page 3 of 10". |
| `color` | color | `primary` | The color of the button of this page. |
| `active-text-color` | color | `on-primary` | The color of the number on it. |
| `round` | yes or no | no | Round buttons. |
| `dense` | yes or no | no | Smaller buttons. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
