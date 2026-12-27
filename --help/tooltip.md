# Tooltip

A few words about the element it is in, shown while the pointer or the keyboard is on it, and after a long press with a finger. Nothing on the page says that it is there, so don't put anything in it that one has to know.

<div class="demo" data-demo="tooltip-basic" data-title="Point at a button" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/tooltip-basic.rui">
<div class="demo-stage" style="height:150px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Point at a button" height="150">
    <row class="p-6 pt-14 gap-3">
        <box class="w-fit"><btn label="Save" /><tooltip text="Ctrl+S" /></box>
        <box class="w-fit"><btn label="Open" outline /><tooltip text="Ctrl+O" :above="false" /></box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Point at a button" height="150">
    <row class="p-6 pt-14 gap-3">
        <box class="w-fit"><btn label="Save" /><tooltip text="Ctrl+S" /></box>
        <box class="w-fit"><btn label="Open" outline /><tooltip text="Ctrl+O" :above="false" /></box>
    </row>
</template>
```

</div>

</div>

It is above its box, or on another `side`, and goes to the other one when there is no room. More than a line of text goes inside it; that has colors of its own, so give it one that fits, like `text-bg`.

<div class="demo" data-demo="tooltip-sides" data-title="On every side" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/tooltip-sides.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 41)]
    pub free: i32,
}
</rscript>

<template title="On every side" height="190">
    <row class="px-20 py-16 gap-3 flex-wrap">
        <box class="w-fit"><btn label="Left" outline dense /><tooltip side="left" text="Left" /></box>
        <box class="w-fit"><btn label="Above" outline dense /><tooltip align="center" text="Above it" /></box>
        <box class="w-fit"><btn label="Right" outline dense /><tooltip side="right" color="primary" text-color="on-primary"><text class="text-xs font-semibold text-on-primary">{{ page.free }} GB free</text></tooltip></box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="On every side" height="190">
    <row class="px-20 py-16 gap-3 flex-wrap">
        <box class="w-fit"><btn label="Left" outline dense /><tooltip side="left" text="Left" /></box>
        <box class="w-fit"><btn label="Above" outline dense /><tooltip align="center" text="Above it" /></box>
        <box class="w-fit"><btn label="Right" outline dense /><tooltip side="right" color="primary" text-color="on-primary"><text class="text-xs font-semibold text-on-primary">{{ page.free }} GB free</text></tooltip></box>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 41)]
    pub free: i32,
}
```

</div>

</div>

`anchor` says the same in Quasar's words: `top`, `bottom` or `center`, and then `left`, `middle` or `right`.

## When it shows

With a `delay`, in milliseconds, it waits until the pointer has rested on its box, unless another one shows already. With a `hide-delay` it stays a little longer. A click, Escape, typing and scrolling take it away. A long press that shows it is no click.

<div class="demo" data-demo="tooltip-delay" data-title="When it shows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/tooltip-delay.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="When it shows" height="190">
    <row class="p-6 pt-16 gap-4 flex-wrap">
        <box class="w-fit">
            <btn outline label="At once" />
            <tooltip anchor="top middle" text="No delay" />
        </box>
        <box class="w-fit">
            <btn outline label="After a moment" />
            <tooltip anchor="top middle" delay="600" hide-delay="200" text="600 ms, and 200 more to go" />
        </box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="When it shows" height="190">
    <row class="p-6 pt-16 gap-4 flex-wrap">
        <box class="w-fit">
            <btn outline label="At once" />
            <tooltip anchor="top middle" text="No delay" />
        </box>
        <box class="w-fit">
            <btn outline label="After a moment" />
            <tooltip anchor="top middle" delay="600" hide-delay="200" text="600 ms, and 200 more to go" />
        </box>
    </row>
</template>
```

</div>

</div>

With `v-model`, or `:model`, it shows as long as that is true, also without the pointer: for a first look around the app. `@open` and `@close` run when it came and when it went.

## API

### `<tooltip>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | no | Shows it as long as this is true, also without the pointer. |
| `text` | text | none | What it says. |
| `above` | yes or no | yes | Above its parent, not below. |
| `side` | text | none | Beside its parent instead: `left` or `right`. |
| `anchor` | text | none | Where it goes, in Quasar's words, instead of `above`, `side` and `align`: `top`, `bottom` or `center` and then `left`, `middle` or `right`. |
| `align` | text | `left` | Which side is in line with its parent's: `left`, `center` or `right`. |
| `offset` | number | `6` | Pixels between it and its parent. |
| `delay` | number | `0` | How many milliseconds the pointer rests on its parent before it shows. |
| `hide-delay` | number | `0` | How many milliseconds it stays after the pointer has left. |
| `color` | color | `text` | Its background. |
| `text-color` | color | `bg` | The color of the text on it. |
| `max-width` | number | `320` | Wider than this, in pixels, its text wraps. |

| Event | When |
| --- | --- |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
