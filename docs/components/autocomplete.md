# Autocomplete

A text field that suggests values. Your store decides which: `@change` fills a list, and each item is a `<select-option>`. Down moves into the list, Enter picks and Esc closes it; Alt+Down opens it again.

[Example: Suggestions while typing](../../site/live/demos/inputs/autocomplete-basic.rui)

While it is `empty`, what is in the slot `no-option` shows instead of the list:

```html
<autocomplete v-model="trip.city" :empty="trip.matches.len == 0" @change="trip.search">
    <template #no-option><text>No such city</text></template>
    <select-option v-for="c in trip.matches" v-model="trip.city" :value="c.name" :label="c.name" />
</autocomplete>
```

Shorter, `:options` takes the list itself, and knows when it is empty. Picking writes the `label` of an item, or the field that `option-label` names:

```html
<autocomplete v-model="trip.city" :options="trip.matches" option-label="name" @change="trip.search" />
```

## API

[API: autocomplete](../../crates/ruvi-build/kit/overlays/autocomplete.rui)

[API: select-option](../../crates/ruvi-build/kit/overlays/select-option.rui)
