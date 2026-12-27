# Splitter

Two panes with a bar between them to drag. The arrow keys move it too; Home and End go to its limits, `min` and `max`.

<div class="demo" data-demo="splitter-basic" data-title="Drag the bar" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/splitter-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 35)]
    pub split: f32,
}
</rscript>

<template title="Drag the bar" height="260">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.split" min="20" max="80">
                <template #before><col class="p-4 h-48"><text class="body">Files</text></col></template>
                <template #after><col class="p-4 h-48"><text class="body">{{ round(page.split) }}% is for the files</text></col></template>
            </splitter>
        </box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Drag the bar" height="260">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.split" min="20" max="80">
                <template #before><col class="p-4 h-48"><text class="body">Files</text></col></template>
                <template #after><col class="p-4 h-48"><text class="body">{{ round(page.split) }}% is for the files</text></col></template>
            </splitter>
        </box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 35)]
    pub split: f32,
}
```

</div>

</div>

## Above each other

`horizontal` puts one pane over the other. Give the splitter a height then.

<div class="demo" data-demo="splitter-horizontal" data-title="Above each other" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/splitter-horizontal.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 60)]
    pub split: f32,
}
</rscript>

<template title="Above each other" height="280">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.split" horizontal class="h-56">
                <template #before><col class="p-4"><text class="body">The code</text></col></template>
                <template #after><col class="p-4"><text class="body">What it printed</text></col></template>
            </splitter>
        </box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Above each other" height="280">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.split" horizontal class="h-56">
                <template #before><col class="p-4"><text class="body">The code</text></col></template>
                <template #after><col class="p-4"><text class="body">What it printed</text></col></template>
            </splitter>
        </box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 60)]
    pub split: f32,
}
```

</div>

</div>

## In pixels

With `unit="px"`, the first pane keeps its width when the window changes. With `reverse`, the second one does. For a grip of your own, fill `<template #separator>`.

<div class="demo" data-demo="splitter-px" data-title="A side pane that keeps its width" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/splitter-px.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 140)]
    pub side: f32,
}
</rscript>

<template title="A side pane that keeps its width" height="260">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.side" unit="px" reverse min="100" max="200" separator-aria-label="Width of the details">
                <template #before><col class="p-4 h-48"><text class="body">The page takes the rest</text></col></template>
                <template #after><col class="p-4 h-48"><text class="body">{{ round(page.side) }} pixels</text></col></template>
            </splitter>
        </box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A side pane that keeps its width" height="260">
    <col class="p-6">
        <box class="rounded-xl border border-line bg-surface">
            <splitter v-model="page.side" unit="px" reverse min="100" max="200" separator-aria-label="Width of the details">
                <template #before><col class="p-4 h-48"><text class="body">The page takes the rest</text></col></template>
                <template #after><col class="p-4 h-48"><text class="body">{{ round(page.side) }} pixels</text></col></template>
            </splitter>
        </box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 140)]
    pub side: f32,
}
```

</div>

</div>

## API

### `<splitter>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The part the first pane has, in `unit`s. |
| `min` | number | `10` | The least that pane gets, in `unit`s. |
| `max` | number | `90` | The most that pane gets, in `unit`s. |
| `disable` | yes or no | no | The bar can't be moved. |
| `horizontal` | yes or no | no | The panes are above each other. |
| `reverse` | yes or no | no | `model` is the size of the second pane. |
| `unit` | text | `%` | `%`, or `px` for a pane that stays as wide when the window doesn't: give `min` and `max` in pixels then. |
| `separator-aria-label` | text | none | What a screen reader calls the bar; "Resize" if not given. |

Slots: `#before`, `#separator`, `#after`.
