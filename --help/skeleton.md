# Skeleton

Gray shapes in the place of what is still loading, so that the page doesn't jump.

<div class="demo" data-demo="skeleton-basic" data-title="While it loads" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/skeleton-basic.rui">
<div class="demo-stage" style="height:140px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub loaded: bool,
}
</rscript>

<template title="While it loads" height="140">
    <col class="p-6 gap-5">
        <row v-if="!page.loaded" class="gap-4 items-center">
            <box class="w-fit"><skeleton kind="circle" width="40" /></box>
            <col class="gap-2"><skeleton width="180" /><skeleton width="120" /></col>
        </row>
        <row v-else class="gap-4 items-center">
            <avatar label="Ada Lovelace" />
            <col><text class="body font-semibold">Ada Lovelace</text><text class="sub">Wrote the first program</text></col>
        </row>
        <btn :label="page.loaded ? 'Load again' : 'Finish loading'" outline dense @click="page.loaded = !page.loaded" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="While it loads" height="140">
    <col class="p-6 gap-5">
        <row v-if="!page.loaded" class="gap-4 items-center">
            <box class="w-fit"><skeleton kind="circle" width="40" /></box>
            <col class="gap-2"><skeleton width="180" /><skeleton width="120" /></col>
        </row>
        <row v-else class="gap-4 items-center">
            <avatar label="Ada Lovelace" />
            <col><text class="body font-semibold">Ada Lovelace</text><text class="sub">Wrote the first program</text></col>
        </row>
        <btn :label="page.loaded ? 'Load again' : 'Finish loading'" outline dense @click="page.loaded = !page.loaded" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub loaded: bool,
}
```

</div>

</div>

## Kinds

Each `kind` is as big as the component it stands for. `width` and `height` change that.

<div class="demo" data-demo="skeleton-kinds" data-title="Kinds" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/skeleton-kinds.rui">
<div class="demo-stage" style="height:348px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Kinds" height="348">
    <col class="p-6 gap-4">
        <row class="gap-3 items-center"><box class="w-10"><skeleton kind="avatar" /></box><col class="gap-2"><skeleton width="70%" /><skeleton width="40%" /></col></row>
        <skeleton kind="rect" />
        <skeleton kind="input" />
        <row class="gap-3 items-center flex-wrap">
            <box class="w-24"><skeleton kind="btn" /></box>
            <box class="w-20"><skeleton kind="chip" /></box>
            <box class="w-12"><skeleton kind="badge" bordered /></box>
            <box class="w-10"><skeleton kind="toggle" still /></box>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Kinds" height="348">
    <col class="p-6 gap-4">
        <row class="gap-3 items-center"><box class="w-10"><skeleton kind="avatar" /></box><col class="gap-2"><skeleton width="70%" /><skeleton width="40%" /></col></row>
        <skeleton kind="rect" />
        <skeleton kind="input" />
        <row class="gap-3 items-center flex-wrap">
            <box class="w-24"><skeleton kind="btn" /></box>
            <box class="w-20"><skeleton kind="chip" /></box>
            <box class="w-12"><skeleton kind="badge" bordered /></box>
            <box class="w-10"><skeleton kind="toggle" still /></box>
        </row>
    </col>
</template>
```

</div>

</div>

## API

### `<skeleton>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `kind` | text | `text` | `text`, `rect` or `circle`, or the size and shape of a component: `btn`, `badge`, `chip`, `avatar`, `input`, `checkbox` or `toggle`. |
| `width` | text | `100%` | Pixels, or a part like `50%`. |
| `height` | number | none | In pixels, if not that of its `kind`. |
| `square` | yes or no | no | Without round corners. |
| `bordered` | yes or no | no | A line around it. |
| `still` | yes or no | no | Doesn't fade in and out. |
