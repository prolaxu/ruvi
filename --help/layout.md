# Layout and page

The frame of an app: a header, a footer, a drawer at each side, and the page between them. The parts stay in place while the page scrolls. Leave out those you don't need.

<div class="demo" data-demo="layout-basic" data-title="An app&#x27;s frame" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-basic.rui">
<div class="demo-stage" style="height:360px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="An app's frame" height="360">
    <layout drawer-width="160">
        <template #header><toolbar><toolbar-title title="Notes" /><space /><btn label="New" dense /></toolbar></template>
        <template #drawer><col class="p-3"><item active><item-label label="All" /></item><item clickable><item-label label="Starred" /></item></col></template>
        <page>
            <heading title="All notes" sub="The page scrolls; the bars stay" />
            <section title="This week" caption="Two notes"><text class="body">Buy bread. Call Ada.</text></section>
            <section title="Earlier" caption="One note"><text class="body">Learn ruvi.</text></section>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">3 notes</text></box></template>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="An app's frame" height="360">
    <layout drawer-width="160">
        <template #header><toolbar><toolbar-title title="Notes" /><space /><btn label="New" dense /></toolbar></template>
        <template #drawer><col class="p-3"><item active><item-label label="All" /></item><item clickable><item-label label="Starred" /></item></col></template>
        <page>
            <heading title="All notes" sub="The page scrolls; the bars stay" />
            <section title="This week" caption="Two notes"><text class="body">Buy bread. Call Ada.</text></section>
            <section title="Earlier" caption="One note"><text class="body">Learn ruvi.</text></section>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">3 notes</text></box></template>
    </layout>
</template>
```

</div>

</div>

Put it at the outermost place of the window. It is as tall as the window; `container` makes it as tall as what it is in, for one in a card or a dialog.

## Two drawers

What is in `#left` and `#right` goes in drawers beside the page. `v-model:left` and `v-model:right` open and close them, from any button.

<div class="demo" data-demo="layout-drawers" data-title="Two drawers" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-drawers.rui">
<div class="demo-stage" style="height:380px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub left: bool,
    #[ruvi(default = true)]
    pub right: bool,
    pub at: String,
}
</rscript>

<template title="Two drawers" height="380">
    <layout v-model:left="page.left" v-model:right="page.right" bordered
            left-width="150" right-width="170" left-breakpoint="420" right-breakpoint="560">
        <template #header>
            <toolbar>
                <btn flat round dense icon="menu" aria-label="Mailboxes" @click="page.left = !page.left" />
                <toolbar-title title="Mail" />
                <space />
                <btn flat round dense icon="info" aria-label="Details" @click="page.right = !page.right" />
            </toolbar>
        </template>
        <template #left="{ over }">
            <item clickable :active="page.at == ''" @click="page.at = ''; over && page.left = false"><item-label label="Inbox" /></item>
            <item clickable :active="page.at == 'Sent'" @click="page.at = 'Sent'; over && page.left = false"><item-label label="Sent" /></item>
        </template>
        <template #right><text class="label">Details</text><text class="sub">From Ada, this morning.</text></template>
        <page>
            <heading :title="page.at == '' ? 'Inbox' : page.at" sub="Both buttons open and close a drawer" />
            <text class="body">Make this narrower than 560 pixels, and the right drawer lies over the page. Below 420, so does the left one.</text>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">2 messages</text></box></template>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Two drawers" height="380">
    <layout v-model:left="page.left" v-model:right="page.right" bordered
            left-width="150" right-width="170" left-breakpoint="420" right-breakpoint="560">
        <template #header>
            <toolbar>
                <btn flat round dense icon="menu" aria-label="Mailboxes" @click="page.left = !page.left" />
                <toolbar-title title="Mail" />
                <space />
                <btn flat round dense icon="info" aria-label="Details" @click="page.right = !page.right" />
            </toolbar>
        </template>
        <template #left="{ over }">
            <item clickable :active="page.at == ''" @click="page.at = ''; over && page.left = false"><item-label label="Inbox" /></item>
            <item clickable :active="page.at == 'Sent'" @click="page.at = 'Sent'; over && page.left = false"><item-label label="Sent" /></item>
        </template>
        <template #right><text class="label">Details</text><text class="sub">From Ada, this morning.</text></template>
        <page>
            <heading :title="page.at == '' ? 'Inbox' : page.at" sub="Both buttons open and close a drawer" />
            <text class="body">Make this narrower than 560 pixels, and the right drawer lies over the page. Below 420, so does the left one.</text>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">2 messages</text></box></template>
    </layout>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub left: bool,
    #[ruvi(default = true)]
    pub right: bool,
    pub at: String,
}
```

</div>

</div>

Up to a width of 1023 pixels, a drawer closes and then opens over the page, with the rest dimmed: Esc and a click beside it close it, unless it is `persistent`. A finger pulls it in from the edge of the window and pushes it out again; `no-swipe-open` and `no-swipe-close` turn that off. When the window gets wider again, one that was open is back. `left-breakpoint` says at which width that is, for each side its own, going by the width of the layout. `left-behavior="desktop"` never does it, `"mobile"` always, and with `left-overlay` the drawer lies over the page in a wide window too, without dimming it.

A slot knows how it shows: `over` is true while it is over the page, to close it after a click, and `mini` while it shows only icons.

```html
<template #left="{ over }">
    <item clickable @click="nav.to('home'); over && nav.left = false">...</item>
