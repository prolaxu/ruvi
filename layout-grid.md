# Layout, grid and classes

How elements get their place and their size, and every class there is. If you know Tailwind's names, you know these; if you know Quasar's grid, the twelve columns are there too.

Every class becomes a plain number in the layout when the app is built, so none costs anything while it runs.

## Rows and columns

A `<col>` puts what is in it below each other, a `<row>` beside each other. A `<box>` is a column with a background, a border and corners. In a row, each child without a width gets the same share of the room that is left; `w-fit` makes it as wide as its content, `w-40` 160 pixels, `w-1/3` a third.

<div class="demo" data-demo="grid-row" data-title="Rows and columns" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-row.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Rows and columns" height="250">
    <col class="p-4 gap-4">
        <row class="gap-3">
            <box class="p-3 rounded-lg bg-surface-2"><text>A share</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>A share</text></box>
            <box class="w-fit p-3 rounded-lg bg-accent/20"><text>Fits</text></box>
        </row>
        <row class="gap-3 h-20 justify-between items-center rounded-lg bg-surface px-3">
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>between</text></box>
            <box class="w-fit p-4 rounded-lg bg-surface-2"><text>center</text></box>
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>row</text></box>
        </row>
        <col class="gap-3 sm:flex-row">
            <box class="p-3 rounded-lg bg-surface-2"><text>Below each other</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Beside from 640 px on</text></box>
        </col>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rows and columns" height="250">
    <col class="p-4 gap-4">
        <row class="gap-3">
            <box class="p-3 rounded-lg bg-surface-2"><text>A share</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>A share</text></box>
            <box class="w-fit p-3 rounded-lg bg-accent/20"><text>Fits</text></box>
        </row>
        <row class="gap-3 h-20 justify-between items-center rounded-lg bg-surface px-3">
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>between</text></box>
            <box class="w-fit p-4 rounded-lg bg-surface-2"><text>center</text></box>
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>row</text></box>
        </row>
        <col class="gap-3 sm:flex-row">
            <box class="p-3 rounded-lg bg-surface-2"><text>Below each other</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Beside from 640 px on</text></box>
        </col>
    </col>
</template>
```

</div>

</div>

- `gap-3` is the space between children, `p-4` that around them. A step is 4 pixels, so `gap-3` is 12; `gap-[13]` is 13.
- `justify-between` and its kin share out the room along the row, `items-center` and its kin place children across it.
- `flex-1` takes what is left over, in a column too: `<scroll class="flex-1">` between a header and a footer.

When a row gets too narrow, what holds text gives way: labels first, down to their longest word. `shrink-0` keeps a child as wide as it is, and `shrink` lets one with a width give way.

### Rows that wrap

With `flex-wrap`, children go to the next line when they don't fit at their `min-w-…`, and share each line.

<div class="demo" data-demo="grid-wrap" data-title="A row that wraps" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-wrap.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="A row that wraps" height="190">
    <col class="p-4">
        <row class="flex-wrap gap-3">
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A row that wraps" height="190">
    <col class="p-4">
        <row class="flex-wrap gap-3">
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
            <box class="min-w-40 p-3 rounded-lg bg-surface-2"><text>At least 160 px</text></box>
        </row>
    </col>
</template>
```

</div>

</div>

## Phone first

`md:` before a class makes it count from a window width on. A class without one counts from 0, so write the phone's layout first and what changes above it.

| Before a class | It counts |
| --- | --- |
| `sm:` `md:` `lg:` `xl:` `2xl:` | in windows at least 640, 768, 1024, 1280 and 1536 pixels wide |
| `min-[900px]:` | at least 900 pixels wide |
| `max-sm:` … `max-2xl:`, `max-[900px]:` | less wide than that |
| `landscape:`, `portrait:` | wider than tall, or not |

They go together: `md:max-lg:hidden` hides a tablet's. Everything about sizes, places and the grid can differ this way; colors and text sizes can't. `class="hidden md:block"` shows something only in a wide window.

Wider ones win over narrower ones, `max-…` over those without, and `landscape:` over all.

## Twelve columns

