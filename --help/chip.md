# Chip

A small piece of information that can be picked or removed: tags, filters, people.

## Basic

<div class="demo" data-demo="chip-basic" data-title="Chips" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chip-basic.rui">
<div class="demo-stage" style="height:160px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Chips" height="160">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Plain" />
        <chip label="Selected" selected />
        <chip label="Outline" outline color="positive" />
        <chip label="With an icon" icon="star" />
        <chip label="Square" square />
        <chip label="Text color" text-color="warning" />
        <chip label="Disabled" disable />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Chips" height="160">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Plain" />
        <chip label="Selected" selected />
        <chip label="Outline" outline color="positive" />
        <chip label="With an icon" icon="star" />
        <chip label="Square" square />
        <chip label="Text color" text-color="warning" />
        <chip label="Disabled" disable />
    </row>
</template>
```

</div>

</div>

## Sizes

<div class="demo" data-demo="chip-sizes" data-title="Sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chip-sizes.rui">
<div class="demo-stage" style="height:168px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Sizes" height="168">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Extra small" size="xs" />
        <chip label="Small" size="sm" />
        <chip label="Medium" />
        <chip label="Large" size="lg" />
        <chip label="Extra large" size="xl" />
        <chip label="Dense" dense />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sizes" height="168">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Extra small" size="xs" />
        <chip label="Small" size="sm" />
        <chip label="Medium" />
        <chip label="Large" size="lg" />
        <chip label="Extra large" size="xl" />
        <chip label="Dense" dense />
    </row>
</template>
```

</div>

</div>

## Filters

A click sends `click`; `selected` shows whether it is on, and `icon-selected` is its icon while it is.

<div class="demo" data-demo="chip-filter" data-title="Filters" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chip-filter.rui">
<div class="demo-stage" style="height:130px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = true)]
    pub mine: bool,
    #[ruvi(default = true)]
    pub ada: bool,
}
</rscript>

<template title="Filters" height="130">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Open" icon-selected="check" :selected="page.open" @click="page.open = !page.open" />
        <chip label="Mine" icon-selected="check" :selected="page.mine" @click="page.mine = !page.mine" />
        <chip v-model="page.ada" label="Ada" removable><avatar label="Ada" size="xs" /></chip>
        <btn v-if="!page.ada" label="Add Ada" flat dense @click="page.ada = true" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Filters" height="130">
    <row class="p-6 gap-2 flex-wrap items-center">
        <chip label="Open" icon-selected="check" :selected="page.open" @click="page.open = !page.open" />
        <chip label="Mine" icon-selected="check" :selected="page.mine" @click="page.mine = !page.mine" />
        <chip v-model="page.ada" label="Ada" removable><avatar label="Ada" size="xs" /></chip>
        <btn v-if="!page.ada" label="Add Ada" flat dense @click="page.ada = true" />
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
    pub mine: bool,
    #[ruvi(default = true)]
    pub ada: bool,
}
```

</div>

</div>

## Remove

`removable` adds a button that sends `remove`. The chip doesn't go away by itself: your store takes it off the list. With `v-model`, bound to a `bool`, it does.

<div class="demo" data-demo="chip-remove" data-title="Remove and bring back" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chip-remove.rui">
<div class="demo-stage" style="height:160px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 4)]
    pub tags: Vec<Tag>,
}

#[derive(ruvi::Item)]
pub struct Tag {
    pub name: String,
}

impl Page {
    pub fn init(&mut self) {
        let all = ["rust", "gpu", "native", "vue"];
        self.tags = all.map(|t| Tag { name: t.into() }).into();
    }

    pub fn drop_tag(&mut self, i: usize) {
        self.tags.remove(i);
    }
}
</rscript>

<template title="Remove and bring back" height="160">
    <col class="p-6 gap-4">
        <row class="gap-2 flex-wrap">
            <chip v-for="(t, i) in page.tags" :label="t.name" removable @remove="page.drop_tag(i)" />
        </row>
        <btn label="Bring them back" flat dense :disable="page.tags.len == 4" @click="page.init" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Remove and bring back" height="160">
    <col class="p-6 gap-4">
        <row class="gap-2 flex-wrap">
            <chip v-for="(t, i) in page.tags" :label="t.name" removable @remove="page.drop_tag(i)" />
        </row>
        <btn label="Bring them back" flat dense :disable="page.tags.len == 4" @click="page.init" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 4)]
    pub tags: Vec<Tag>,
}

#[derive(ruvi::Item)]
pub struct Tag {
    pub name: String,
}

impl Page {
    pub fn init(&mut self) {
        let all = ["rust", "gpu", "native", "vue"];
        self.tags = all.map(|t| Tag { name: t.into() }).into();
    }

    pub fn drop_tag(&mut self, i: usize) {
        self.tags.remove(i);
    }
}
```

</div>

</div>

## API

### `<chip>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | none | Whether it is there: with `v-model`, its × takes it away. |
| `label` | text | none | The text on it. Where it doesn't fit, it ends in `…`. |
| `icon` | text | none | An icon in front of the text. |
| `icon-right` | text | none | An icon after the text. |
| `icon-selected` | text | none | The icon in front of the text while it is `selected`. |
| `icon-remove` | text | `close` | The icon of the button that removes it. |
| `color` | color | none | Its color while it is `selected`, `primary` unless given, and of the border and the text of an `outline` one: a token's name, or any color. |
| `text-color` | color | none | The color of what is on it. |
| `selected` | yes or no | no | Filled with `color`. |
| `outline` | yes or no | no | Only a border, not filled. |
| `square` | yes or no | no | Corners that are only a little round. |
| `dense` | yes or no | no | Less space around it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `clickable` | yes or no | yes | Answers to the pointer: hover and press. |
| `removable` | yes or no | no | Has a button that sends `remove`. |
| `remove-aria-label` | text | none | What a screen reader calls that button: `Remove` and the label, unless given. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@remove` | Its × was clicked. |

What is inside it is its content.
