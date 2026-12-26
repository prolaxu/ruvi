# Slide item

A row with something to do behind it. It comes out as the row is dragged to the side, by finger or mouse, and is done if the row is let go far enough.

[Example: Drag a row to the side](../../site/live/demos/lists/slide-item-basic.rui)

What is at the left side comes out by a drag to the right, and runs `@left`; what is at the right side by a drag to the left, and runs `@right`. A side with neither an icon, a label nor a slot doesn't move. `@action` runs for both and gets `'left'` or `'right'`.

The row then goes back to its place. If the action takes it out of the list, give the `v-for` a `:key`, so that the next one doesn't slide in its stead. Something that can't be undone should ask first, or offer to undo it: a drag is easily made by mistake.

[Example: Colors, and content of your own](../../site/live/demos/lists/slide-item-slots.rui)

## Without dragging

Nobody has to drag. For the keyboard and for screen readers, each side is a button after the row: Tab goes to it, the row then moves aside to show it, and Enter does it. So give each a label. With a slot that has no text in it, `left-label` and `right-label` say what it is.

As that is easy to miss with the mouse, important actions belong in a menu of the row too.

## In long lists

Each keeps how far it was dragged, so it can't be in the rows of a `virtual` list. A plain `v-for` shows as many as its list's `max`; [infinite scroll](infinite-scroll.md) adds to them.

A finger that goes up or down scrolls the list, as always.

## API

[API: slide-item](../../crates/ruvi-build/kit/lists/slide-item.rui)
