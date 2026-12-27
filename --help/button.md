# Button

A button runs an action when it is clicked, or with Enter or Space while it has the focus.

## Kinds

Use one filled button for the main action of a page. `outline` and `flat` are for the others. `rounded` and `square` change its corners.

<div class="demo" data-demo="btn-basic" data-title="Buttons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-basic.rui">
<div class="demo-stage" style="height:224px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub clicks: u32,
}
</rscript>

<template title="Buttons" height="224">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap items-center">
            <btn label="Standard" @click="page.clicks += 1" />
            <btn label="Unelevated" unelevated @click="page.clicks += 1" />
            <btn label="Outline" outline @click="page.clicks += 1" />
            <btn label="Flat" flat @click="page.clicks += 1" />
            <btn label="Rounded" rounded @click="page.clicks += 1" />
            <btn label="Square" square @click="page.clicks += 1" />
        </row>
        <text class="text-sm text-muted">Clicked {{ page.clicks }} times</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Buttons" height="224">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap items-center">
            <btn label="Standard" @click="page.clicks += 1" />
            <btn label="Unelevated" unelevated @click="page.clicks += 1" />
            <btn label="Outline" outline @click="page.clicks += 1" />
            <btn label="Flat" flat @click="page.clicks += 1" />
            <btn label="Rounded" rounded @click="page.clicks += 1" />
            <btn label="Square" square @click="page.clicks += 1" />
        </row>
        <text class="text-sm text-muted">Clicked {{ page.clicks }} times</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub clicks: u32,
}
```

</div>

</div>

## Colors

`color` takes the name of a token, or any color. When it is a light or dark one of your own, set `text-color` too.

<div class="demo" data-demo="btn-colors" data-title="Colors" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-colors.rui">
<div class="demo-stage" style="height:192px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Colors" height="192">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Primary" />
        <btn label="Secondary" color="secondary" />
        <btn label="Positive" color="positive" />
        <btn label="Negative" color="negative" />
        <btn label="Warning" color="warning" />
        <btn label="Your own" color="#f472b6" text-color="#2b0a1b" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Colors" height="192">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Primary" />
        <btn label="Secondary" color="secondary" />
        <btn label="Positive" color="positive" />
        <btn label="Negative" color="negative" />
        <btn label="Warning" color="warning" />
        <btn label="Your own" color="#f472b6" text-color="#2b0a1b" />
    </row>
</template>
```

</div>

</div>

## Sizes

`size` goes from `xs` to `xl`. `dense` takes away the space around the text, for toolbars and tables.

<div class="demo" data-demo="btn-sizes" data-title="Sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-sizes.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Sizes" height="200">
    <row class="p-6 gap-3 items-center flex-wrap">
        <btn label="Extra small" size="xs" />
        <btn label="Small" size="sm" />
        <btn label="Medium" />
        <btn label="Large" size="lg" />
        <btn label="Extra large" size="xl" />
        <btn label="Dense" dense />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sizes" height="200">
    <row class="p-6 gap-3 items-center flex-wrap">
        <btn label="Extra small" size="xs" />
        <btn label="Small" size="sm" />
        <btn label="Medium" />
        <btn label="Large" size="lg" />
        <btn label="Extra large" size="xl" />
        <btn label="Dense" dense />
    </row>
</template>
```

</div>

</div>

## Icons

`icon` goes in front of the text and `icon-right` behind it. A `round` button has only an icon, so tell screen readers what it does with `aria-label`. `stack` puts the icon over the text.

<div class="demo" data-demo="btn-icons" data-title="Icons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-icons.rui">
<div class="demo-stage" style="height:158px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Icons" height="158">
    <row class="p-6 gap-3 items-center flex-wrap">
        <btn icon="add" label="New note" />
        <btn icon-right="chevron_right" label="Next" outline />
        <btn icon="mail" label="Inbox" stack flat />
        <btn icon="search" round aria-label="Search" />
        <btn icon="edit" round flat aria-label="Edit" />
        <btn icon="delete" round color="negative" aria-label="Delete" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons" height="158">
    <row class="p-6 gap-3 items-center flex-wrap">
        <btn icon="add" label="New note" />
        <btn icon-right="chevron_right" label="Next" outline />
        <btn icon="mail" label="Inbox" stack flat />
        <btn icon="search" round aria-label="Search" />
        <btn icon="edit" round flat aria-label="Edit" />
        <btn icon="delete" round color="negative" aria-label="Delete" />
    </row>
</template>
```