`grid grid-cols-12` makes twelve columns, all as wide, with the `gap` between them. `col-span-6` takes six: half of the width, whatever the gap is. What doesn't fit in a line starts the next one.

<div class="demo" data-demo="grid-twelve" data-title="Twelve columns" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-twelve.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Twelve columns" height="330">
    <box class="p-4">
        <box class="grid grid-cols-12 gap-3">
            <box class="col-span-12 p-3 rounded-lg bg-accent/20"><text>12</text></box>
            <box class="col-span-12 sm:col-span-8 p-3 rounded-lg bg-surface-2"><text>12, then 8</text></box>
            <box class="col-span-12 sm:col-span-4 p-3 rounded-lg bg-surface-2"><text>12, then 4</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
        </box>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Twelve columns" height="330">
    <box class="p-4">
        <box class="grid grid-cols-12 gap-3">
            <box class="col-span-12 p-3 rounded-lg bg-accent/20"><text>12</text></box>
            <box class="col-span-12 sm:col-span-8 p-3 rounded-lg bg-surface-2"><text>12, then 8</text></box>
            <box class="col-span-12 sm:col-span-4 p-3 rounded-lg bg-surface-2"><text>12, then 4</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
            <box class="col-span-6 md:col-span-3 p-3 rounded-lg bg-surface-2"><text>6, then 3</text></box>
        </box>
    </box>
</template>
```

</div>

</div>

It needn't be twelve: `grid-cols-1` to `grid-cols-24` all work. `col-span-full` takes them all.

| In Quasar | Here |
| --- | --- |
| `row q-col-gutter-md` | `grid grid-cols-12 gap-4` |
| `col-12 col-md-6` | `col-span-12 lg:col-span-6` |
| `offset-4` | `offset-4` |
| `q-pa-md`, `q-mt-sm` | `p-4`, `mt-2` |
| `gt-sm`, `lt-md` | `hidden lg:block`, `lg:hidden` |

Quasar's `md` begins at 1024 pixels, which is `lg:` here.

### Places and offsets

`offset-4` leaves four columns free in front. `col-start-4` begins at the fourth, on the next line if that one is behind it already.

<div class="demo" data-demo="grid-offset" data-title="Places and offsets" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-offset.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Places and offsets" height="230">
    <box class="p-4">
        <box class="grid grid-cols-12 gap-3">
            <box class="col-span-4 p-3 rounded-lg bg-surface-2"><text>4</text></box>
            <box class="col-span-4 offset-4 p-3 rounded-lg bg-accent/20"><text>4, after 4</text></box>
            <box class="col-start-4 col-span-6 p-3 rounded-lg bg-accent/20"><text>6, from the 4th</text></box>
            <box class="col-span-3 offset-9 p-3 rounded-lg bg-surface-2"><text>3</text></box>
        </box>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Places and offsets" height="230">
    <box class="p-4">
        <box class="grid grid-cols-12 gap-3">
            <box class="col-span-4 p-3 rounded-lg bg-surface-2"><text>4</text></box>
            <box class="col-span-4 offset-4 p-3 rounded-lg bg-accent/20"><text>4, after 4</text></box>
            <box class="col-start-4 col-span-6 p-3 rounded-lg bg-accent/20"><text>6, from the 4th</text></box>
            <box class="col-span-3 offset-9 p-3 rounded-lg bg-surface-2"><text>3</text></box>
        </box>
    </box>
</template>
```

</div>

</div>

### Widths of their own, and tall cells

`grid-cols-[100px_1fr_2fr]` gives each column its width: pixels, or parts of what is left, with `_` between them. `row-span-2` makes a cell two rows tall; the others fill the places beside it.

