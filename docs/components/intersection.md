# Intersection

Keeps its content out of the page until it comes into view, and takes it out again when it leaves. On a page with much on it, only what can be seen costs anything.

[Example: Rising into view](../../site/live/demos/layout/intersection-basic.rui)

Until the content was there once, nobody knows how high it is: say it with `:height`, or the page jumps. With `once` it stays after it came, and `:margin="200"` brings it 200 pixels early. `transition` lets it `fade` in, or `rise`.

`@visibility` runs when it comes into view (`$event` is true) and when it leaves. With `keep` the content is always there, and that is all it does; on any box, `@visible` is the same.

For the long list of a store, `<item v-for="p in page.people" virtual>` in a [scroll](../layout-grid.md) needs less of all.

## API

[API: intersection](../../crates/ruvi-build/kit/layout/intersection.rui)