</div>

</div>

## Loading and disabled

Bind `:loading` to a field of your store. While it is true the button spins and ignores clicks, so nothing is sent twice.

<div class="demo" data-demo="btn-loading" data-title="Loading and disabled" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-loading.rui">
<div class="demo-stage" style="height:120px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub saving: bool,
}
</rscript>

<template title="Loading and disabled" height="120">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap">
            <btn label="Save" :loading="page.saving" @click="page.saving = true" />
            <btn label="Stop" flat :disable="!page.saving" @click="page.saving = false" />
            <btn label="Disabled" disable />
        </row>
        <text class="text-sm text-muted">{{ page.saving ? 'Saving. A loading button ignores clicks.' : 'Press Save.' }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Loading and disabled" height="120">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap">
            <btn label="Save" :loading="page.saving" @click="page.saving = true" />
            <btn label="Stop" flat :disable="!page.saving" @click="page.saving = false" />
            <btn label="Disabled" disable />
        </row>
        <text class="text-sm text-muted">{{ page.saving ? 'Saving. A loading button ignores clicks.' : 'Press Save.' }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub saving: bool,
}
```

</div>

</div>

## How far it is

With `percentage`, from 0 to 100, a button that is loading fills up. The `#loading` slot replaces the spinner.

<div class="demo" data-demo="btn-percentage" data-title="How far it is" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-percentage.rui">
<div class="demo-stage" style="height:178px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub done: u32,
}
</rscript>

<template title="How far it is" height="178">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Uploading" loading :percentage="page.done" />
        <btn label="In your own words" loading outline>
            <template #loading><text class="text-sm text-text">{{ page.done }}%</text></template>
        </btn>
        <btn label="More" flat @click="page.done = page.done >= 100 ? 0 : page.done + 20" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="How far it is" height="178">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Uploading" loading :percentage="page.done" />
        <btn label="In your own words" loading outline>
            <template #loading><text class="text-sm text-text">{{ page.done }}%</text></template>
        </btn>
        <btn label="More" flat @click="page.done = page.done >= 100 ? 0 : page.done + 20" />
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 40)]
    pub done: u32,
}
```

</div>

</div>

## Links

`href` opens a web page, or a mail to write, in the user's browser or mail program, and tells screen readers that the button is a link. An [`<item>`](list.md) has it too. More about it in [Links](../helpers.md#links).

<div class="demo" data-demo="btn-href" data-title="Links" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-href.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Links" height="220">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap items-center">
            <btn href="https://quasar.dev" label="Quasar's website" icon-right="external-link" />
            <btn flat href="mailto:ada@example.org?subject=Hello" label="Write to Ada" icon="mail" />
        </row>
        <list bordered class="w-full max-w-80">
            <item href="https://www.rust-lang.org"><item-section><item-label label="Rust" /></item-section><item-section side><icon name="external-link" class="text-xs text-muted" /></item-section></item>
        </list>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Links" height="220">
    <col class="p-6 gap-4">
        <row class="gap-3 flex-wrap items-center">
            <btn href="https://quasar.dev" label="Quasar's website" icon-right="external-link" />
            <btn flat href="mailto:ada@example.org?subject=Hello" label="Write to Ada" icon="mail" />
        </row>
        <list bordered class="w-full max-w-80">
            <item href="https://www.rust-lang.org"><item-section><item-label label="Rust" /></item-section><item-section side><icon name="external-link" class="text-xs text-muted" /></item-section></item>
        </list>
    </col>
</template>
```

</div>

</div>

## Width

A button is as wide as what is on it, and never wider than the window. `spread` makes it as wide as there is room for, and `align` says where its text goes then. A long label takes more lines, or ends in dots with `no-wrap`. Your own classes win over the button's.

