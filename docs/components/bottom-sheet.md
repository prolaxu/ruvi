# Bottom sheet

What can be done with something, at the bottom of the window where a thumb reaches it. A click on an action runs its `@click` and closes the sheet.

[Example: Actions at the bottom](../../site/live/demos/overlays/bottom-sheet-basic.rui)

If the choices are in the store, give them as `:actions`. `@pick` then says which one it was: its `value`, or its `label` if the items have none. An icon has to be written in the page, so for actions with icons put a `<bottom-sheet-item>` for each in it.

With `grid` they are beside each other, three in a row on a phone and four in a wider window. A sheet that has fields or switches in it takes `:auto-close="false"`; then it stays until you close it.

[Example: A grid, and content of your own](../../site/live/demos/overlays/bottom-sheet-grid.rui)

## Closing it

A finger or the mouse drags it down. If there is more in it than fits, it scrolls first, and goes down from its top. The handle at the top is a button too, for a click, the keyboard and screen readers; Esc and a click outside also close it. `no-swipe-close` leaves out the dragging, and `persistent` all of these.

## Keys

| Key | |
|---|---|
| Up, Down | The one before or after. In a grid, that above or below, and Left and Right too |
| Home, End | The first, and the handle |
| A letter | The next one that begins with it |
| Enter, Space | Does it |
| Esc | Closes it |

## API

[API: bottom-sheet](../../crates/ruvi-build/kit/overlays/bottom-sheet.rui)

[API: bottom-sheet-item](../../crates/ruvi-build/kit/overlays/bottom-sheet-item.rui)
