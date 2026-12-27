# Button

A button runs an action when it is clicked, or with Enter or Space while it has the focus.

## Kinds

Use one filled button for the main action of a page. `outline` and `flat` are for the others. `rounded` and `square` change its corners.

[Example: Buttons](../../site/live/demos/buttons/btn-basic.rui)

## Colors

`color` takes the name of a token, or any color. When it is a light or dark one of your own, set `text-color` too.

[Example: Colors](../../site/live/demos/buttons/btn-colors.rui)

## Sizes

`size` goes from `xs` to `xl`. `dense` takes away the space around the text, for toolbars and tables.

[Example: Sizes](../../site/live/demos/buttons/btn-sizes.rui)

## Icons

`icon` goes in front of the text and `icon-right` behind it. A `round` button has only an icon, so tell screen readers what it does with `aria-label`. `stack` puts the icon over the text.

[Example: Icons](../../site/live/demos/buttons/btn-icons.rui)

## Loading and disabled

Bind `:loading` to a field of your store. While it is true the button spins and ignores clicks, so nothing is sent twice.

[Example: Loading and disabled](../../site/live/demos/buttons/btn-loading.rui)

## How far it is

With `percentage`, from 0 to 100, a button that is loading fills up. The `#loading` slot replaces the spinner.

[Example: How far it is](../../site/live/demos/buttons/btn-percentage.rui)

## Links

`href` opens a web page, or a mail to write, in the user's browser or mail program, and tells screen readers that the button is a link. An [`<item>`](list.md) has it too. More about it in [Links](../helpers.md#links).

[Example: Links](../../site/live/demos/buttons/btn-href.rui)

## Width

A button is as wide as what is on it, and never wider than the window. `spread` makes it as wide as there is room for, and `align` says where its text goes then. A long label takes more lines, or ends in dots with `no-wrap`. Your own classes win over the button's.

[Example: Width](../../site/live/demos/buttons/btn-width.rui)

## Your own content

What is inside the button goes behind its label.

[Example: Your own content](../../site/live/demos/buttons/btn-slot.rui)

## API

[API: btn](../../crates/ruvi-build/kit/buttons/btn.rui)
