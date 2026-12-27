# List

Rows with an icon, one or two lines of text and something at the end.

## Basic

An `<item>` has sections side by side: `avatar` in front, the text, and `side` at the end. Icons in an `avatar` section all get the same room, so the texts line up.

[Example: A list](../../site/live/demos/lists/list-basic.rui)

## Lines, and less space

`separator` draws lines between the items, `bordered` one around them. `dense` on the list counts for all its items. `lines` on a label says how many it may take; what doesn't fit ends in `…`.

[Example: Lines, and less space](../../site/live/demos/lists/list-separator.rui)

## Settings

`inset-level="1"` lines an item up with the text of those that have an icon. `disable` grays one out.

[Example: Settings](../../site/live/demos/lists/list-settings.rui)

## Links

`href` on an item [opens a link](../helpers.md#links): `<item href="https://www.rust-lang.org">`.

## Thousands of rows

`virtual` on the `v-for` lays out only the rows on screen. They need a `<scroll>` around them, and cost the least with a fixed height. This one has 10,000.

[Example: Ten thousand rows](../../site/live/demos/lists/list-virtual.rui)

## API

[API: list](../../crates/ruvi-build/kit/lists/list.rui)

[API: item](../../crates/ruvi-build/kit/lists/item.rui)

[API: item-section](../../crates/ruvi-build/kit/lists/item-section.rui)

[API: item-label](../../crates/ruvi-build/kit/lists/item-label.rui)
