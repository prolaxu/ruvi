# Button dropdown

A button with a menu of its own. It keeps track of whether it is open, so the store only has the actions.

[Example: A button with a menu](../../site/live/demos/buttons/btn-dropdown-basic.rui)

For a menu under something that isn't a button, use a [menu](menu.md).

With `split`, the button does something itself (`@main`), and only the arrow opens the menu.

[Example: A button and a menu](../../site/live/demos/buttons/btn-dropdown-split.rui)

It opens and closes by itself. With `v-model` you can do it too, and `@open` and `@close` say when it did.

## API

[API: btn-dropdown](../../crates/ruvi-build/kit/overlays/btn-dropdown.rui)
