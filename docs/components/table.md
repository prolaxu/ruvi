# Table

Rows and columns, written out or with a `v-for`. A [data table](data-table.md) sorts, filters and turns pages by itself.

## Basic

Columns share the width evenly. A `width` on a cell fixes it; give it to that cell in every row.

[Example: A table](../../site/live/demos/data/table-basic.rui)

## Sort by a column

`<th>` shows by which column the list is sorted and sends clicks. The store does the sorting.

[Example: Sort by a column](../../site/live/demos/data/table-sort.rui)

## Lines, and less space

`separator` is `horizontal`, `vertical`, `cell` or `none`. `dense` makes the rows less high, `flat` leaves out the background, and `square` the round corners. Say it once, on the table.

[Example: Lines, and less space](../../site/live/demos/data/table-separators.rui)

## On a phone

With `min-width`, a table scrolls sideways where the window is narrower, instead of squeezing its columns. Without it, long texts go on in a second line, or end in `…` with `:wrap-cells="false"`.

[Example: Wider than the window](../../site/live/demos/data/table-narrow.rui)

## Pick rows

`active` highlights a row, and tells screen readers that it is selected.

[Example: Pick rows](../../site/live/demos/data/table-select.rui)

## Loading

`loading` grays the rows out and takes no clicks until they are there.

[Example: On its way](../../site/live/demos/data/table-loading.rui)

## Thousands of rows

Put the rows in a `<scroll>` with a height, and `virtual` on their `v-for`. The header stays above them. This can't be combined with `min-width`.

[Example: Ten thousand rows](../../site/live/demos/data/table-virtual.rui)

## API

[API: markup-table](../../crates/ruvi-build/kit/data/markup-table.rui)

[API: tr](../../crates/ruvi-build/kit/data/tr.rui)

[API: td](../../crates/ruvi-build/kit/data/td.rui)

[API: th](../../crates/ruvi-build/kit/data/th.rui)
