# Time

Picks a time of day. The value is text like `14:30`.

<div class="demo" data-demo="time-basic" data-title="A time" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/time-basic.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "14:30")]
    pub at: String,
}
</rscript>

<template title="A time" height="320">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Alarm" step="5" />
        <text class="text-sm text-muted">The store has "{{ page.at }}"</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A time" height="320">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Alarm" step="5" />
        <text class="text-sm text-muted">The store has "{{ page.at }}"</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "14:30")]
    pub at: String,
}
```

</div>

</div>

## Limits and seconds

A time before `min` or after `max` becomes the limit when it is set. With `with-seconds`, the value is like `14:30:15`.

<div class="demo" data-demo="time-limits" data-title="Office hours" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/time-limits.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "09:30:00")]
    pub at: String,
}
</rscript>

<template title="Office hours" height="330">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Call us" min="09:00" max="17:00" with-seconds clearable hint="From 9 to 5" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Office hours" height="330">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Call us" min="09:00" max="17:00" with-seconds clearable hint="From 9 to 5" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "09:30:00")]
    pub at: String,
}
```

</div>

</div>

## AM and PM

`:format24h="false"` asks for 12 hours and AM or PM, and shows the time that way. The value stays `14:30`; [`clock12(text)`](../guide.md#expressions) shows it like the field elsewhere. `now-btn` adds a button that sets the time it is now, in the time zone of the computer.

<div class="demo" data-demo="time-half" data-title="AM and PM" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/time-half.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "14:30")]
    pub at: String,
}
</rscript>

<template title="AM and PM" height="260">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Alarm" :format24h="false" now-btn step="1" />
        <text class="text-sm text-muted">In the store: {{ page.at }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="AM and PM" height="260">
    <col class="p-6 gap-3">
        <time v-model="page.at" label="Alarm" :format24h="false" now-btn step="1" />
        <text class="text-sm text-muted">In the store: {{ page.at }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "14:30")]
    pub at: String,
}
```

</div>

</div>

## API

### `<time>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The time, like `14:30`, or `14:30:15` with `with-seconds`; empty for none. |
| `label` | text | none | What it is for, inside the field. |
| `step` | number | `5` | The minutes between two choices. |
| `min` | text | none | The earliest time, like `09:00`; what is set before it becomes it. |
| `max` | text | none | The latest time. |
| `with-seconds` | yes or no | no | Asks for the seconds too. |
| `format24h` | yes or no | yes | Hours from 0 to 23; without it, 12 hours and AM or PM. The model is the same with both. |
| `now-btn` | yes or no | no | Has a button that sets the time it is now. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it is open. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `clearable` | yes or no | no | Has a button that empties it, while there is something in it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `label-color` | color | `muted` | The color of the label while it isn't open. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it is open. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `readonly` | yes or no | no | Only shows it: it can't be opened. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |
