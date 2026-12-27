# Autocomplete

A text field that suggests values. Your store decides which: `@change` fills a list, and each item is a `<select-option>`. Down moves into the list, Enter picks and Esc closes it; Alt+Down opens it again.

<div class="demo" data-demo="autocomplete-basic" data-title="Suggestions while typing" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/autocomplete-basic.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub city: String,
    #[ruvi(max = 5)]
    pub matches: Vec<City>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
}

impl Page {
    pub fn search(&mut self) {
        const ALL: [&str; 8] = [
            "Athens", "Berlin", "Bern", "Kathmandu", "Lisbon", "London", "Oslo", "Tokyo",
        ];
        let query = ruvi::Query::new(&self.city);
        let found = ALL.into_iter().filter(|c| query.matches(c)).take(5);
        self.matches = found.map(|c| City { name: c.into() }).collect();
    }
}
</rscript>

<template title="Suggestions while typing" height="300">
    <col class="p-6">
        <autocomplete v-model="page.city" label="City" placeholder="Try an o" :empty="page.matches.len == 0" @change="page.search">
            <select-option v-for="c in page.matches" v-model="page.city" :value="c.name" :label="c.name" />
        </autocomplete>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Suggestions while typing" height="300">
    <col class="p-6">
        <autocomplete v-model="page.city" label="City" placeholder="Try an o" :empty="page.matches.len == 0" @change="page.search">
            <select-option v-for="c in page.matches" v-model="page.city" :value="c.name" :label="c.name" />
        </autocomplete>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub city: String,
    #[ruvi(max = 5)]
    pub matches: Vec<City>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
}

impl Page {
    pub fn search(&mut self) {
        const ALL: [&str; 8] = [
            "Athens", "Berlin", "Bern", "Kathmandu", "Lisbon", "London", "Oslo", "Tokyo",
        ];
        let query = ruvi::Query::new(&self.city);
        let found = ALL.into_iter().filter(|c| query.matches(c)).take(5);
        self.matches = found.map(|c| City { name: c.into() }).collect();
    }
}
```

</div>

</div>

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

### `<autocomplete>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The text. |
| `options` | `Option<Vec<_>>` | none | What there is to pick, a list of the store, instead of options written inside. Your store filters them. The items have a `label`, which is what a pick writes, and may have a `caption` and a bool `disable`. |
| `option-label` | text | none | The field of an option that is its text. Else `label`. |
| `option-disable` | text | none | The bool field that grays an option out. Else `disable`, if it has one. |
| `label` | text | none | What it is for, inside the field. |
| `placeholder` | text | none | Shown while it is empty. |
| `empty` | yes or no | no | Nothing to suggest: hides the list. With `options` it knows by itself. |
| `max-height` | number | `288` | Higher than this, in pixels, the list scrolls. |
| `hint` | text | none | Help, under the field. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `clearable` | yes or no | no | Has a button that empties it, while there is something in it. |
| `loading` | yes or no | no | Shows a spinner. |
| `color` | color | `primary` | The color of the label and the border while it is in use. |
| `prefix` | text | none | Text in front of it, like `$`. |
| `suffix` | text | none | Text after it, like `kg`. |
| `label-color` | color | `muted` | The color of the label while it isn't in use. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `readonly` | yes or no | no | It can be read, selected and copied, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content; it also has the slots `#prepend`, `#append`, `#no-option`.

### `<select-option>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | none | The value picked. |
| `value` | text | none | What it sets `model` to. |
| `label` | text | **needed** | Its text. |
| `caption` | text | none | A smaller second line. |
| `icon` | text | none | An icon in front of the text. |
| `selected` | yes or no | none | Whether it is picked, if `model` doesn't say so. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