</template>
```

## Icons only

`left-mini` leaves a strip of icons. An `<item>` in it shows its `avatar` section and hides the rest. With `mini-to-overlay`, the whole drawer opens over the page while the pointer is on it.

<div class="demo" data-demo="layout-mini" data-title="A mini drawer" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-mini.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mini: bool,
}
</rscript>

<template title="A mini drawer" height="320">
    <layout :left-mini="page.mini" mini-to-overlay bordered left-width="190" left-behavior="desktop">
        <template #header>
            <toolbar>
                <btn flat round dense icon="menu" aria-label="Icons only" @click="page.mini = !page.mini" />
                <toolbar-title title="Files" />
            </toolbar>
        </template>
        <template #left>
            <item clickable active><item-section avatar><icon name="home" /></item-section><item-label label="Home" /></item>
            <item clickable><item-section avatar><icon name="folder" /></item-section><item-label label="Projects" /></item>
            <item clickable><item-section avatar><icon name="star" /></item-section><item-label label="Starred" /></item>
        </template>
        <page><heading title="Home" sub="Point at the icons: the drawer opens over the page" /></page>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A mini drawer" height="320">
    <layout :left-mini="page.mini" mini-to-overlay bordered left-width="190" left-behavior="desktop">
        <template #header>
            <toolbar>
                <btn flat round dense icon="menu" aria-label="Icons only" @click="page.mini = !page.mini" />
                <toolbar-title title="Files" />
            </toolbar>
        </template>
        <template #left>
            <item clickable active><item-section avatar><icon name="home" /></item-section><item-label label="Home" /></item>
            <item clickable><item-section avatar><icon name="folder" /></item-section><item-label label="Projects" /></item>
            <item clickable><item-section avatar><icon name="star" /></item-section><item-label label="Starred" /></item>
        </template>
        <page><heading title="Home" sub="Point at the icons: the drawer opens over the page" /></page>
    </layout>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mini: bool,
}
```

</div>

</div>

`#left-mini` is a slot for something else in the strip. `mini-width` is its width.

## A header that hides

With `header-reveal`, the header leaves while the page scrolls down and is back as soon as it scrolls up; `footer-reveal` does the same below. Until `reveal-offset` pixels they stay. `@reveal` tells.

<div class="demo" data-demo="layout-reveal" data-title="A header that hides" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-reveal.rui">
<div class="demo-stage" style="height:360px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(Clone, PartialEq)]
pub struct Entry {
    pub id: i32,
    pub title: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = (1..=20).map(|id| Entry { id, title: format!("Entry {id}") }).collect::<Vec<_>>())]
    pub entries: Vec<Entry>,
    pub added: i32,
}
</rscript>

<template title="A header that hides" height="360">
    <layout header-reveal footer-reveal reveal-offset="60" header-elevated bordered>
        <template #header><toolbar><toolbar-title title="Journal" /></toolbar></template>
        <page>
            <text class="body">Scroll down, and the bars make room. Scroll up a little, and they are back.</text>
            <card v-for="e in page.entries" :key="e.id"><card-section><text class="label">{{ e.title }}</text></card-section></card>
            <page-sticky offset-x="16" offset-y="16">
                <btn round icon="add" aria-label="New entry" @click="page.added += 1" />
            </page-sticky>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">{{ page.added }} added</text></box></template>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A header that hides" height="360">
    <layout header-reveal footer-reveal reveal-offset="60" header-elevated bordered>
        <template #header><toolbar><toolbar-title title="Journal" /></toolbar></template>
        <page>
            <text class="body">Scroll down, and the bars make room. Scroll up a little, and they are back.</text>
            <card v-for="e in page.entries" :key="e.id"><card-section><text class="label">{{ e.title }}</text></card-section></card>
            <page-sticky offset-x="16" offset-y="16">
                <btn round icon="add" aria-label="New entry" @click="page.added += 1" />
            </page-sticky>
        </page>
        <template #footer><box class="px-4 py-2"><text class="sub">{{ page.added }} added</text></box></template>
    </layout>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(Clone, PartialEq)]
