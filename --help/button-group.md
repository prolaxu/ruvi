# Button group

Joins buttons that belong together, or lets the user pick one of several.

## Joined buttons

<div class="demo" data-demo="btn-group-basic" data-title="Joined buttons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-group-basic.rui">
<div class="demo-stage" style="height:124px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
</rscript>

<template title="Joined buttons" height="124">
    <row class="p-6 gap-4 items-center flex-wrap">
        <btn-group>
            <btn label="Cut" @click="page.did = 'Cut'" />
            <btn label="Copy" @click="page.did = 'Copied'" />
            <btn label="Paste" @click="page.did = 'Pasted'" />
        </btn-group>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Joined buttons" height="124">
    <row class="p-6 gap-4 items-center flex-wrap">
        <btn-group>
            <btn label="Cut" @click="page.did = 'Cut'" />
            <btn label="Copy" @click="page.did = 'Copied'" />
            <btn label="Paste" @click="page.did = 'Pasted'" />
        </btn-group>
        <text class="text-sm text-muted">{{ page.did }}</text>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Nothing yet")]
    pub did: String,
}
```

</div>

</div>

What you set on the group is the same for all buttons in it: `color`, `size`, `outline`, `disable` and so on. A button's own wins, also `:disable="false"`.

<div class="demo" data-demo="btn-group-looks" data-title="Set once, for all of them" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-group-looks.rui">
<div class="demo-stage" style="height:346px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Set once, for all of them" height="346">
    <col class="p-6 gap-4">
        <btn-group outline color="secondary">
            <btn icon="bold" aria-label="Bold" />
            <btn icon="italic" aria-label="Italic" />
            <btn icon="underline" aria-label="Underlined" />
        </btn-group>
        <btn-group rounded dense color="positive"><btn label="Day" /><btn label="Week" /><btn label="Month" /></btn-group>
        <btn-group spread outline><btn label="Equal" /><btn label="Parts" /></btn-group>
        <btn-group vertical unelevated><btn label="Up" icon="arrow_upward" /><btn label="Down" icon="arrow_downward" /></btn-group>
        <btn-group disable><btn label="All" /><btn label="Disabled" /></btn-group>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Set once, for all of them" height="346">
    <col class="p-6 gap-4">
        <btn-group outline color="secondary">
            <btn icon="bold" aria-label="Bold" />
            <btn icon="italic" aria-label="Italic" />
            <btn icon="underline" aria-label="Underlined" />
        </btn-group>
        <btn-group rounded dense color="positive"><btn label="Day" /><btn label="Week" /><btn label="Month" /></btn-group>
        <btn-group spread outline><btn label="Equal" /><btn label="Parts" /></btn-group>
        <btn-group vertical unelevated><btn label="Up" icon="arrow_upward" /><btn label="Down" icon="arrow_downward" /></btn-group>
        <btn-group disable><btn label="All" /><btn label="Disabled" /></btn-group>
    </col>
</template>
```

</div>

</div>

## One of several

Each `<btn-option>` has the same `v-model`, a `String`. The one whose `value` it has is picked.

<div class="demo" data-demo="btn-toggle-basic" data-title="One of several" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-toggle-basic.rui">
<div class="demo-stage" style="height:120px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "list")]
    pub view: String,
}
</rscript>

<template title="One of several" height="120">
    <col class="p-6 gap-4">
        <btn-toggle>
            <btn-option v-model="page.view" value="list" label="List" />
            <btn-option v-model="page.view" value="grid" label="Grid" />
            <btn-option v-model="page.view" value="map" label="Map" />
        </btn-toggle>
        <text class="text-sm text-muted">Shown as: {{ page.view }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="One of several" height="120">
    <col class="p-6 gap-4">
        <btn-toggle>
            <btn-option v-model="page.view" value="list" label="List" />
            <btn-option v-model="page.view" value="grid" label="Grid" />
            <btn-option v-model="page.view" value="map" label="Map" />
        </btn-toggle>
        <text class="text-sm text-muted">Shown as: {{ page.view }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "list")]
    pub view: String,
}
```

</div>

</div>

`<btn-toggle>` passes what is set on it to its options too. With `clearable`, a click on the picked one gives it up, and the field is empty. With `readonly` it can't be changed, but isn't grayed out.

Its options can come from a list of your store: `<btn-toggle v-model="page.unit" :options="page.units" />`. The items have a `value` and a `label`, or `option-value` and `option-label` name them.

<div class="demo" data-demo="btn-toggle-looks" data-title="Looks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-toggle-looks.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "left")]
    pub align: String,
    #[ruvi(default = "day")]
    pub every: String,
}
</rscript>

<template title="Looks" height="240">
    <col class="p-6 gap-4">
        <btn-toggle flat dense>
            <btn-option v-model="page.align" value="left" label="Left" />
            <btn-option v-model="page.align" value="center" label="Center" />
            <btn-option v-model="page.align" value="right" label="Right" />
        </btn-toggle>
        <btn-toggle spread rounded color="positive">
            <btn-option v-model="page.every" value="day" label="Day" />
            <btn-option v-model="page.every" value="week" label="Week" />
            <btn-option v-model="page.every" value="month" label="Month" disable />
        </btn-toggle>
        <btn-toggle clearable>
            <btn-option v-model="page.every" value="day" label="Click again" />
            <btn-option v-model="page.every" value="week" label="to clear" />
        </btn-toggle>
        <btn-toggle readonly size="sm">
            <btn-option v-model="page.every" value="day" label="Read" />
            <btn-option v-model="page.every" value="week" label="only" />
        </btn-toggle>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks" height="240">
    <col class="p-6 gap-4">
        <btn-toggle flat dense>
            <btn-option v-model="page.align" value="left" label="Left" />
            <btn-option v-model="page.align" value="center" label="Center" />
            <btn-option v-model="page.align" value="right" label="Right" />
        </btn-toggle>
        <btn-toggle spread rounded color="positive">
            <btn-option v-model="page.every" value="day" label="Day" />
            <btn-option v-model="page.every" value="week" label="Week" />
            <btn-option v-model="page.every" value="month" label="Month" disable />
        </btn-toggle>
        <btn-toggle clearable>
            <btn-option v-model="page.every" value="day" label="Click again" />
            <btn-option v-model="page.every" value="week" label="to clear" />
        </btn-toggle>
        <btn-toggle readonly size="sm">
            <btn-option v-model="page.every" value="day" label="Read" />
            <btn-option v-model="page.every" value="week" label="only" />
        </btn-toggle>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "left")]
    pub align: String,
    #[ruvi(default = "day")]
    pub every: String,
}
```

