# Pagination

Goes through the pages of a long list. For a list that is already in memory, a [virtual list](list.md#thousands-of-rows) needs no pages.

[Example: Page by page](../../site/live/demos/navigation/pagination-basic.rui)

With `max-pages` there is a button for each page near this one, up to 11 in all. `…` is where pages are left out, and goes to the nearest of them. `input` has a field to type the page in.

[Example: A button for each page](../../site/live/demos/navigation/pagination-numbers.rui)

## API

[API: pagination](../../crates/ruvi-build/kit/navigation/pagination.rui)
