# Popover

Like a [menu](menu.md), but clicks inside leave it open: for filters and small forms.

<div class="demo" data-demo="popover-basic" data-title="More than a menu" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/popover-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = true)]
    pub done: bool,
    pub mine: bool,
}
</rscript>

<template title="More than a menu" height="260">
    <row class="p-6">
        <box class="w-fit">
            <btn label="Filter" outline icon="filter" @click="page.open = true" />
            <popover v-model="page.open" width="220">
                <col class="p-3 gap-1">
                    <checkbox v-model="page.done" label="Finished" />
                    <checkbox v-model="page.mine" label="Only mine" />
                </col>
            </popover>
        </box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="More than a menu" height="260">
    <row class="p-6">
        <box class="w-fit">
            <btn label="Filter" outline icon="filter" @click="page.open = true" />
            <popover v-model="page.open" width="220">
                <col class="p-3 gap-1">
                    <checkbox v-model="page.done" label="Finished" />
                    <checkbox v-model="page.mine" label="Only mine" />
                </col>
            </popover>
        </box>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = true)]
    pub done: bool,
    pub mine: bool,
}
```

</div>

</div>

`align` says which side is in line with the box, and `persistent` keeps it open until your code closes it.

`@open` and `@close` run when it came and when it went, whatever did that.

## API

### `<popover>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `above` | yes or no | no | Opens above its parent. |
| `align` | text | `left` | Which side is in line with its parent's: `left`, `center` or `right`. |
| `offset` | number | `6` | Pixels between it and its parent. |
| `fit` | yes or no | no | At least as wide as its parent. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. |
| `width` | text | `280` | Its width, in pixels. |
| `max-height` | number | `384` | Higher than this, in pixels, it scrolls. |

| Event | When |
| --- | --- |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