<div class="demo" data-demo="btn-width" data-title="Width" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-width.rui">
<div class="demo-stage" style="height:296px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Width" height="296">
    <col class="p-6 gap-3">
        <btn label="As wide as there is room for" spread />
        <btn label="Text at the left" align="left" spread outline />
        <btn label="At both ends" icon-right="chevron_right" align="between" spread outline />
        <btn label="A long label on one line ends in dots where it doesn't fit in the window" no-wrap outline />
        <btn label="Your own class" class="w-60" outline />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Width" height="296">
    <col class="p-6 gap-3">
        <btn label="As wide as there is room for" spread />
        <btn label="Text at the left" align="left" spread outline />
        <btn label="At both ends" icon-right="chevron_right" align="between" spread outline />
        <btn label="A long label on one line ends in dots where it doesn't fit in the window" no-wrap outline />
        <btn label="Your own class" class="w-60" outline />
    </col>
</template>
```

</div>

</div>

## Your own content

What is inside the button goes behind its label.

<div class="demo" data-demo="btn-slot" data-title="Your own content" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/buttons/btn-slot.rui">
<div class="demo-stage" style="height:140px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Your own content" height="140">
    <row class="p-6 gap-3 flex-wrap">
        <btn outline aria-label="Profile of Ada">
            <avatar label="Ada Lovelace" size="xs" />
            <text class="text-sm text-text">Ada</text>
        </btn>
        <btn label="Search" flat><kbd label="Ctrl K" /></btn>
        <btn label="Inbox"><badge label="3" floating color="negative" /></btn>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Your own content" height="140">
    <row class="p-6 gap-3 flex-wrap">
        <btn outline aria-label="Profile of Ada">
            <avatar label="Ada Lovelace" size="xs" />
            <text class="text-sm text-text">Ada</text>
        </btn>
        <btn label="Search" flat><kbd label="Ctrl K" /></btn>
        <btn label="Inbox"><badge label="3" floating color="negative" /></btn>
    </row>
</template>
```

</div>

</div>

## API

### `<btn>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | The text on it. |
| `type` | text | `button` | `submit` or `reset` in a `<form>`: what a click does there, after `@click`. |
| `href` | text | none | A link that a click opens in the browser, after `@click`: `https:`, `http:`, `mailto:` or `tel:`. |
| `icon` | text | none | An icon in front of the text. |
| `icon-right` | text | none | An icon after the text. |
| `color` | color | `primary` | Its color: a token's name, or any color. If not given, that of the `<btn-group>` around it. |
| `text-color` | color | `on-primary` | The color of what is on it. If not given, that of the `<btn-group>` around it. |
| `flat` | yes or no | no | No fill and no border. If not given, that of the `<btn-group>` around it. |
| `outline` | yes or no | no | Only a border, not filled. If not given, that of the `<btn-group>` around it. |
| `unelevated` | yes or no | no | Stays in place when pointed at. If not given, that of the `<btn-group>` around it. |
| `rounded` | yes or no | no | Fully round ends. |
| `round` | yes or no | no | A circle, for an icon alone. |
| `square` | yes or no | no | Without round corners. |
| `dense` | yes or no | no | Less space around it. If not given, that of the `<btn-group>` around it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. If not given, that of the `<btn-group>` around it. |
| `align` | text | `center` | Where what is on it goes when it is wider: `left`, `center`, `right`, `between`, `around` or `evenly`. |
| `stack` | yes or no | no | The icon over the text. If not given, that of the `<btn-group>` around it. |
| `no-wrap` | yes or no | no | Keeps the text on one line, ending in `…` where it doesn't fit. |
| `stretch` | yes or no | no | As high as the row it is in. |
| `spread` | yes or no | no | As wide as there is room for. If not given, that of the `<btn-group>` around it. |
| `vertical` | yes or no | no | A `<btn-group vertical>` sets it: as wide as the others in it. If not given, that of the `<btn-group>` around it. |
| `joined` | yes or no | no | A `<btn-group>` sets it: an `outline` one shares its edge with the button before it. If not given, that of the `<btn-group>` around it. |
| `loading` | yes or no | no | Shows a spinner and ignores clicks. |
| `percentage` | number | none | While it is `loading`: how much is done, from 0 to 100. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. If not given, that of the `<btn-group>` around it. |

What is inside it is its content; it also has the slots `#loading`.
