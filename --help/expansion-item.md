# Expansion item

A row that opens to show more. Each one keeps its own state, also in a `v-for`. `default-opened` opens it at the start.

<div class="demo" data-demo="expansion-item-basic" data-title="Open for more" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/expansion-item-basic.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Open for more" height="280">
    <col class="p-6 gap-2">
        <expansion-item label="Network" caption="Wi-Fi and Ethernet">
            <text class="text-sm text-muted">Connected to home.</text>
        </expansion-item>
        <expansion-item label="Sound">
            <text class="text-sm text-muted">Two speakers and a microphone.</text>
        </expansion-item>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Open for more" height="280">
    <col class="p-6 gap-2">
        <expansion-item label="Network" caption="Wi-Fi and Ethernet">
            <text class="text-sm text-muted">Connected to home.</text>
        </expansion-item>
        <expansion-item label="Sound">
            <text class="text-sm text-muted">Two speakers and a microphone.</text>
        </expansion-item>
    </col>
</template>
```

</div>

</div>

## One at a time

With a `v-model`, the page has the state. Written in its two halves, one value says which of them is open.

<div class="demo" data-demo="expansion-item-model" data-title="One at a time" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/expansion-item-model.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "ship")]
    pub at: String,
}
</rscript>

<template title="One at a time" height="330">
    <col class="p-6 gap-2">
        <expansion-item label="Shipping" icon="truck" :model="page.at == 'ship'" @update:model="page.at = $event ? 'ship' : ''">
            <text class="text-sm text-muted">Two days, by train.</text>
        </expansion-item>
        <expansion-item label="Payment" icon="credit-card" :model="page.at == 'pay'" @update:model="page.at = $event ? 'pay' : ''">
            <text class="text-sm text-muted">By card or on delivery.</text>
        </expansion-item>
        <expansion-item label="Gift wrap" icon="gift" disable />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="One at a time" height="330">
    <col class="p-6 gap-2">
        <expansion-item label="Shipping" icon="truck" :model="page.at == 'ship'" @update:model="page.at = $event ? 'ship' : ''">
            <text class="text-sm text-muted">Two days, by train.</text>
        </expansion-item>
        <expansion-item label="Payment" icon="credit-card" :model="page.at == 'pay'" @update:model="page.at = $event ? 'pay' : ''">
            <text class="text-sm text-muted">By card or on delivery.</text>
        </expansion-item>
        <expansion-item label="Gift wrap" icon="gift" disable />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "ship")]
    pub at: String,
}
```

</div>

</div>

## A header of your own

`<template #header>` takes the place of the icon and the texts; `expand-icon` and `expanded-icon` change the arrow.

<div class="demo" data-demo="expansion-item-header" data-title="A header of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/expansion-item-header.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="A header of your own" height="220">
    <col class="p-6 gap-2">
        <expansion-item default-opened expand-icon="add" expanded-icon="minus">
            <template #header>
                <avatar label="AL" size="sm" />
                <item-section><item-label label="Ada Lovelace" /><item-label caption label="Two messages" /></item-section>
            </template>
            <text class="text-sm text-muted">Shall we meet on Thursday?</text>
        </expansion-item>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A header of your own" height="220">
    <col class="p-6 gap-2">
        <expansion-item default-opened expand-icon="add" expanded-icon="minus">
            <template #header>
                <avatar label="AL" size="sm" />
                <item-section><item-label label="Ada Lovelace" /><item-label caption label="Two messages" /></item-section>
            </template>
            <text class="text-sm text-muted">Shall we meet on Thursday?</text>
        </expansion-item>
    </col>
</template>
```

</div>

</div>

## API

### `<expansion-item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | What it is about. |
| `caption` | text | none | A smaller second line. |
| `v-model` | yes or no | none | Whether it is open, if the page is to know. |
| `default-opened` | yes or no | no | Open at the start, without a `v-model`. |
| `icon` | text | none | An icon in front of the text. |
| `dense` | yes or no | no | Less space around it. The list's, if it isn't given. If not given, that of the `<list>` around it. |
| `disable` | yes or no | no | Grayed out: it can't be opened or closed. |
| `expand-icon` | text | `expand_more` | The icon while it is closed. |
| `expanded-icon` | text | `expand_less` | The icon while it is open. |
| `hide-expand-icon` | yes or no | no | Without that icon. |
| `switch-toggle-side` | yes or no | no | That icon goes in front. |
| `content-inset-level` | number | `0` | What is in it starts further in: 1 lines it up with the text next to an icon. |

What is inside it is its content; it also has the slots `#header`.
