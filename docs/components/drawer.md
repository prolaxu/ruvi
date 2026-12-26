# Drawer

A panel that slides over the page from the side. For a side column that stays, use [layout](layout.md).

[Example: From the side](../../site/live/demos/overlays/drawer-basic.rui)

In a narrow window it leaves a strip of the page in sight, so that a click there closes it.

## By a finger

A finger pushes it out of the window again, on it or beside it, but not if it is `persistent` or has `no-swipe-close`. With `swipe-open`, a finger that comes from the edge of the window pulls it in too. That is not on by itself, because many drawers show what was chosen on the page and have nothing to show before. The mouse does neither. A button that opens it is still needed, for the mouse, the keyboard and screen readers.

`@open` and `@close` run when it came and when it went, whatever did that.

## API

[API: drawer](../../crates/ruvi-build/kit/overlays/drawer.rui)
