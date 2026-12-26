# Menu

Opens under the `<box>` it is in, or above when there is no room. A click on an item closes it. The arrow keys, Home and End move through it, and typing goes to the item that starts with those letters.

[Example: A menu](../../site/live/demos/overlays/menu-basic.rui)

With `:auto-close="false"` it stays open for more.

[Example: A menu that stays open](../../site/live/demos/overlays/menu-stay.rui)

## Menus in a menu

What is in the `#menu` of a `<menu-item>` is a menu of its own beside it, as deep as you like. It opens when the pointer rests on the item, with a click or a tap, and with the right arrow or Enter; the left arrow and Esc go back. It may cross other items on the way there. A click on an item in it closes all of them. On a phone, where there is no room beside the item, it opens below.

[Example: Menus in a menu](../../site/live/demos/overlays/menu-submenu.rui)

An item with a `#menu` has no `@click`: a click opens its menu.

## Where it opens

`above` opens it over its parent, `align` puts it in line with another side, `offset` is the space between the two and `fit` makes it at least as wide. `persistent` keeps it open after a click outside and Esc.

`@open` and `@close` run when it came and when it went, whatever did that.

## API

[API: menu](../../crates/ruvi-build/kit/overlays/menu.rui)

[API: menu-item](../../crates/ruvi-build/kit/overlays/menu-item.rui)

A `<submenu>` is what a `#menu` is shown in. In an item of your own, any box that reacts to the pointer, it does the same.

[API: submenu](../../crates/ruvi-build/kit/overlays/submenu.rui)
