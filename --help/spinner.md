# Spinner

Something is going on, and nobody knows how long it takes. It stands still for users who turned animations off.

<div class="demo" data-demo="spinner-basic" data-title="Spinners" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/spinner-basic.rui">
<div class="demo-stage" style="height:100px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Spinners" height="100">
    <row class="p-6 gap-6 items-center">
        <spinner />
        <spinner size="36" thickness="4" color="positive" />
        <spinner size="48" thickness="6" color="warning" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Spinners" height="100">
    <row class="p-6 gap-6 items-center">
        <spinner />
        <spinner size="36" thickness="4" color="positive" />
        <spinner size="48" thickness="6" color="warning" />
    </row>
</template>
```

</div>

</div>

## Kinds

Six more, all with `size` and `color`. An app has only those in it that it uses, and none makes it draw while it is scrolled out of sight.

<div class="demo" data-demo="spinner-kinds" data-title="Kinds" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/spinner-kinds.rui">
<div class="demo-stage" style="height:180px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Kinds" height="180">
    <row class="p-6 gap-8 items-center flex-wrap">
        <spinner size="40" />
        <spinner-dots size="40" />
        <spinner-bars size="40" color="info" />
        <spinner-grid size="40" color="secondary" />
        <spinner-ios size="40" color="text" />
        <spinner-puff size="40" color="positive" />
        <spinner-orbit size="40" color="warning" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Kinds" height="180">
    <row class="p-6 gap-8 items-center flex-wrap">
        <spinner size="40" />
        <spinner-dots size="40" />
        <spinner-bars size="40" color="info" />
        <spinner-grid size="40" color="secondary" />
        <spinner-ios size="40" color="text" />
        <spinner-puff size="40" color="positive" />
        <spinner-orbit size="40" color="warning" />
    </row>
</template>
```

</div>

</div>

One of your own is a few boxes with `animate-pulse`, `animate-beat`, `animate-stretch` or `animate-ping`, each a little later with `animate-delay-200`, or a box with an `arc` and `animate-spin`.

## API

### `<spinner>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `thickness` | number | `3` | The width of its line. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-dots>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-bars>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-grid>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-ios>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-puff>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |

### `<spinner-orbit>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `size` | number | `24` | Its width and height, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
