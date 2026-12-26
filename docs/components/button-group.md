# Button group

Joins buttons that belong together, or lets the user pick one of several.

## Joined buttons

[Example: Joined buttons](../../site/live/demos/buttons/btn-group-basic.rui)

What you set on the group is the same for all buttons in it: `color`, `size`, `outline`, `disable` and so on. A button's own wins, also `:disable="false"`.

[Example: Set once, for all of them](../../site/live/demos/buttons/btn-group-looks.rui)

## One of several

Each `<btn-option>` has the same `v-model`, a `String`. The one whose `value` it has is picked.

[Example: One of several](../../site/live/demos/buttons/btn-toggle-basic.rui)

`<btn-toggle>` passes what is set on it to its options too. With `clearable`, a click on the picked one gives it up, and the field is empty. With `readonly` it can't be changed, but isn't grayed out.

Its options can come from a list of your store: `<btn-toggle v-model="page.unit" :options="page.units" />`. The items have a `value` and a `label`, or `option-value` and `option-label` name them.

[Example: Looks](../../site/live/demos/buttons/btn-toggle-looks.rui)

## API

[API: btn-group](../../crates/ruvi-build/kit/buttons/btn-group.rui)

[API: btn-toggle](../../crates/ruvi-build/kit/buttons/btn-toggle.rui)

[API: btn-option](../../crates/ruvi-build/kit/buttons/btn-option.rui)