pub struct Entry {
    pub id: i32,
    pub title: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = (1..=20).map(|id| Entry { id, title: format!("Entry {id}") }).collect::<Vec<_>>())]
    pub entries: Vec<Entry>,
    pub added: i32,
}
```

</div>

</div>

What is in the page can keep its place too: see [page-sticky](page-sticky.md).

## Who has the corners

`view` is three words of three letters, as in Quasar: the top row, the middle and the bottom row.

- **Top row**, like `hHh`: at the left corner, `h` is the header and `l` the left drawer; at the right one, `h` or `r`.
- **Middle**, like `LpR`: the left drawer, the page and the right drawer.
- **Bottom row**, like `fFf`: `f` for the footer, or `l` and `r`.

A capital in the middle of a row, or `L` and `R`, keeps that part in place while the page scrolls. A small letter lets it scroll away with the page. The usual one is `hHh LpR fFf`.

<div class="demo" data-demo="layout-view" data-title="Drawers with the corners" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-view.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Drawers with the corners" height="320">
    <layout view="lHr LpR lFf" bordered left-width="130" right-width="130" left-breakpoint="400" right-breakpoint="500">
        <template #header><toolbar><toolbar-title title="Header" /></toolbar></template>
        <template #left><text class="label">Left</text></template>
        <template #right><text class="label">Right</text></template>
        <page><text class="body">The drawers go up to the top. At the bottom, the left one has its corner and the footer has the right one.</text></page>
        <template #footer><box class="px-4 py-3"><text class="sub">Footer</text></box></template>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Drawers with the corners" height="320">
    <layout view="lHr LpR lFf" bordered left-width="130" right-width="130" left-breakpoint="400" right-breakpoint="500">
        <template #header><toolbar><toolbar-title title="Header" /></toolbar></template>
        <template #left><text class="label">Left</text></template>
        <template #right><text class="label">Right</text></template>
        <page><text class="body">The drawers go up to the top. At the bottom, the left one has its corner and the footer has the right one.</text></page>
        <template #footer><box class="px-4 py-3"><text class="sub">Footer</text></box></template>
    </layout>
</template>
```

</div>

</div>

## A drawer of your own

The older `#drawer` is still there: a column that shows from a window width of 768 pixels on, with `drawer-width` and `drawer-side`. In a narrow window, a button that is only there then, `class="md:hidden"`, can open a [drawer](drawer.md) with the same links.

<div class="demo" data-demo="layout-drawer" data-title="On a phone, the column is a drawer" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/layout-drawer.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub menu: bool,
    #[ruvi(default = "All notes")]
    pub at: String,
}
</rscript>

