# Layout and page

The frame of an app: a header, a footer, a drawer at each side, and the page between them. The parts stay in place while the page scrolls. Leave out those you don't need.

[Example: An app's frame](../../site/live/demos/layout/layout-basic.rui)

Put it at the outermost place of the window. It is as tall as the window; `container` makes it as tall as what it is in, for one in a card or a dialog.

## Two drawers

What is in `#left` and `#right` goes in drawers beside the page. `v-model:left` and `v-model:right` open and close them, from any button.

[Example: Two drawers](../../site/live/demos/layout/layout-drawers.rui)

Up to a width of 1023 pixels, a drawer closes and then opens over the page, with the rest dimmed: Esc and a click beside it close it, unless it is `persistent`. A finger pulls it in from the edge of the window and pushes it out again; `no-swipe-open` and `no-swipe-close` turn that off. When the window gets wider again, one that was open is back. `left-breakpoint` says at which width that is, for each side its own, going by the width of the layout. `left-behavior="desktop"` never does it, `"mobile"` always, and with `left-overlay` the drawer lies over the page in a wide window too, without dimming it.

A slot knows how it shows: `over` is true while it is over the page, to close it after a click, and `mini` while it shows only icons.

```html
<template #left="{ over }">
    <item clickable @click="nav.to('home'); over && nav.left = false">...</item>
</template>
```

## Icons only

`left-mini` leaves a strip of icons. An `<item>` in it shows its `avatar` section and hides the rest. With `mini-to-overlay`, the whole drawer opens over the page while the pointer is on it.

[Example: A mini drawer](../../site/live/demos/layout/layout-mini.rui)

`#left-mini` is a slot for something else in the strip. `mini-width` is its width.

## A header that hides

With `header-reveal`, the header leaves while the page scrolls down and is back as soon as it scrolls up; `footer-reveal` does the same below. Until `reveal-offset` pixels they stay. `@reveal` tells.

[Example: A header that hides](../../site/live/demos/layout/layout-reveal.rui)

What is in the page can keep its place too: see [page-sticky](page-sticky.md).

## Who has the corners

`view` is three words of three letters, as in Quasar: the top row, the middle and the bottom row.

- **Top row**, like `hHh`: at the left corner, `h` is the header and `l` the left drawer; at the right one, `h` or `r`.
- **Middle**, like `LpR`: the left drawer, the page and the right drawer.
- **Bottom row**, like `fFf`: `f` for the footer, or `l` and `r`.

A capital in the middle of a row, or `L` and `R`, keeps that part in place while the page scrolls. A small letter lets it scroll away with the page. The usual one is `hHh LpR fFf`.

[Example: Drawers with the corners](../../site/live/demos/layout/layout-view.rui)

## A drawer of your own

The older `#drawer` is still there: a column that shows from a window width of 768 pixels on, with `drawer-width` and `drawer-side`. In a narrow window, a button that is only there then, `class="md:hidden"`, can open a [drawer](drawer.md) with the same links.

[Example: On a phone, the column is a drawer](../../site/live/demos/layout/layout-drawer.rui)

## The page

Inside, `<page>` centers a column, and `<heading>` and `<section>` give it titles. On a phone, `<page>` leaves less space at its edges.

How rows, columns and the twelve columns work is in [Layout, grid and classes](../layout-grid.md).

## API

[API: layout](../../crates/ruvi-build/kit/layout/layout.rui)

[API: page](../../crates/ruvi-build/kit/layout/page.rui)

[API: heading](../../crates/ruvi-build/kit/layout/heading.rui)

[API: section](../../crates/ruvi-build/kit/layout/section.rui)
