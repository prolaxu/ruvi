# Input

A line of text. Its `v-model` is a `String` in your store.

## Basic

The label sits inside the field. Without one the field is lower.

[Example: Text fields](../../site/live/demos/inputs/input-basic.rui)

## Looks

Plain is a border on a filled field. `outlined`, `filled`, `standout` and `borderless` are the others, and `rounded`, `square` and `dense` change its shape. `color` is what the label and the border get while it has the keyboard.

[Example: Looks](../../site/live/demos/inputs/input-looks.rui)

## Hints and errors

`hint` is a line of help under the field. With `error`, the field turns red and `error-message` takes the hint's place. Bind `:error` to a getter: it runs again only when the text changes. `counter` shows how much is typed, and `clearable` adds a button that empties it.

`type="number"` takes only what a number is written with. The value is still text; for a number in your store, use a [number input](number-input.md).

[Example: Hints and errors](../../site/live/demos/inputs/input-hints.rui)

## In front of it and after it

`prefix` and `suffix` are text. The slots `#prepend` and `#append` take anything, like an icon or a button. A click on a button in the field leaves it the keyboard.

[Example: In front of it and after it](../../site/live/demos/inputs/input-slots.rui)

## Enter to submit

`@submit` runs on Enter and `@change` after each edit. `@focus` and `@blur` when the keyboard comes and goes. `autofocus` works as on any [text box](../guide.md#text-input).

[Example: Enter to submit](../../site/live/demos/inputs/input-submit.rui)

## Wait until the typing stops

With `debounce`, `@change` waits that many milliseconds after the last edit, for a search that takes a while. The text in your store is up to date all the time. Enter, and leaving the field, end the wait.

[Example: Wait until the typing stops](../../site/live/demos/inputs/input-debounce.rui)

## A field around something else

`<field>` puts a label above any control and a hint or an error under it.

[Example: Checking what is typed](../../site/live/demos/inputs/field-validation.rui)

## A field of your own

`<field-frame>` is what the fields of the kit are drawn with. Put it in the box that is clicked or typed in, for a field that looks like them.

[Example: A field of your own](../../site/live/demos/inputs/field-own.rui)

## API

[API: input](../../crates/ruvi-build/kit/inputs/input.rui)

[API: field](../../crates/ruvi-build/kit/inputs/field.rui)

[API: field-frame](../../crates/ruvi-build/kit/inputs/field-frame.rui)
