# Option group

Radio buttons, checkboxes or toggles for a list of your store.

## Basic

`:options` is a `Vec` of your items. Each has a `value` and a `label`, and may have a bool `disable`. `v-model` holds the `value` of the one that is picked.

With `type="checkbox"` or `type="toggle"` more than one can be on. There is no `v-model` then: a bool `picked` in each item says whether it is on.

[Example: From a list](../../site/live/demos/inputs/option-group-basic.rui)

Do your items have other names for these? Say which: `option-value="id"`, `option-label="name"`, `option-disable="sold_out"`, `option-picked="done"`. The fields can be getters of the item too, but not `picked`, which is set.

`count(page.toppings, 'picked')` is how many are on, and `join(page.toppings, 'picked', 'label')` their texts, in [any expression](../reference.md#lists-in-expressions).

## In a form

It takes [`rules`](form.md#rules). For checkboxes and toggles these are `required`, `min_picked(2)` and `max_picked(3)`.

For options that look different from each other, write [radio buttons](radio.md) or [checkboxes](checkbox.md) yourself, with a `v-for`.

## API

[API: option-group](../../crates/ruvi-build/kit/inputs/option-group.rui)
