# Option group

Radio buttons, checkboxes or toggles for a list of your store.

## Basic

`:options` is a `Vec` of your items. Each has a `value` and a `label`, and may have a bool `disable`. `v-model` holds the `value` of the one that is picked.

With `type="checkbox"` or `type="toggle"` more than one can be on. There is no `v-model` then: a bool `picked` in each item says whether it is on.

<div class="demo" data-demo="option-group-basic" data-title="From a list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/option-group-basic.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Size {
    pub value: String,
    pub label: String,
    pub disable: bool,
}

#[derive(ruvi::Item)]
pub struct Topping {
    pub label: String,
    pub picked: bool,
}

#[derive(ruvi::Store)]
pub struct Pizza {
    #[ruvi(default = "m")]
    pub size: String,
    #[ruvi(max = 3)]
    pub sizes: Vec<Size>,
    #[ruvi(max = 4)]
    pub toppings: Vec<Topping>,
}

impl Pizza {
    pub fn init(&mut self) {
        let size = |value: &str, label: &str, disable| Size {
            value: value.into(),
            label: label.into(),
            disable,
        };
        self.sizes = vec![
            size("s", "Small", false),
            size("m", "Medium", false),
            size("l", "Large, sold out", true),
        ];
        let topping = |label: &str| Topping {
            label: label.into(),
            picked: false,
        };
        self.toppings = ["Olives", "Basil", "Capers", "Onions"].map(topping).to_vec();
    }
}
</rscript>

<template title="From a list" height="300">
    <col class="p-6 gap-4">
        <option-group v-model="pizza.size" :options="pizza.sizes" label="Size" />
        <option-group type="checkbox" :options="pizza.toppings" label="Toppings, two at most" :rules="[max_picked(2)]" inline />
        <text class="text-sm text-muted">{{ count(pizza.toppings, 'picked') }} picked: {{ join(pizza.toppings, 'picked', 'label') }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="From a list" height="300">
    <col class="p-6 gap-4">
        <option-group v-model="pizza.size" :options="pizza.sizes" label="Size" />
        <option-group type="checkbox" :options="pizza.toppings" label="Toppings, two at most" :rules="[max_picked(2)]" inline />
        <text class="text-sm text-muted">{{ count(pizza.toppings, 'picked') }} picked: {{ join(pizza.toppings, 'picked', 'label') }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Size {
    pub value: String,
    pub label: String,
    pub disable: bool,
}

#[derive(ruvi::Item)]
pub struct Topping {
    pub label: String,
    pub picked: bool,
}

#[derive(ruvi::Store)]
pub struct Pizza {
    #[ruvi(default = "m")]
    pub size: String,
    #[ruvi(max = 3)]
    pub sizes: Vec<Size>,
    #[ruvi(max = 4)]
    pub toppings: Vec<Topping>,
}

impl Pizza {
    pub fn init(&mut self) {
        let size = |value: &str, label: &str, disable| Size {
            value: value.into(),
            label: label.into(),
            disable,
        };
        self.sizes = vec![
            size("s", "Small", false),
            size("m", "Medium", false),
            size("l", "Large, sold out", true),
        ];
        let topping = |label: &str| Topping {
            label: label.into(),
            picked: false,
        };
        self.toppings = ["Olives", "Basil", "Capers", "Onions"].map(topping).to_vec();
    }
}
```

</div>

</div>

Do your items have other names for these? Say which: `option-value="id"`, `option-label="name"`, `option-disable="sold_out"`, `option-picked="done"`. The fields can be getters of the item too, but not `picked`, which is set.

`count(page.toppings, 'picked')` is how many are on, and `join(page.toppings, 'picked', 'label')` their texts, in [any expression](../reference.md#lists-in-expressions).

## In a form

It takes [`rules`](form.md#rules). For checkboxes and toggles these are `required`, `min_picked(2)` and `max_picked(3)`.

For options that look different from each other, write [radio buttons](radio.md) or [checkboxes](checkbox.md) yourself, with a `v-for`.

## API

### `<option-group>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | none | The value picked, for radio buttons. |
| `options` | `Vec<_>` | **needed** | What there is to pick: a list of the store. |
| `type` | text | `radio` | `radio`, `checkbox` or `toggle`. |
| `label` | text | none | What it is about, above the options. |
| `option-value` | text | none | The field of an option that is its value. Else `value`. |
| `option-label` | text | none | The field of an option that is its text. Else `label`. |
| `option-disable` | text | none | The bool field that grays an option out. Else `disable`, if it has one. |
| `option-picked` | text | `picked` | The bool field that says whether a checkbox or toggle is on. |
| `inline` | yes or no | no | Next to each other, as many as fit in a line. |
| `color` | color | `primary` | The color of what is on: a token's name, or any color. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `left-label` | yes or no | no | The text comes first. |
| `dense` | yes or no | no | Less space around them. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` under them. |
| `error-message` | text | none | What is wrong. |
| `disable` | yes or no | no | All of them are grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@change` | Another one is picked, or one is turned on or off. |
