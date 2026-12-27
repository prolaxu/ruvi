# Tabs

Shows one of several panels. Tabs and panels have the same `v-model`, a `String` with the name of the open one.

<div class="demo" data-demo="tabs-basic" data-title="Tabs" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/tabs-basic.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "mail")]
    pub tab: String,
}
</rscript>

<template title="Tabs" height="200">
    <col class="p-6 gap-4">
        <tabs>
            <tab v-model="page.tab" name="mail" label="Mail" />
            <tab v-model="page.tab" name="alarms" label="Alarms" />
            <tab v-model="page.tab" name="films" label="Films" />
        </tabs>
        <tab-panel v-model="page.tab" name="mail"><text class="body">No new mail.</text></tab-panel>
        <tab-panel v-model="page.tab" name="alarms"><text class="body">One at 7:00.</text></tab-panel>
        <tab-panel v-model="page.tab" name="films"><text class="body">Nothing tonight.</text></tab-panel>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Tabs" height="200">
    <col class="p-6 gap-4">
        <tabs>
            <tab v-model="page.tab" name="mail" label="Mail" />
            <tab v-model="page.tab" name="alarms" label="Alarms" />
            <tab v-model="page.tab" name="films" label="Films" />
        </tabs>
        <tab-panel v-model="page.tab" name="mail"><text class="body">No new mail.</text></tab-panel>
        <tab-panel v-model="page.tab" name="alarms"><text class="body">One at 7:00.</text></tab-panel>
        <tab-panel v-model="page.tab" name="films"><text class="body">Nothing tonight.</text></tab-panel>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "mail")]
    pub tab: String,
}
```

</div>

</div>

Without room for all of them they go on another line. With `scroll` they stay on one, and it scrolls sideways. What is set on `<tabs>`, like `dense` or `active-color`, is the same for all in it.

<div class="demo" data-demo="tabs-scroll" data-title="Icons, a dot, and more than fit" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/tabs-scroll.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "mail")]
    pub tab: String,
}
</rscript>

<template title="Icons, a dot, and more than fit" height="230">
    <col class="p-6 gap-6">
        <tabs align="justify">
            <tab v-model="page.tab" name="mail" label="Mail" icon="mail" alert />
            <tab v-model="page.tab" name="files" label="Files" icon="folder" />
        </tabs>
        <tabs scroll inline-label active-color="positive">
            <tab v-model="page.tab" name="mail" label="Mail" icon="mail" />
            <tab v-model="page.tab" name="files" label="Files" icon="folder" />
            <tab v-model="page.tab" name="photos" label="Photos" icon="image" />
            <tab v-model="page.tab" name="music" label="Music" icon="music" />
            <tab v-model="page.tab" name="off" label="Not yet" disable />
        </tabs>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons, a dot, and more than fit" height="230">
    <col class="p-6 gap-6">
        <tabs align="justify">
            <tab v-model="page.tab" name="mail" label="Mail" icon="mail" alert />
            <tab v-model="page.tab" name="files" label="Files" icon="folder" />
        </tabs>
        <tabs scroll inline-label active-color="positive">
            <tab v-model="page.tab" name="mail" label="Mail" icon="mail" />
            <tab v-model="page.tab" name="files" label="Files" icon="folder" />
            <tab v-model="page.tab" name="photos" label="Photos" icon="image" />
            <tab v-model="page.tab" name="music" label="Music" icon="music" />
            <tab v-model="page.tab" name="off" label="Not yet" disable />
        </tabs>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "mail")]
    pub tab: String,
}
```

</div>

</div>

<div class="demo" data-demo="tabs-vertical" data-title="Beside the panels" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/tabs-vertical.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "me")]
    pub tab: String,
}
</rscript>

<template title="Beside the panels" height="210">
    <row class="p-6 gap-5 items-start">
        <tabs vertical>
            <tab v-model="page.tab" name="me" label="Account" />
            <tab v-model="page.tab" name="look" label="Look" />
            <tab v-model="page.tab" name="keys" label="Keys" />
        </tabs>
        <col>
            <tab-panel v-model="page.tab" name="me"><text class="body">Your name.</text></tab-panel>
            <tab-panel v-model="page.tab" name="look"><text class="body">Dark or light.</text></tab-panel>
            <tab-panel v-model="page.tab" name="keys"><text class="body">Ctrl+S saves.</text></tab-panel>
        </col>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Beside the panels" height="210">
    <row class="p-6 gap-5 items-start">
        <tabs vertical>
            <tab v-model="page.tab" name="me" label="Account" />
            <tab v-model="page.tab" name="look" label="Look" />
            <tab v-model="page.tab" name="keys" label="Keys" />
        </tabs>
        <col>
            <tab-panel v-model="page.tab" name="me"><text class="body">Your name.</text></tab-panel>
            <tab-panel v-model="page.tab" name="look"><text class="body">Dark or light.</text></tab-panel>
            <tab-panel v-model="page.tab" name="keys"><text class="body">Ctrl+S saves.</text></tab-panel>
        </col>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "me")]
    pub tab: String,
}
```

</div>

</div>

## API

### `<tabs>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `align` | text | `left` | `left`, `center`, `right`, or `justify`: all as wide, over the whole width. |
| `vertical` | yes or no | no | Above each other, for beside the panels. |
| `dense` | yes or no | no | Less space around each. |
| `inline-label` | yes or no | no | Icons before the labels, not above them. |
| `narrow-indicator` | yes or no | no | The line is as wide as the label, not as the tab. |
| `scroll` | yes or no | no | One line that scrolls sideways when there is no room, instead of wrapping. |
| `active-color` | color | none | The color of the open tab, instead of each tab's own. |
| `indicator-color` | color | none | The color of the line at the open tab. |

What is inside it is its content.

### `<tab>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The name of the open tab. |
| `name` | text | **needed** | What it sets `model` to. |
| `label` | text | none | The text on it. |
| `icon` | text | none | An icon above the label, or before it with `inline-label`. |
| `color` | color | `primary` | Its color while it is open: a token's name, or any color. |
| `alert` | yes or no | no | A dot in the corner: something is new there. |
| `alert-color` | color | `negative` | The color of that dot. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `dense` | yes or no | no | Less space around it. Usually given to the `<tabs>`, for all. If not given, that of the `<tabs>` around it. |
| `inline-label` | yes or no | no | The icon before the label. Usually given to the `<tabs>`. If not given, that of the `<tabs>` around it. |
| `narrow-indicator` | yes or no | no | The line is as wide as the label. Usually given to the `<tabs>`. If not given, that of the `<tabs>` around it. |
| `vertical` | yes or no | no | Its line is at its side. Comes from the `<tabs>`. If not given, that of the `<tabs>` around it. |
| `align` | text | `left` | `justify` shares the width. Comes from the `<tabs>`. If not given, that of the `<tabs>` around it. |
| `active-color` | color | none | Its color while it is open, before `color`. Comes from the `<tabs>`. If not given, that of the `<tabs>` around it. |
| `indicator-color` | color | none | The color of its line. Usually given to the `<tabs>`. If not given, that of the `<tabs>` around it. |

What is inside it is its content.

### `<tab-panel>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The name of the open tab. |
| `name` | text | **needed** | The tab it belongs to. |

What is inside it is its content.
