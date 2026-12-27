# Keyboard key

A key, for help texts and menus.

<div class="demo" data-demo="kbd-basic" data-title="Keys" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/kbd-basic.rui">
<div class="demo-stage" style="height:80px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Keys" height="80">
    <row class="p-6 gap-2 items-center">
        <kbd label="Ctrl" />
        <kbd label="Shift" />
        <kbd label="P" />
        <text class="text-sm text-muted">opens the palette</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Keys" height="80">
    <row class="p-6 gap-2 items-center">
        <kbd label="Ctrl" />
        <kbd label="Shift" />
        <kbd label="P" />
        <text class="text-sm text-muted">opens the palette</text>
    </row>
</template>
```

</div>

</div>

## API

### `<kbd>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The name of the key. |
