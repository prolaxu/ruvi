# Search

A search field with a button that clears it. `ruvi::Query` compares without upper and lower case, and an empty one matches everything.

[Example: Filter a list](../../site/live/demos/inputs/search-basic.rui)

## Looks

The looks are those of an [input](input.md#looks). `@clear` runs when the button empties it, after which `@change` runs too.

[Example: Looks](../../site/live/demos/inputs/search-looks.rui)

## API

[API: search](../../crates/ruvi-build/kit/inputs/search.rui)