<div class="demo" data-demo="grid-tracks" data-title="Fixed widths and tall cells" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-tracks.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Fixed widths and tall cells" height="260">
    <box class="p-4">
        <box class="grid grid-cols-[100px_1fr_2fr] gap-3">
            <box class="row-span-2 p-3 rounded-lg bg-accent/20"><text>100 px, two rows</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>1 part</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>2 parts</text></box>
            <box class="col-span-2 p-3 rounded-lg bg-surface-2"><text>Both of them</text></box>
        </box>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Fixed widths and tall cells" height="260">
    <box class="p-4">
        <box class="grid grid-cols-[100px_1fr_2fr] gap-3">
            <box class="row-span-2 p-3 rounded-lg bg-accent/20"><text>100 px, two rows</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>1 part</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>2 parts</text></box>
            <box class="col-span-2 p-3 rounded-lg bg-surface-2"><text>Both of them</text></box>
        </box>
    </box>
</template>
```

</div>

</div>

### As many as fit

`grid-fit-32` makes as many columns as fit when each is at least 128 pixels wide, so cards need no breakpoints. A `v-for` in a grid fills the cells as well.

<div class="demo" data-demo="grid-fit" data-title="As many as fit" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-fit.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="As many as fit" height="230">
    <box class="p-4">
        <box class="grid grid-fit-32 gap-3">
            <box class="p-3 rounded-lg bg-surface-2"><text>One</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Two</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Three</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Four</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Five</text></box>
        </box>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="As many as fit" height="230">
    <box class="p-4">
        <box class="grid grid-fit-32 gap-3">
            <box class="p-3 rounded-lg bg-surface-2"><text>One</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Two</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Three</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Four</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Five</text></box>
        </box>
    </box>
</template>
```

</div>

</div>

## Order

`order-1`, `order-first` and `order-last` move a child; those without have 0. `flex-row-reverse` and `flex-col-reverse` go from the other end. Only what is seen changes: the Tab key and a screen reader go by the order in the file, so keep that one sensible.

<div class="demo" data-demo="grid-order" data-title="Another order" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-order.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Another order" height="230">
    <col class="p-4 gap-4">
        <row class="gap-3">
            <box class="order-last sm:order-none p-3 rounded-lg bg-accent/20"><text>First, last on a phone</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Second</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Third</text></box>
        </row>
        <row class="gap-3 flex-row-reverse">
            <box class="p-3 rounded-lg bg-surface-2"><text>First</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Second</text></box>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Another order" height="230">
    <col class="p-4 gap-4">
        <row class="gap-3">
            <box class="order-last sm:order-none p-3 rounded-lg bg-accent/20"><text>First, last on a phone</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Second</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Third</text></box>
        </row>
        <row class="gap-3 flex-row-reverse">
            <box class="p-3 rounded-lg bg-surface-2"><text>First</text></box>
            <box class="p-3 rounded-lg bg-surface-2"><text>Second</text></box>
        </row>
    </col>
</template>
```

</div>

</div>

## Pushing aside

A margin of `auto` takes the room that is left: `ml-auto` pushes to the right, `mx-auto` centers, and `mt-auto` goes to the bottom of a column that has a height. `items-baseline` puts texts of different sizes on one line.

<div class="demo" data-demo="grid-auto" data-title="Pushed aside" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/grid-auto.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Pushed aside" height="190">
    <col class="p-4 gap-4">
        <row class="gap-3 items-center">
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>Name</text></box>
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>Kind</text></box>
            <box class="w-fit ml-auto p-2 rounded-lg bg-accent/20"><text>ml-auto</text></box>
        </row>
        <row class="gap-3 items-baseline">
            <text class="text-3xl font-bold">42</text>
            <text class="text-sm">on one line with it: items-baseline</text>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pushed aside" height="190">
    <col class="p-4 gap-4">
        <row class="gap-3 items-center">
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>Name</text></box>
            <box class="w-fit p-2 rounded-lg bg-surface-2"><text>Kind</text></box>
            <box class="w-fit ml-auto p-2 rounded-lg bg-accent/20"><text>ml-auto</text></box>
        </row>
        <row class="gap-3 items-baseline">
            <text class="text-3xl font-bold">42</text>
            <text class="text-sm">on one line with it: items-baseline</text>
        </row>
    </col>
</template>
```

</div>

</div>

## Out of the flow

`absolute` takes an element out: it takes no room, and `left-2`, `top-2`, `right-2`, `bottom-2` or `inset-0` say where it goes in its parent.

