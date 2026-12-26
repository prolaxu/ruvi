# Popup edit

Shows a value. A click on it, or Enter with the keyboard on it, opens a small form to change it.

[Example: Click to change](../../site/live/demos/data/popup-edit-basic.rui)

The value changes when it is saved, not while one types:

- **Enter** saves and closes it; in a `textarea`, Ctrl+Enter.
- **Esc** and a click outside close it without a change. With `auto-save` a click outside saves too, if what is typed is right.
- `buttons` adds one to save and one to cancel. With `persistent` only these close it, and Enter.

Then the keyboard goes back to the value it came from.

Its `rules` are [those of a field](form.md#rules): as long as one is broken it stays open and says why. `@save` tells what the value is now and what it was; `@cancel` that nothing changed.

What is between its tags shows in place of the plain value. The slot `edit` holds a field of your own: bind the `value` it gives, and that is what gets saved. Give the field itself the `rules` then, and `autofocus` if it is a text field.

```html
<popup-edit v-model="page.city" title="City">
    <chip :label="page.city" />
    <template #edit="{ value }"><select v-model="value" :options="page.cities" /></template>
</popup-edit>
```

## In a table

[Example: In a table](../../site/live/demos/data/popup-edit-table.rui)

It holds text. For a number in your list, give the text with `:model` and take the change with `@update:model`, as here; `$event` is the new text.

It has its own state, so it can't be in the rows of a `virtual` list or of a data table with `virtual-scroll`.

## API

[API: popup-edit](../../crates/ruvi-build/kit/data/popup-edit.rui)
