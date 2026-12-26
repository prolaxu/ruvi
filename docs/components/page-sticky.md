# Page sticky

Keeps its place while the page scrolls: a round button in the corner, or a bar at the top.

[Example: In a corner](../../site/live/demos/layout/page-sticky-basic.rui)

In a [layout](layout.md)'s page it stays between the header and the footer and beside the drawers, and follows them when they come and go. Elsewhere it goes by the `<scroll>` around it, or the window.

## Nine places

`offset-x` and `offset-y` are how far it is from the edges. `expand` makes it reach from side to side, or from top to bottom at the `left` and `right`.

[Example: Nine places](../../site/live/demos/layout/page-sticky-positions.rui)

It takes no room, so leave some at the end of the page if it would cover the last thing there.

## API

[API: page-sticky](../../crates/ruvi-build/kit/layout/page-sticky.rui)
