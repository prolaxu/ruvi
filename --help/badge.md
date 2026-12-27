# Badge

A word or a number about what is next to it. It can't be clicked; for that, use a [chip](chip.md).

<div class="demo" data-demo="badge-basic" data-title="Badges" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/badge-basic.rui">
<div class="demo-stage" style="height:110px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Badges" height="110">
    <row class="p-6 gap-3 items-center flex-wrap">
        <badge label="New" />
        <badge label="Passing" color="positive" />
        <badge label="Failing" color="negative" />
        <badge label="Beta" color="warning" outline />
        <badge label="Plain" color="info" text-color="text" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Badges" height="110">
    <row class="p-6 gap-3 items-center flex-wrap">
        <badge label="New" />
        <badge label="Passing" color="positive" />
        <badge label="Failing" color="negative" />
        <badge label="Beta" color="warning" outline />
        <badge label="Plain" color="info" text-color="text" />
    </row>
</template>
```

</div>

</div>

## Over a corner

A `floating` badge sits on the top right corner of what it is in. A long text ends in dots, or takes more lines with `multi-line`.

<div class="demo" data-demo="badge-floating" data-title="Over a corner" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/badge-floating.rui">
<div class="demo-stage" style="height:90px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3)]
    pub mails: u32,
}
</rscript>

<template title="Over a corner" height="90">
    <row class="p-6 gap-6 items-center">
        <btn label="Inbox" outline @click="page.mails += 1"><badge :label="page.mails" floating color="negative" /></btn>
        <box class="w-fit"><avatar label="Ada Lovelace" /><badge label="2" floating color="positive" /></box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Over a corner" height="90">
    <row class="p-6 gap-6 items-center">
        <btn label="Inbox" outline @click="page.mails += 1"><badge :label="page.mails" floating color="negative" /></btn>
        <box class="w-fit"><avatar label="Ada Lovelace" /><badge label="2" floating color="positive" /></box>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 3)]
    pub mails: u32,
}
```

</div>

</div>

## API

### `<badge>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | The text on it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `text-color` | color | none | The color of what is on it. It is `color` unless given, or `on-primary` on one that floats. |
| `outline` | yes or no | no | Only a border, not filled. |
| `floating` | yes or no | no | Over the top right corner of what it is in, and filled. |
| `transparent` | yes or no | no | Lets a little of what is under it through. |
| `multi-line` | yes or no | no | Long text goes on in a next line, instead of ending in `…`. |

What is inside it is its content.