In a `<scroll>`, `sticky top-0` scrolls along until it is at the top, and stays there until its parent ends. In a `<scroll sideways>`, `sticky left-0` does so at the left. For a head and a first column that both stay, make the row sticky at the top and its first cell at the left. `fixed` keeps its place in what shows. The kit has [`<page-sticky>`](components/page-sticky.md) for the nine usual places.

<div class="demo" data-demo="style-sticky" data-title="Titles that stay" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/style-sticky.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<rscript>
#[derive(ruvi::Item)]
pub struct Letter {
    pub letter: String,
    #[ruvi(max = 20)]
    pub names: Vec<Name>,
}

#[derive(Clone, PartialEq)]
pub struct Name {
    pub name: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ["Ada Alan Anna", "Ben Berta Bruno", "Carl Clara", "Dora David Dana"].iter().map(|all| Letter {
        letter: all[..1].into(),
        names: all.split(' ').map(|n| Name { name: n.into() }).collect(),
    }).collect::<Vec<_>>())]
    pub letters: Vec<Letter>,
}
</rscript>

<template title="Titles that stay" height="230">
    <scroll class="h-full">
        <col v-for="l in page.letters">
            <box class="sticky top-0 z-10 px-4 py-1 bg-surface-2"><text class="text-sm font-bold text-accent">{{ l.letter }}</text></box>
            <box v-for="n in l.names" class="px-4 py-2"><text>{{ n.name }}</text></box>
        </col>
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Titles that stay" height="230">
    <scroll class="h-full">
        <col v-for="l in page.letters">
            <box class="sticky top-0 z-10 px-4 py-1 bg-surface-2"><text class="text-sm font-bold text-accent">{{ l.letter }}</text></box>
            <box v-for="n in l.names" class="px-4 py-2"><text>{{ n.name }}</text></box>
        </col>
    </scroll>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Letter {
    pub letter: String,
    #[ruvi(max = 20)]
    pub names: Vec<Name>,
}

#[derive(Clone, PartialEq)]
pub struct Name {
    pub name: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = ["Ada Alan Anna", "Ben Berta Bruno", "Carl Clara", "Dora David Dana"].iter().map(|all| Letter {
        letter: all[..1].into(),
        names: all.split(' ').map(|n| Name { name: n.into() }).collect(),
    }).collect::<Vec<_>>())]
    pub letters: Vec<Letter>,
}
```

</div>

</div>

What comes later in the file covers what comes before it. `z-10` puts something over its siblings instead, `z-20` over that, up to 999.

## Lines, corners and rings

<div class="demo" data-demo="style-borders" data-title="Corners, lines and rings" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/style-borders.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Corners, lines and rings" height="300">
    <box class="p-4">
        <box class="grid grid-cols-2 sm:grid-cols-3 gap-4">
            <box class="p-4 rounded-t-2xl bg-surface-2"><text>rounded-t-2xl</text></box>
            <box class="p-4 rounded-tl-3xl rounded-br-3xl bg-surface-2"><text>tl and br</text></box>
            <box class="p-4 rounded-xl border-2 border-dashed border-accent"><text>border-dashed</text></box>
            <box class="p-4 rounded-xl bg-surface-2 ring-2 ring-accent ring-offset-2"><text>ring-2</text></box>
            <box class="p-4 border-l-4 border-accent bg-surface-2"><text>border-l-4</text></box>
            <row class="divide-x divide-line rounded-xl bg-surface-2">
                <box class="p-4"><text>A</text></box>
                <box class="p-4"><text>B</text></box>
            </row>
        </box>
    </box>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Corners, lines and rings" height="300">
    <box class="p-4">
        <box class="grid grid-cols-2 sm:grid-cols-3 gap-4">
            <box class="p-4 rounded-t-2xl bg-surface-2"><text>rounded-t-2xl</text></box>
            <box class="p-4 rounded-tl-3xl rounded-br-3xl bg-surface-2"><text>tl and br</text></box>
            <box class="p-4 rounded-xl border-2 border-dashed border-accent"><text>border-dashed</text></box>
            <box class="p-4 rounded-xl bg-surface-2 ring-2 ring-accent ring-offset-2"><text>ring-2</text></box>
            <box class="p-4 border-l-4 border-accent bg-surface-2"><text>border-l-4</text></box>
            <row class="divide-x divide-line rounded-xl bg-surface-2">
                <box class="p-4"><text>A</text></box>
                <box class="p-4"><text>B</text></box>
            </row>
        </box>
    </box>
</template>
```

