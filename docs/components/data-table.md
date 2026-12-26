# Data table

Rows and columns from the store: sorted by a click, filtered, and in pages. For a table that you write out yourself, with a `<tr>` for each row, there is [Table](table.md).

## Basic

The rows are any list of a store, the columns a list of `ruvi::Column`s. The table works out which rows to show, and in which order. Your list stays as it is.

[Example: Sorted, filtered, in pages](../../site/live/demos/data/data-table-basic.rui)

A column has a `name` and a `label`, and these if you need them:

| | What it does |
|---|---|
| `.field("price")` | The member of the row that is in it, if that isn't the column's name: a field, or a method like `pub fn total(&self) -> f32`. |
| `.format("cost")` | Another member that is shown instead. The rows are still sorted by the field. |
| `.sortable()` | A click on its head sorts by it. |
| `.width(90.0)` | Its width in pixels. The columns without one share the rest. |
| `.right()`, `.center()` | Where its texts are. |
| `.hidden()` | Not shown. `hidden` is a field, so the store can switch it. |
| `.required()` | Always shown: the user can't put it away. |

A field can be a number, a text or a `bool`. Numbers sort as numbers. Texts sort without regard to capitals, with `Part 2` before `Part 10`. Write dates as `2026-12-31`, and they are in the right order too; a `format` can show them another way. Rows that are equal stay in the order of the list.

## Sorting

A click on a head sorts up, a second one down, a third puts the rows back. With `binary-state-sort` there is no third, and `column-sort-order="da"` begins with down. Tab goes from head to head; Enter and Space do what a click does. `sort-by="price" descending` is where the table begins, and `v-model:sort-by` and `v-model:descending` tell the store.

## Filter

`filter` keeps the rows that have the text in one of the shown columns, as it is shown there. When it changes, the table goes back to page 1.

## The store's own choice

For another filter, or an order that no column has, give `order`: a `Vec<usize>` with the places of the rows to show. A click on a head then sorts these.