<template title="On a phone, the column is a drawer" height="320">
    <layout bordered drawer-width="180">
        <template #header>
            <toolbar>
                <btn icon="menu" flat round aria-label="Menu" class="md:hidden" @click="page.menu = true" />
                <toolbar-title :title="page.at" />
            </toolbar>
        </template>
        <template #drawer>
            <item clickable :active="page.at == 'All notes'" @click="page.at = 'All notes'"><item-label label="All notes" /></item>
            <item clickable :active="page.at == 'Starred'" @click="page.at = 'Starred'"><item-label label="Starred" /></item>
        </template>
        <page>
            <text class="body">Make the window wider or narrower: from 768 pixels on, the column shows beside the page.</text>
            <drawer v-model="page.menu">
                <item clickable :active="page.at == 'All notes'" @click="page.at = 'All notes'; page.menu = false"><item-label label="All notes" /></item>
                <item clickable :active="page.at == 'Starred'" @click="page.at = 'Starred'; page.menu = false"><item-label label="Starred" /></item>
            </drawer>
        </page>
    </layout>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="On a phone, the column is a drawer" height="320">
    <layout bordered drawer-width="180">
        <template #header>
            <toolbar>
                <btn icon="menu" flat round aria-label="Menu" class="md:hidden" @click="page.menu = true" />
                <toolbar-title :title="page.at" />
            </toolbar>
        </template>
        <template #drawer>
            <item clickable :active="page.at == 'All notes'" @click="page.at = 'All notes'"><item-label label="All notes" /></item>
            <item clickable :active="page.at == 'Starred'" @click="page.at = 'Starred'"><item-label label="Starred" /></item>
        </template>
        <page>
            <text class="body">Make the window wider or narrower: from 768 pixels on, the column shows beside the page.</text>
            <drawer v-model="page.menu">
                <item clickable :active="page.at == 'All notes'" @click="page.at = 'All notes'; page.menu = false"><item-label label="All notes" /></item>
                <item clickable :active="page.at == 'Starred'" @click="page.at = 'Starred'; page.menu = false"><item-label label="Starred" /></item>
            </drawer>
        </page>
    </layout>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub menu: bool,
    #[ruvi(default = "All notes")]
    pub at: String,
}
```

</div>

</div>

## The page

Inside, `<page>` centers a column, and `<heading>` and `<section>` give it titles. On a phone, `<page>` leaves less space at its edges.

How rows, columns and the twelve columns work is in [Layout, grid and classes](../layout-grid.md).

## API

### `<layout>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `view` | text | `hHh LpR fFf` | Who has the corners, and what stays while the page scrolls: the top row, the middle and the bottom row, three letters each. At the corners, `h` or `f` for the header or footer and `l` or `r` for the drawer. In the middle of each, and for the drawers, a capital letter stays. |
| `left` | yes or no | yes | Whether the left drawer is open: `v-model:left`. Without a model it opens and closes by itself where `left-breakpoint` says. |
| `right` | yes or no | yes | Whether the right drawer is open: `v-model:right`. |
| `left-width` | number | `300` | The width of the left drawer, in pixels. |
| `right-width` | number | `300` | The width of the right drawer, in pixels. |
| `left-breakpoint` | number | `1023` | Up to this width of the layout, the left drawer closes and opens over the page. |
| `right-breakpoint` | number | `1023` | Up to this width of the layout, the right drawer closes and opens over the page. |
| `left-behavior` | text | `default` | `default`; `desktop`: the left drawer is always beside the page; `mobile`: always over it. |
| `right-behavior` | text | `default` | `default`; `desktop`: the right drawer is always beside the page; `mobile`: always over it. |
| `left-overlay` | yes or no | no | In a wide window, the left drawer lies over the page and takes no room. |
| `right-overlay` | yes or no | no | In a wide window, the right drawer lies over the page and takes no room. |
| `left-mini` | yes or no | no | The left drawer shows only its icons, or `#left-mini`. |
| `right-mini` | yes or no | no | The right drawer shows only its icons, or `#right-mini`. |
| `mini-width` | number | `57` | The width of a drawer that shows only its icons. |
| `mini-to-overlay` | yes or no | no | While the pointer is on a mini drawer, all of it lies over the page. |
| `persistent` | yes or no | no | Esc and a click beside it don't close a drawer that is over the page. |
| `no-swipe-open` | yes or no | no | A finger from the edge of the window doesn't pull in a drawer that is over the page. |
| `no-swipe-close` | yes or no | no | And doesn't push it out. |
| `header-reveal` | yes or no | no | The header goes away while the page scrolls down, and comes back when it scrolls up. |
| `footer-reveal` | yes or no | no | The footer goes away while the page scrolls down, and comes back when it scrolls up or is at its end. |
| `reveal-offset` | number | `250` | How far down the page the first of that happens. |
| `bordered` | yes or no | no | Lines between the header, the drawers, the page and the footer. |
| `header-elevated` | yes or no | no | A shadow under the header. |
| `footer-elevated` | yes or no | no | A shadow over the footer. |
| `drawer-elevated` | yes or no | no | Shadows beside the drawers. |
| `left-aria-label` | text | none | What a screen reader calls the left drawer; "Navigation" if not given. |
| `right-aria-label` | text | none | What a screen reader calls the right drawer; "More" if not given. |
| `container` | yes or no | no | As tall as what it is in, not as the window: for one in a dialog or a card. |
| `drawer-width` | text | `240` | For `#drawer`, the column of one that has no other of these: its width, in pixels. |
| `drawer-side` | text | `left` | The place of that column: `left` or `right`. |

| Event | When |
| --- | --- |
| `@reveal` | A header or footer that hides came back (true) or went away (false). |

What is inside it is its content; it also has the slots `#drawer`, `#header`, `#footer`, `#left`, `#right`, `#left-mini`, `#right-mini`.

### `<page>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `max` | number | `1080` | The widest it gets, in pixels. |
| `padding` | yes or no | yes | Space around what is in it. |

What is inside it is its content.

### `<heading>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | **needed** | The title. |
| `sub` | text | none | A smaller line under it. |

### `<section>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | **needed** | The title. |
| `caption` | text | none | A smaller second line. |

What is inside it is its content.