</div>

</div>

## Text

<div class="demo" data-demo="style-text" data-title="Text" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/style-text.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:theme" />

<template title="Text" height="300">
    <col class="p-4 gap-3">
        <text class="text-xs font-semibold tracking-widest uppercase text-muted">tracking-widest uppercase</text>
        <text class="text-justify">text-justify: both edges of a paragraph are straight, except for its last line, which is as long as its words are.</text>
        <text class="line-clamp-2 leading-relaxed">line-clamp-2 and leading-relaxed: two lines at most, with more room between them, whatever is said, and then the rest of it is cut off, however much there still is to say here.</text>
        <row class="gap-3">
            <text class="underline">underline</text>
            <text class="line-through">line-through</text>
            <text class="italic">italic</text>
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Text" height="300">
    <col class="p-4 gap-3">
        <text class="text-xs font-semibold tracking-widest uppercase text-muted">tracking-widest uppercase</text>
        <text class="text-justify">text-justify: both edges of a paragraph are straight, except for its last line, which is as long as its words are.</text>
        <text class="line-clamp-2 leading-relaxed">line-clamp-2 and leading-relaxed: two lines at most, with more room between them, whatever is said, and then the rest of it is cut off, however much there still is to say here.</text>
        <row class="gap-3">
            <text class="underline">underline</text>
            <text class="line-through">line-through</text>
            <text class="italic">italic</text>
        </row>
    </col>
</template>
```

</div>

</div>

Text wraps where it doesn't fit, and a word longer than the line breaks, so there is no `break-words` to add. Only text fields can be selected in, so `select-none` changes nothing.

## Knowing about scrolling and sizes

`@scroll`, `@resize` and `@visible` tell a store what the layout came to. An empty box at the end of a list that comes into view is all an endless list needs:

<div class="demo" data-demo="scroll-events" data-title="A list without an end" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/grid/scroll-events.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(Clone, PartialEq)]
pub struct Row {
    pub id: usize,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = (1..=20).map(|id| Row { id }).collect::<Vec<_>>())]
    #[ruvi(max = 400)]
    pub rows: Vec<Row>,
    pub y: f32,
    pub max: f32,
}

impl Page {
    /// The end of the list came into view.
    pub fn more(&mut self) {
        let n = self.rows.len();
        if n >= 400 {
            return;
        }
        self.rows.extend((n + 1..=n + 20).map(|id| Row { id }));
    }
}
</rscript>

<template title="A list without an end" height="260">
    <col class="h-full">
        <linear-progress :value="page.max > 0 ? page.y / page.max : 0" />
        <scroll class="h-full" @scroll="page.y = $event.y; page.max = $event.max">
            <box v-for="r in page.rows" :key="r.id" class="px-4 py-2"><text>Row {{ r.id }}</text></box>
            <box @visible="$event && page.more" />
        </scroll>
        <box class="px-4 py-2 bg-surface-2"><text class="text-sm">{{ page.rows.len }} rows so far</text></box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A list without an end" height="260">
    <col class="h-full">
        <linear-progress :value="page.max > 0 ? page.y / page.max : 0" />
        <scroll class="h-full" @scroll="page.y = $event.y; page.max = $event.max">
            <box v-for="r in page.rows" :key="r.id" class="px-4 py-2"><text>Row {{ r.id }}</text></box>
            <box @visible="$event && page.more" />
        </scroll>
        <box class="px-4 py-2 bg-surface-2"><text class="text-sm">{{ page.rows.len }} rows so far</text></box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(Clone, PartialEq)]
pub struct Row {
    pub id: usize,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = (1..=20).map(|id| Row { id }).collect::<Vec<_>>())]
    #[ruvi(max = 400)]
    pub rows: Vec<Row>,
    pub y: f32,
    pub max: f32,
}

impl Page {
    /// The end of the list came into view.
    pub fn more(&mut self) {
        let n = self.rows.len();
        if n >= 400 {
            return;
        }
        self.rows.extend((n + 1..=n + 20).map(|id| Row { id }));
    }
}
```

