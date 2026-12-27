# Menu

Opens under the `<box>` it is in, or above when there is no room. A click on an item closes it. The arrow keys, Home and End move through it, and typing goes to the item that starts with those letters.

<div class="demo" data-demo="menu-basic" data-title="A menu" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/menu-basic.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
</rscript>

<template title="A menu" height="280">
    <row class="p-6 gap-4 items-center">
        <box class="w-fit">
            <btn label="File" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open">
                <menu-item icon="edit" label="Rename" @click="page.did = 'Renamed'" />
                <menu-item icon="content_copy" label="Duplicate" @click="page.did = 'Duplicated'" />
                <separator spaced />
                <menu-item icon="delete" label="Delete" color="negative" @click="page.did = 'Deleted'" />
            </menu>
        </box>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A menu" height="280">
    <row class="p-6 gap-4 items-center">
        <box class="w-fit">
            <btn label="File" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open">
                <menu-item icon="edit" label="Rename" @click="page.did = 'Renamed'" />
                <menu-item icon="content_copy" label="Duplicate" @click="page.did = 'Duplicated'" />
                <separator spaced />
                <menu-item icon="delete" label="Delete" color="negative" @click="page.did = 'Deleted'" />
            </menu>
        </box>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
```

</div>

</div>

With `:auto-close="false"` it stays open for more.

<div class="demo" data-demo="menu-stay" data-title="A menu that stays open" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/menu-stay.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = true)]
    pub lines: bool,
    pub wrap: bool,
}
</rscript>

<template title="A menu that stays open" height="250">
    <row class="p-6">
        <box class="w-fit">
            <btn label="View" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open" :auto-close="false" offset="10">
                <menu-item label="Line numbers" :active="page.lines" @click="page.lines = !page.lines"><kbd label="Ctrl+L" /></menu-item>
                <menu-item label="Wrap lines" :active="page.wrap" @click="page.wrap = !page.wrap"><kbd label="Ctrl+W" /></menu-item>
            </menu>
        </box>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A menu that stays open" height="250">
    <row class="p-6">
        <box class="w-fit">
            <btn label="View" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open" :auto-close="false" offset="10">
                <menu-item label="Line numbers" :active="page.lines" @click="page.lines = !page.lines"><kbd label="Ctrl+L" /></menu-item>
                <menu-item label="Wrap lines" :active="page.wrap" @click="page.wrap = !page.wrap"><kbd label="Ctrl+W" /></menu-item>
            </menu>
        </box>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = true)]
    pub lines: bool,
    pub wrap: bool,
}
```

</div>

</div>

## Menus in a menu

What is in the `#menu` of a `<menu-item>` is a menu of its own beside it, as deep as you like. It opens when the pointer rests on the item, with a click or a tap, and with the right arrow or Enter; the left arrow and Esc go back. It may cross other items on the way there. A click on an item in it closes all of them. On a phone, where there is no room beside the item, it opens below.

<div class="demo" data-demo="menu-submenu" data-title="Menus in a menu" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/menu-submenu.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
</rscript>

<template title="Menus in a menu" height="330">
    <row class="p-6 gap-4 items-center">
        <box class="w-fit">
            <btn label="File" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open">
                <menu-item icon="edit" label="Rename" @click="page.did = 'Renamed'" />
                <menu-item icon="send" label="Share">
                    <template #menu>
                        <menu-item label="By mail" @click="page.did = 'Sent by mail'" />
                        <menu-item label="As a link" @click="page.did = 'Copied the link'" />
                        <menu-item label="Export as">
                            <template #menu>
                                <menu-item label="PDF" @click="page.did = 'Exported a PDF'" />
                                <menu-item label="PNG" @click="page.did = 'Exported a PNG'" />
                            </template>
                        </menu-item>
                    </template>
                </menu-item>
                <separator spaced />
                <menu-item icon="delete" label="Delete" color="negative" @click="page.did = 'Deleted'" />
            </menu>
        </box>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Menus in a menu" height="330">
    <row class="p-6 gap-4 items-center">
        <box class="w-fit">
            <btn label="File" outline icon-right="expand_more" @click="page.open = true" />
            <menu v-model="page.open">
                <menu-item icon="edit" label="Rename" @click="page.did = 'Renamed'" />
                <menu-item icon="send" label="Share">
                    <template #menu>
                        <menu-item label="By mail" @click="page.did = 'Sent by mail'" />
                        <menu-item label="As a link" @click="page.did = 'Copied the link'" />
                        <menu-item label="Export as">
                            <template #menu>
                                <menu-item label="PDF" @click="page.did = 'Exported a PDF'" />
                                <menu-item label="PNG" @click="page.did = 'Exported a PNG'" />
                            </template>
                        </menu-item>
                    </template>
                </menu-item>
                <separator spaced />
                <menu-item icon="delete" label="Delete" color="negative" @click="page.did = 'Deleted'" />
            </menu>
        </box>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
```

</div>

</div>

An item with a `#menu` has no `@click`: a click opens its menu.

## Where it opens

`above` opens it over its parent, `align` puts it in line with another side, `offset` is the space between the two and `fit` makes it at least as wide. `persistent` keeps it open after a click outside and Esc.

`@open` and `@close` run when it came and when it went, whatever did that.

## API

### `<menu>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `above` | yes or no | no | Opens above its parent. |
| `align` | text | `left` | Which side is in line with its parent's: `left`, `center` or `right`. |
| `offset` | number | `6` | Pixels between it and its parent. |
| `fit` | yes or no | no | At least as wide as its parent. |
| `auto-close` | yes or no | yes | A click inside closes it. Without, it stays open for more: for checkboxes. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. |
| `max-height` | number | `384` | Higher than this, in pixels, it scrolls. |

| Event | When |
| --- | --- |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.

### `<menu-item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The text on it. |
| `caption` | text | none | A smaller second line. |
| `icon` | text | none | An icon in front of the text. |
| `color` | color | `text` | The color of its text and icon. |
| `active` | yes or no | no | Highlighted: the one that is on. |
| `dense` | yes or no | no | Less space around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `auto-close` | yes or no | yes | Whether a click in its #menu closes that; as the menu it is in, if it doesn't say. If not given, that of the `<menu>` around it. |
| `max-height` | number | `384` | Higher than this, in pixels, its #menu scrolls. |

What is inside it is its content; it also has the slots `#menu`.

A `<submenu>` is what a `#menu` is shown in. In an item of your own, any box that reacts to the pointer, it does the same.

### `<submenu>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `auto-close` | yes or no | yes | A click inside closes it, and the menus it is in. |
| `max-height` | number | `384` | Higher than this, in pixels, it scrolls. |

What is inside it is its content.
