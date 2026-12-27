# Context menu

A menu where the pointer is, opened with a right click, or a long press on a phone.

<div class="demo" data-demo="context-menu-basic" data-title="Right click" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/context-menu-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Right click in here")]
    pub said: String,
}
</rscript>

<template title="Right click" height="260">
    <col class="p-6">
        <box class="h-48 rounded-xl border border-line bg-surface justify-center items-center" @contextmenu="page.open = true">
            <text class="text-sm text-muted text-center">{{ page.said }}</text>
            <context-menu v-model="page.open">
                <menu-item label="Copy" @click="page.said = 'Copied'" />
                <menu-item label="Paste" @click="page.said = 'Pasted'" />
            </context-menu>
        </box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Right click" height="260">
    <col class="p-6">
        <box class="h-48 rounded-xl border border-line bg-surface justify-center items-center" @contextmenu="page.open = true">
            <text class="text-sm text-muted text-center">{{ page.said }}</text>
            <context-menu v-model="page.open">
                <menu-item label="Copy" @click="page.said = 'Copied'" />
                <menu-item label="Paste" @click="page.said = 'Pasted'" />
            </context-menu>
        </box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Right click in here")]
    pub said: String,
}
```

</div>

</div>

Its items can have [menus of their own](menu.md#menus-in-a-menu).

## API

### `<context-menu>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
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