</div>

</div>

```html
<scroll id="feed" @scroll="page.y = $event.y">
    <post v-for="p in page.posts" />
    <box @visible="$event && page.more" />
</scroll>
```

`ruvi::scroll_to("feed", 0.0)` in a method goes back to the top. All of them are in the [reference](reference.md#where-things-are).

## All classes

`4` stands for any step of 4 pixels: `0.5` is 2 pixels, `px` one, `[13]` 13. A color is one of your tokens, `white`, `black`, `transparent` or `[#1e293b]`, with `/50` for its opacity.

### Direction and room

| Class | |
| --- | --- |
| `flex-row`, `flex-col` | beside or below each other, over what the element is |
| `flex-row-reverse`, `flex-col-reverse` | from the other end |
| `flex-wrap`, `flex-nowrap` | on to the next line, or not |
| `gap-4`, `gap-x-4`, `gap-y-4` | space between children; `space-x-4` and `space-y-4` are the same as `gap-4` |
| `justify-start`, `-center`, `-end`, `-between`, `-around`, `-evenly` | along it |
| `items-start`, `-center`, `-end`, `-stretch`, `-baseline` | across it |
| `self-start`, `-center`, `-end` | one child across it |
| `flex-1`, `flex-auto`, `grow`, `grow-0` | takes what is left over, or not |
| `shrink`, `shrink-0`, `flex-none` | gives way where there is no room, or not |
| `basis-40` | the same as `w-40` |
| `order-1`, `-order-1`, `order-first`, `order-last`, `order-none` | another order |
| `hidden`, `block`, `flex` | not there, or there again |

### Grid

| Class | |
| --- | --- |
| `grid` | a grid; it needs one of the next three |
| `grid-cols-12` | 1 to 24 columns, all as wide |
| `grid-cols-[200px_1fr]` | columns with widths of their own |
| `grid-fit-60` | as many as fit when each is at least 240 pixels wide |
| `col-span-6`, `col-span-full` | how many columns it takes |
| `col-start-3` | the column it begins at |
| `offset-2`, `col-offset-2` | columns left free in front |
| `row-span-2` | how many rows it takes |

### Sizes and space

| Class | |
| --- | --- |
| `p-4`, `px-4`, `py-4`, `pt-4`, `pr-4`, `pb-4`, `pl-4` | padding |
| `m-4`, `mx-4`, … `-mt-4` | margin, less than none too |
| `m-auto`, `mx-auto`, `my-auto`, `mt-auto`, `mr-auto`, `mb-auto`, `ml-auto` | takes the room that is left |
| `w-40`, `w-full`, `w-fit`, `w-auto`, `w-1/2` | width |
| `h-40`, `h-full`, `h-screen`, `h-auto` | height |
| `size-10`, `size-full` | both |
| `min-w-40`, `max-w-40`, `max-w-xs` … `max-w-7xl` | limits of the width: 320 to 1280 pixels |
| `min-h-40`, `max-h-40`, `max-h-screen` | of the height; `max-h-…` is for a `<scroll>` |
| `aspect-square`, `aspect-video`, `aspect-[4/3]` | its height from its width |
| `overflow-hidden`, `overflow-visible` | cuts what is in it off at its edge |

### Place

| Class | |
| --- | --- |
| `absolute` | out of the flow |
| `sticky`, `fixed` | in a `<scroll>`: stays at its edge (`sticky top-0`, `bottom-0`, `left-0`), or in its place |
| `left-4`, `top-4`, `right-4`, `bottom-4`, `-top-1`, `left-1/2` | where |
| `inset-0`, `inset-x-4`, `inset-y-4` | from all sides, or two |
| `z-10` | over what has less, 0 to 999 |
| `translate-x-4`, `-translate-y-4`, `scale-95` | drawn elsewhere, or smaller; the layout stays as it is |

### Color, lines and corners

| Class | |
| --- | --- |
| `bg-surface`, `bg-accent/50` | background: a color or a gradient |
| `bg-gradient-to-r from-accent to-info` | a gradient of two colors, to one of eight sides |
| `border`, `border-2`, `border-line` | a line around it: width and color |
| `border-t`, `-r`, `-b`, `-l`, `-x`, `-y`, `border-b-2` | at some sides |
| `border-dashed`, `border-dotted`, `border-solid` | its style |
| `divide-x`, `divide-y`, `divide-y-2`, `divide-line` | lines between children |
| `ring`, `ring-2`, `ring-accent`, `ring-offset-2` | a line around the outside that takes no room |
| `rounded`, `rounded-sm` … `rounded-3xl`, `rounded-full`, `rounded-none`, `rounded-[10]` | corners |
| `rounded-t-lg`, `rounded-r-lg`, `rounded-b-lg`, `rounded-l-lg`, `rounded-tl-lg`, `rounded-tr-lg`, `rounded-br-lg`, `rounded-bl-lg` | some of them |
| `*:rounded-none` | the corners of its children |
| `shadow-card`, `shadow-sm`, `shadow-md`, `shadow-lg`, `shadow-none` | shadow |
| `opacity-50` | see-through, with all in it |

### Text

| Class | |
| --- | --- |
| `text-xs` … `text-7xl`, `text-[13]` | size, 12 to 72 pixels |
| `text-muted` | color |
| `font-thin` … `font-black` | weight |
| `font-mono`, `font-sans` | font |
| `italic`, `underline`, `line-through` | as they say |
| `uppercase`, `lowercase`, `capitalize` | other letters, whatever the text has |
| `text-left`, `-center`, `-right`, `-justify` | lines to a side, or from edge to edge |
| `leading-tight`, `-none`, `-snug`, `-normal`, `-relaxed`, `-loose`, `leading-6` | space between lines |
| `tracking-tighter`, `-tight`, `-normal`, `-wide`, `-wider`, `-widest` | between letters |
| `whitespace-nowrap`, `whitespace-normal` | one line, or as many as it takes |
| `truncate`, `line-clamp-3` | one line, or three, that end in `…` |

### Moving and pointing

| Class | |
| --- | --- |
| `transition`, `duration-300` | changes take 150 or 300 ms instead of none |
| `animate-pulse`, `animate-spin`, `animate-none` | fades out and in, or turns the `arc` of a ring |
| `animate-beat`, `animate-stretch`, `animate-ping` | gets small and faint and back, low and high again, or grows from nothing and fades. The box itself, not what is in it |
| `animate-delay-200` | so many milliseconds later than the others |
| `animate-timeout` | as wide as there is time left, in an `<overlay timeout>` |
| `ripple`, `ripple-accent/20`, `ripple-none` | on a click |
| `cursor-pointer`, `-text`, `-grab`, `-wait`, `-not-allowed`, `-col-resize`, … | the pointer's shape: Tailwind's names |

| Before a class | It counts |
| --- | --- |
| `hover:` | under the pointer: `bg-`, `border-`, `text-`, `shadow-`, `opacity-`, `scale-`, `lift-` |
| `press:`, `active:` | while pressed: `bg-`, `scale-` |
| `focus:` | in a text field with the keyboard |
| `disabled:` | while `:disabled` holds |
| `dark:`, `light:` | in that mode: colors and shadows |

## What there isn't

Some of Tailwind's classes have no counterpart. The build says so, with what to do instead.

| Class | Instead |
| --- | --- |
| `rotate-45`, `skew-x-3` | Text can't be drawn turned. For an arrow, switch between two icons. |
| `blur`, `backdrop-blur` | What is drawn would have to be read back, which every app would pay for. Use a color like `bg-surface/90`. |
| `ease-in` | A change starts fast and ends slow, also when it turns round halfway. |
| `outline` | `ring-2`; the keyboard's focus has its own ring. |
| `overflow-auto` | `<scroll>` |
| `group-hover:` | `hover:` on the parent already changes the text in it. |
