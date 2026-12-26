# Select

Picks one value from a list that opens. The store has the value; `display` is what the closed field shows for it.

[Example: Pick from a list](../../site/live/demos/inputs/select-basic.rui)

The arrow keys open it. In the list, Home, End and the first letters of an option work too.

## From a list

Instead of writing the options, give it a list of your store: `:options="trip.cities"`. The items have a `value` and a `label`, or name the fields: `option-value="id"`. They may have a `caption` and a bool `disable`. The closed field shows the option's label.

With `multiple`, a bool field of each item says whether it is picked: `picked`, or the one that `option-picked` names.

[Example: From a list](../../site/live/demos/inputs/select-options.rui)

## More than one

With `multiple` the list stays open, and each option says whether it is `selected` and what a click does.

[Example: More than one](../../site/live/demos/inputs/select-multiple.rui)

[Example: Looks and states](../../site/live/demos/inputs/select-states.rui)

With two or three choices, [radio buttons](radio.md) or a [button group](button-group.md) show them all at once.

## API

[API: select](../../crates/ruvi-build/kit/overlays/select.rui)

[API: select-option](../../crates/ruvi-build/kit/overlays/select-option.rui)
