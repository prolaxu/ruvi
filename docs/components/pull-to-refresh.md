# Pull to refresh

Gets what is new when it is pulled down at its top, by finger or mouse.

[Example: Pull it down at its top](../../site/live/demos/lists/pull-to-refresh-basic.rui)

- `@refresh` runs when it was pulled far enough and let go. Set what `:loading` is bound to there, and set it back when the answer is in. Until then a spinner shows, and it can't be pulled again.
- It goes by what it is in, a `<scroll>` or the page: only when that is at its top does it move. It can also be around a `<scroll>`.
- `disable` turns it off, with its button.

## Without pulling

For the keyboard and for screen readers there is a button "Refresh" before the content. It shows once Tab gets to it. With a mouse nobody expects to pull a list, so put a button of your own near it as well, as in the example.

The name of the button is the word `refresh`; see [words](../theming.md#the-kits-words).

## API

[API: pull-to-refresh](../../crates/ruvi-build/kit/lists/pull-to-refresh.rui)
