# Button dropdown

A button with a menu of its own. It keeps track of whether it is open, so the store only has the actions.

<div class="demo" data-demo="btn-dropdown-basic" data-title="A button with a menu" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-dropdown-basic.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Not exported yet")]
    pub said: String,
}
</rscript>

<template title="A button with a menu" height="220">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap">
            <btn-dropdown label="Export">
                <menu-item icon="description" label="PDF" caption="To print" @click="page.said = 'Exported as PDF'" />
                <menu-item icon="code" label="HTML" caption="For the web" @click="page.said = 'Exported as HTML'" />
            </btn-dropdown>
            <btn-dropdown label="More" outline>
                <menu-item label="Duplicate" @click="page.said = 'Duplicated'" />
                <menu-item label="Delete" color="negative" @click="page.said = 'Deleted'" />
            </btn-dropdown>
        </row>
        <text class="text-sm text-muted">{{ page.said }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A button with a menu" height="220">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap">
            <btn-dropdown label="Export">
                <menu-item icon="description" label="PDF" caption="To print" @click="page.said = 'Exported as PDF'" />
                <menu-item icon="code" label="HTML" caption="For the web" @click="page.said = 'Exported as HTML'" />
            </btn-dropdown>
            <btn-dropdown label="More" outline>
                <menu-item label="Duplicate" @click="page.said = 'Duplicated'" />
                <menu-item label="Delete" color="negative" @click="page.said = 'Deleted'" />
            </btn-dropdown>
        </row>
        <text class="text-sm text-muted">{{ page.said }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Not exported yet")]
    pub said: String,
}
```

</div>

</div>

For a menu under something that isn't a button, use a [menu](menu.md).

With `split`, the button does something itself (`@main`), and only the arrow opens the menu.

<div class="demo" data-demo="btn-dropdown-split" data-title="A button and a menu" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-dropdown-split.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Not sent")]
    pub did: String,
}
</rscript>

<template title="A button and a menu" height="240">
    <row class="p-6 gap-4 items-center flex-wrap">
        <btn-dropdown label="Send" icon="send" split align="right" @main="page.did = 'Sent'">
            <menu-item label="Tomorrow" @click="page.did = 'Tomorrow'" />
            <menu-item label="On Monday" @click="page.did = 'On Monday'" />
        </btn-dropdown>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A button and a menu" height="240">
    <row class="p-6 gap-4 items-center flex-wrap">
        <btn-dropdown label="Send" icon="send" split align="right" @main="page.did = 'Sent'">
            <menu-item label="Tomorrow" @click="page.did = 'Tomorrow'" />
            <menu-item label="On Monday" @click="page.did = 'On Monday'" />
        </btn-dropdown>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Not sent")]
    pub did: String,
}
```

</div>

</div>

It opens and closes by itself. With `v-model` you can do it too, and `@open` and `@close` say when it did.

## API

### `<btn-dropdown>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | no | Whether its menu is open. Without a `v-model` it opens and closes by itself. |
| `label` | text | none | The text on it. |
| `icon` | text | none | An icon in front of the text. |
| `dropdown-icon` | text | `expand_more` | The icon that says there is a menu. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on it. |
| `flat` | yes or no | no | No fill and no border. |
| `outline` | yes or no | no | Only a border, not filled. |
| `rounded` | yes or no | no | Fully round ends. |
| `dense` | yes or no | no | Less space around it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `split` | yes or no | no | Two buttons: one that sends `main`, and an arrow that opens the menu. |
| `loading` | yes or no | no | Shows a spinner and ignores clicks. |
| `above` | yes or no | no | The menu is above it. |
| `align` | text | `left` | Which side of the menu is in line with it: `left`, `center` or `right`. |
| `fit` | yes or no | no | The menu is at least as wide as it. |
| `auto-close` | yes or no | yes | A click in the menu closes it. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close the menu. |
| `disable-main-btn` | yes or no | no | With `split`: the main button can't be used. |
| `disable-dropdown` | yes or no | no | With `split`: the arrow can't be used. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@main` | With `split`: the button beside the arrow was clicked. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