</div>

</div>

## API

### `<btn-group>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `color` | color | `primary` | The color of its buttons: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on them. |
| `flat` | yes or no | no | No fill and no border. |
| `outline` | yes or no | no | Only a border, not filled. |
| `unelevated` | yes or no | no | They stay in place when pointed at. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Without round corners. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `dense` | yes or no | no | Less space around what is on them. |
| `stack` | yes or no | no | The icons over the text. |
| `spread` | yes or no | no | As wide as there is room for, in equal parts. |
| `vertical` | yes or no | no | Below each other, all as wide. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `joined` | yes or no | yes | What tells its buttons that they are in one. |

What is inside it is its content.

### `<btn-toggle>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | none | The value picked, with `options`. |
| `options` | `Option<Vec<_>>` | none | What there is to pick, a list of the store, instead of options written inside. The items have a `value` and a `label`, and may have a bool `disable`. |
| `option-value` | text | none | The field of an option that is its value. Else `value`. |
| `option-label` | text | none | The field of an option that is its text. Else `label`. |
| `option-disable` | text | none | The bool field that grays an option out. Else `disable`, if it has one. |
| `color` | color | `primary` | The color of the one that is picked: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on that one. |
| `flat` | yes or no | no | Without a background and a border of its own. |
| `rounded` | yes or no | no | Fully round ends. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `dense` | yes or no | no | Less space around what is on the options. |
| `stack` | yes or no | no | The icons over the text. |
| `spread` | yes or no | no | As wide as there is room for, in equal parts. |
| `vertical` | yes or no | no | Below each other, all as wide. |
| `clearable` | yes or no | no | The picked one is given up by picking it again: `model` is empty then. |
| `readonly` | yes or no | no | Can't be changed, but isn't grayed out. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@change` | Another one of the `options` is picked. |

What is inside it is its content.

### `<btn-option>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The value picked in the group. |
| `value` | text | **needed** | What it sets `model` to. |
| `label` | text | none | The text on it. |
| `icon` | text | none | An icon in front of the text. |
| `icon-right` | text | none | An icon after the text. |
| `color` | color | `primary` | Its color while it is picked: a token's name, or any color. If not given, that of the `<btn-toggle>` around it. |
| `text-color` | color | `on-primary` | The color of what is on it while it is picked. If not given, that of the `<btn-toggle>` around it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. If not given, that of the `<btn-toggle>` around it. |
| `dense` | yes or no | no | Less space around it. If not given, that of the `<btn-toggle>` around it. |
| `stack` | yes or no | no | The icon over the text. If not given, that of the `<btn-toggle>` around it. |
| `rounded` | yes or no | no | Fully round ends. If not given, that of the `<btn-toggle>` around it. |
| `spread` | yes or no | no | As wide as there is room for. If not given, that of the `<btn-toggle>` around it. |
| `vertical` | yes or no | no | A `<btn-toggle vertical>` sets it: as wide as the others in it. If not given, that of the `<btn-toggle>` around it. |
| `clearable` | yes or no | no | Picked again, it is given up: `model` is empty then. If not given, that of the `<btn-toggle>` around it. |
| `readonly` | yes or no | no | Can't be changed, but isn't grayed out. If not given, that of the `<btn-toggle>` around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. If not given, that of the `<btn-toggle>` around it. |

What is inside it is its content.
