# Stat

A number with what it counts above it, and a `caption` below it.

<div class="demo" data-demo="stat-basic" data-title="Numbers" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/stat-basic.rui">
<div class="demo-stage" style="height:184px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Numbers" height="184">
    <row class="p-6 gap-8 flex-wrap">
        <stat label="Requests" value="1,284" caption="12 more than yesterday" />
        <stat label="Errors" value="3" color="negative" />
        <stat label="Uptime" value="99.98%" color="positive" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Numbers" height="184">
    <row class="p-6 gap-8 flex-wrap">
        <stat label="Requests" value="1,284" caption="12 more than yesterday" />
        <stat label="Errors" value="3" color="negative" />
        <stat label="Uptime" value="99.98%" color="positive" />
    </row>
</template>
```

</div>

</div>

## API

### `<stat>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | What it counts. |
| `value` | text | **needed** | The number, or any text. |
| `caption` | text | none | A smaller line under the number. |
| `color` | color | `text` | The color of the number. |
