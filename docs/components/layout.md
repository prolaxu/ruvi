# Layout and page

The frame of an app: a header, a side column, the page and a footer. The column shows from a width of 768 pixels on; narrower windows can open a [drawer](drawer.md) instead. Leave out the parts you don't need: without a `#drawer`, the page has all the width.

[Example: An app's frame](../../site/live/demos/layout/layout-basic.rui)

`drawer-side="right"` puts the column on the other side; `bordered` draws lines between the parts.

## On a phone

A button that is only there below 768 pixels, `class="md:hidden"`, opens the same links in a drawer.

[Example: On a phone, the column is a drawer](../../site/live/demos/layout/layout-drawer.rui)

## The page

Inside, `<page>` centers a column, and `<heading>` and `<section>` give it titles. On a phone, `<page>` leaves less space at its edges.

## API

[API: layout](../../crates/ruvi-build/kit/layout/layout.rui)

[API: page](../../crates/ruvi-build/kit/layout/page.rui)

[API: heading](../../crates/ruvi-build/kit/layout/heading.rui)

[API: section](../../crates/ruvi-build/kit/layout/section.rui)
