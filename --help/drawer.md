# Drawer

A panel that slides over the page from the side. For a side column that stays, use [layout](layout.md).

<div class="demo" data-demo="drawer-basic" data-title="From the side" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/drawer-basic.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub left: bool,
    pub right: bool,
}
</rscript>

<template title="From the side" height="320">
    <row class="p-6 gap-3">
        <btn label="Menu" icon="menu" @click="page.left = true" />
        <btn label="Details" outline @click="page.right = true" />
        <drawer v-model="page.left" width="220" swipe-open>
            <list padding>
                <item clickable @click="page.left = false"><item-label label="Inbox" /></item>
                <item clickable @click="page.left = false"><item-label label="Settings" /></item>
            </list>
        </drawer>
        <drawer v-model="page.right" side="right" width="220">
            <col class="p-5"><text class="body">Click outside, or press Esc, to close it.</text></col>
        </drawer>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="From the side" height="320">
    <row class="p-6 gap-3">
        <btn label="Menu" icon="menu" @click="page.left = true" />
        <btn label="Details" outline @click="page.right = true" />
        <drawer v-model="page.left" width="220" swipe-open>
            <list padding>
                <item clickable @click="page.left = false"><item-label label="Inbox" /></item>
                <item clickable @click="page.left = false"><item-label label="Settings" /></item>
            </list>
        </drawer>
        <drawer v-model="page.right" side="right" width="220">
            <col class="p-5"><text class="body">Click outside, or press Esc, to close it.</text></col>
        </drawer>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub left: bool,
    pub right: bool,
}
```

</div>

</div>

In a narrow window it leaves a strip of the page in sight, so that a click there closes it.

## By a finger

A finger pushes it out of the window again, on it or beside it, but not if it is `persistent` or has `no-swipe-close`. With `swipe-open`, a finger that comes from the edge of the window pulls it in too. That is not on by itself, because many drawers show what was chosen on the page and have nothing to show before. The mouse does neither. A button that opens it is still needed, for the mouse, the keyboard and screen readers.

`@open` and `@close` run when it came and when it went, whatever did that.

## API

### `<drawer>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `side` | text | `left` | `left` or `right`. |
| `width` | text | `300` | Its width, in pixels. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. |
| `bordered` | yes or no | yes | A line around it. |
| `elevated` | yes or no | no | A shadow over the page. |
| `swipe-open` | yes or no | no | A finger that comes from its edge of the window pulls it in. Only one of a page on each side can have that. |
| `no-swipe-close` | yes or no | no | A finger doesn't push it out again. |

| Event | When |
| --- | --- |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
