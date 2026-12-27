# Floating button

The main action of a page, floating over a corner of the window while the page scrolls.

<div class="demo" data-demo="fab-basic" data-title="A floating button" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/fab-basic.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub notes: u32,
}
</rscript>

<template title="A floating button" height="220">
    <col class="p-6 gap-2">
        <text class="h2">Notes</text>
        <text class="text-sm text-muted">{{ page.notes }} notes. The button stays in its corner.</text>
        <fab icon="add" label="New note" @click="page.notes += 1" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A floating button" height="220">
    <col class="p-6 gap-2">
        <text class="h2">Notes</text>
        <text class="text-sm text-muted">{{ page.notes }} notes. The button stays in its corner.</text>
        <fab icon="add" label="New note" @click="page.notes += 1" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub notes: u32,
}
```

</div>

</div>

## With actions

Put `<fab-action>`s inside, and the button opens them. They close after a click, with Esc, or with a click beside them. `v-model` binds whether they are open, `direction` says where they go, and `persistent` keeps them open until one is picked.

<div class="demo" data-demo="fab-actions" data-title="With actions" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/fab-actions.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Open the button")]
    pub did: String,
}
</rscript>

<template title="With actions" height="260">
    <col class="p-6 gap-2">
        <text class="text-sm text-muted">{{ page.did }}</text>
        <fab icon="add" aria-label="New">
            <fab-action icon="person" label="Person" color="secondary" @click="page.did = 'A new person'" />
            <fab-action icon="mail" label="Mail" color="positive" @click="page.did = 'A new mail'" />
        </fab>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="With actions" height="260">
    <col class="p-6 gap-2">
        <text class="text-sm text-muted">{{ page.did }}</text>
        <fab icon="add" aria-label="New">
            <fab-action icon="person" label="Person" color="secondary" @click="page.did = 'A new person'" />
            <fab-action icon="mail" label="Mail" color="positive" @click="page.did = 'A new mail'" />
        </fab>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Open the button")]
    pub did: String,
}
```

</div>

</div>

## Corners and sizes

<div class="demo" data-demo="fab-looks" data-title="Corners and sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/fab-looks.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Corners and sizes" height="220">
    <col class="p-6">
        <fab icon="edit" mini position="top-left" aria-label="Edit" />
        <fab icon="mail" label="Mail" label-position="top" square color="positive" position="top-right" />
        <fab icon="search" outline position="bottom-left" aria-label="Search" />
        <fab icon="add" label="New" unelevated color="secondary" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Corners and sizes" height="220">
    <col class="p-6">
        <fab icon="edit" mini position="top-left" aria-label="Edit" />
        <fab icon="mail" label="Mail" label-position="top" square color="positive" position="top-right" />
        <fab icon="search" outline position="bottom-left" aria-label="Search" />
        <fab icon="add" label="New" unelevated color="secondary" />
    </col>
</template>
```

</div>

</div>

## API

### `<fab>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | no | Whether its actions are open. |
| `icon` | text | **needed** | Its icon. |
| `active-icon` | text | `close` | Its icon while its actions are open. |
| `label` | text | none | Text next to the icon. |
| `label-position` | text | `right` | Where the text is: `right`, `left`, `top` or `bottom` of the icon. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on it. |
| `position` | text | `bottom-right` | The corner: `bottom-right`, `bottom-left`, `top-right` or `top-left`. |
| `direction` | text | none | Where its actions are: `up`, `down`, `left` or `right` of it. Without it, over it at the bottom of the window, and under it at the top. |
| `persistent` | yes or no | no | Esc and a click beside the actions don't close them. |
| `mini` | yes or no | no | Smaller. |
| `square` | yes or no | no | Corners that are only a little round. |
| `outline` | yes or no | no | Only a border, over the color of the page. |
| `unelevated` | yes or no | no | Without a shadow. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@open` | Its actions are open now. |
| `@close` | They aren't open any more, whatever did that. |

What is inside it is its content.

### `<fab-action>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `icon` | text | none | Its icon. |
| `label` | text | none | Text next to the icon. Without one, give it an `aria-label`. |
| `label-position` | text | `right` | `left` or `right` of the icon. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on it. |
| `square` | yes or no | no | Corners that are only a little round. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

What is inside it is its content.
