# Slide transition

Content that opens and closes in its height, while what is below it makes room.

<div class="demo" data-demo="slide-transition-basic" data-title="Open and close" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/slide-transition-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub more: bool,
}
</rscript>

<template title="Open and close" height="260">
    <col class="p-6 gap-3">
        <btn :label="page.more ? 'Less' : 'More'" :icon-right="page.more ? 'expand_less' : 'expand_more'" flat @click="page.more = !page.more" />
        <slide-transition :show="page.more">
            <card flat class="w-full p-4 gap-1">
                <text class="font-semibold">The details</text>
                <text class="text-sm text-muted">What is below moves down as this opens, and back up as it closes. Then it is gone altogether.</text>
            </card>
        </slide-transition>
        <text class="text-sm">What is below.</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Open and close" height="260">
    <col class="p-6 gap-3">
        <btn :label="page.more ? 'Less' : 'More'" :icon-right="page.more ? 'expand_less' : 'expand_more'" flat @click="page.more = !page.more" />
        <slide-transition :show="page.more">
            <card flat class="w-full p-4 gap-1">
                <text class="font-semibold">The details</text>
                <text class="text-sm text-muted">What is below moves down as this opens, and back up as it closes. Then it is gone altogether.</text>
            </card>
        </slide-transition>
        <text class="text-sm">What is below.</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub more: bool,
}
```

</div>

</div>

`:show` opens and closes it. While it is closed, what is in it isn't there and costs nothing; `@hidden` runs when it is gone, `@shown` when it is all the way open. If its content gets higher later, it does too, at once. A page that begins with it open shows it so, unless it has `appear`. For people who want less motion it opens and closes at once. It cuts off what is outside of it, so a shadow in it needs some padding around.

For a line to click that opens something there is [expansion item](expansion-item.md).

## API

### `<slide-transition>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `show` | yes or no | no | Whether it is open. |
| `duration` | number | `300` | How long it takes, in milliseconds. |
| `appear` | yes or no | no | It also opens slowly when the page begins with it open. |

| Event | When |
| --- | --- |
| `@shown` | It is all the way open. |
| `@hidden` | It is closed, and what was in it is gone. |

What is inside it is its content.