[Example: In the store's order](../../site/live/demos/data/data-table-order.rui)

## Pages

`rows-per-page` is 10 if you don't say, and 0 shows all. `rows-per-page-options="5,10,25,0"` is what the user can choose from; without any there is no choice. `v-model:page` and `v-model:rows-per-page` keep them in the store.

A page can't have more rows than the list's `max`, which is 100 if you don't say. Set it as low as you can, like `#[ruvi(max = 25)]`: the table keeps room for that many.

## Pick rows

`selection="multiple"` puts a checkbox in front of each row, and one in the head for all that are shown, half checked while only some are picked. `selection="single"` lets one be picked.

[Example: Pick rows](../../site/live/demos/data/data-table-select.rui)

`v-model:selected` has the keys of the picked rows, one on each line: `self.selected.lines()` goes through them, and `lines(page.selected)` counts them. `row-key` names the field that is the key, which no two rows may share. Without it, the key is the row's place in the list, so rows that go away or move would pass their mark to others.

Rows stay picked on other pages, in another order, and when the filter hides them. With Shift, a click on a checkbox or the space bar changes all rows from the last one to this. `@selection` runs when the user changed something, with how many rows and whether they were picked. The slot `top-selection` is what the top shows while something is picked, in the place of the title: buttons for what can be done with the rows. It gets their `count`.

## Rows that open

With the slot `expand` every row has an arrow, and what is in the slot shows below a row that is open. It gets the `row` and its `index`.

[Example: Rows that open, columns to choose](../../site/live/demos/data/data-table-expand.rui)

`v-model:expanded` has the keys of the open rows, one on each line, as `selected` has those of the picked ones, and `row-key` counts for both. With `expand-single` one row is open at a time. Cards open too. Rows with `virtual-scroll` don't: they are all equally high.

## Columns the user chooses

`column-chooser` puts a button at the top, with a menu of the columns. What is chosen is in `v-model:visible-columns`, as names with commas between them, which you can save and give back. While it is empty, all columns show that aren't `hidden`; a hidden one is in the menu too, for those who want it. One with `required()` isn't, and always shows. The filter searches only what shows.

## Rows from a server

With `rows-number`, how many rows the server has, `rows` are only those of the page on screen. The table neither sorts nor filters them: it runs `@request` at the start, and whenever the user wants something else.

[Example: Rows from a server](../../site/live/demos/data/data-table-server.rui)

The method that `@request` runs gets the page, from 1, the rows per page, the name of the column to sort by or an empty text, whether from the highest down, and the filter:

```rust
pub fn fetch(&mut self, page: i32, many: i32, sort_by: String, descending: bool, filter: String) {
    self.loading = true;
    self.load = ruvi::Background::default(); // forgets what is still on its way
    self.load.run(move || ask_server(page, many, &sort_by, descending, &filter));
}
```

**Answers can come late.** While somebody types a filter, the answer for "bo" may come after the one for "bolt", and would replace it. The second line prevents that: each request has a `Background` of its own, and what is sent to the old one gets lost. If your answers come another way, like over a connection that stays open, count the requests, send the number along, and drop every answer whose number isn't the last:

```rust
self.asked += 1;
let number = self.asked;
// ... and when an answer comes:
if answer.number == self.asked {
    self.rows = answer.rows;
}
```

Give the filter's field a `debounce="300"`, so that not every letter is a request. `loading` dims the rows and keeps clicks off them. Start with `rows-number` at 0; the pages come with the first answer. To load the same rows again, call your method with what it got last. The table can show as many rows of a page as the list's `max`, and never asks for more.

## Cells of your own

The slot `body-cell` is what every cell shows. It gets the `row`, the `column`, the `value` as text, and the `index` of the row in your list. `header-cell` does the same for the heads, and `body` for a whole row. A head of your own doesn't sort by itself.

[Example: Cells of your own](../../site/live/demos/data/data-table-cells.rui)

## Looks and loading

[Example: Lines, less space, loading](../../site/live/demos/data/data-table-looks.rui)

## Thousands of rows

Pages can come from a list of any length. To scroll through all of it instead, use `virtual-scroll` and give the table a height. Then only the rows on screen are laid out, and all are equally high, so `wrap-cells` doesn't go with it.

[Example: Ten thousand rows](../../site/live/demos/data/data-table-virtual.rui)

## On a phone

A column without a width is never narrower than 90 pixels, or 80 if it is `dense`. Where they don't all fit, the table scrolls sideways, its heads too. `min-width` sets another limit, and `sticky-column` keeps the first column, and the checkboxes, in view meanwhile.

With `grid-below="600"` the rows are cards instead where the table has less room than that. It goes by the table, not by the window, so it is right in a drawer too. `grid` makes them cards everywhere. As many stand beside each other as fit, each at least `card-width` wide.

[Example: Cards where it is narrow](../../site/live/demos/data/data-table-cards.rui)

A card has the names of the columns and their values, with your `body-cell` if you have one. The slot `item` fills it another way; it gets the `row`, its `index` and whether it is `selected`. Border, checkbox and clicks are the table's. Instead of the heads there is a menu to sort by, unless you `hide-header`. Cards have different heights, so `virtual-scroll` doesn't count for them: they come in pages.

## A head that stays

`sticky-header` keeps the head at the top of the page, or of the `<scroll>` around the table, until its last row has gone by. In a `<layout>` it stops below the header of that; `sticky-top` moves it further down. With `virtual-scroll` the head always stays.

[Example: A head and a column that stay](../../site/live/demos/data/data-table-sticky.rui)

## Screen readers

The table is read with its rows, cells and column heads, and a head says how it is sorted. Picked rows are read as selected, and each checkbox by the first column of its row. `title` names the table; without one, give it an `aria-label`.

## API

[API: data-table](../../crates/ruvi-build/kit/data/data-table.rui)
