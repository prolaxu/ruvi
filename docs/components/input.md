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

To check a field without a getter, give it [`rules`](form.md#rules): `:rules="[required, email]"`. In a [form](form.md), all fields are checked before it is sent.

`type="number"` takes only what a number is written with. The value is still text; for a number in your store, use a [number input](number-input.md).

[Example: Hints and errors](../../site/live/demos/inputs/input-hints.rui)

## In front of it and after it

`prefix` and `suffix` are text. The slots `#prepend` and `#append` take anything, like an icon or a button. A click on a button in the field leaves it the keyboard.

[Example: In front of it and after it](../../site/live/demos/inputs/input-slots.rui)

## Enter to submit

`@submit` runs on Enter and `@change` after each edit. `@focus` and `@blur` when the keyboard comes and goes. `autofocus` works as on any [text box](../guide.md#text-input).

[Example: Enter to submit](../../site/live/demos/inputs/input-submit.rui)

## Masks

With `mask`, what is typed goes in a form: `mask="##/##"` makes `12/31` of `1231`. Where a mark is, only what fits it can be typed; everything else in the mask is added by itself.

| Mark | Takes |
| --- | --- |
| `#` | A digit. |
| `S` | A letter. |
| `N` | A letter or a digit. |
| `A`, `a` | A letter, and makes it a capital or a small one. |
| `X`, `x` | The same, or a digit. |
| `\` | The next character is no mark: `\#`. |

Some have a name: `date` (`####-##-##`, as `<date>` writes it), `datetime`, `time`, `fulltime`, `phone` (`(###) ### - ####`) and `card`.

- `fill-mask` shows a `_`, or the character you give, where it is still empty. It is not in your store.
- `unmasked-value` stores only what was typed: `5551234`, not `(555) 123 - 4`. `masked(page.phone, 'phone')` shows such a text in its mask anywhere.
- `reverse-fill-mask` fills it from the right. `mask="#.##" fill-mask="0" reverse-fill-mask` is an amount of money: `1234` is `12.34`, and there is no limit to the front. A `0` that fills it is stored, being part of the number.

A mask doesn't check that all of it is there: the rule [`pattern`](form.md#rules) does, with the same marks. `:mask` can follow your store, for a number that depends on a country.

[Example: Masks](../../site/live/demos/inputs/input-mask.rui)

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
