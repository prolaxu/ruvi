# Select

Picks one value from a list that opens. The store has the value; `display` is what the closed field shows for it.

<div class="demo" data-demo="select-basic" data-title="Pick from a list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/select-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "m")]
    pub size: String,
}

impl Page {
    pub fn size_name(&self) -> &'static str {
        match self.size.as_str() {
            "s" => "Small",
            "l" => "Large",
            _ => "Medium",
        }
    }
}
</rscript>

<template title="Pick from a list" height="260">
    <col class="p-6">
        <select v-model="page.size" label="Size" :display="page.size_name">
            <select-option v-model="page.size" value="s" label="Small" />
            <select-option v-model="page.size" value="m" label="Medium" />
            <select-option v-model="page.size" value="l" label="Large" />
        </select>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pick from a list" height="260">
    <col class="p-6">
        <select v-model="page.size" label="Size" :display="page.size_name">
            <select-option v-model="page.size" value="s" label="Small" />
            <select-option v-model="page.size" value="m" label="Medium" />
            <select-option v-model="page.size" value="l" label="Large" />
        </select>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "m")]
    pub size: String,
}

impl Page {
    pub fn size_name(&self) -> &'static str {
        match self.size.as_str() {
            "s" => "Small",
            "l" => "Large",
            _ => "Medium",
        }
    }
}
```

</div>

</div>

The arrow keys open it. In the list, Home, End and the first letters of an option work too.

## From a list

Instead of writing the options, give it a list of your store: `:options="trip.cities"`. The items have a `value` and a `label`, or name the fields: `option-value="id"`. They may have a `caption` and a bool `disable`. The closed field shows the option's label.

With `multiple`, a bool field of each item says whether it is picked: `picked`, or the one that `option-picked` names.

<div class="demo" data-demo="select-options" data-title="From a list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/select-options.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct City {
    pub id: u32,
    pub name: String,
    pub caption: String,
    pub seen: bool,
}

#[derive(ruvi::Store)]
pub struct Trip {
    #[ruvi(default = "2")]
    pub to: String,
    #[ruvi(max = 4)]
    pub cities: Vec<City>,
}

impl Trip {
    pub fn init(&mut self) {
        let city = |id, name: &str, caption: &str| City {
            id,
            name: name.into(),
            caption: caption.into(),
            seen: false,
        };
        self.cities = vec![
            city(1, "Kathmandu", "Nepal"),
            city(2, "Lisbon", "Portugal"),
            city(3, "Nairobi", "Kenya"),
            city(4, "Quito", "Ecuador"),
        ];
    }
}
</rscript>

<template title="From a list" height="400">
    <col class="p-6 gap-4">
        <select v-model="trip.to" label="To" :options="trip.cities" option-value="id" option-label="name" />
        <select label="Been there" multiple :options="trip.cities" option-label="name" option-picked="seen" placeholder="None yet" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="From a list" height="400">
    <col class="p-6 gap-4">
        <select v-model="trip.to" label="To" :options="trip.cities" option-value="id" option-label="name" />
        <select label="Been there" multiple :options="trip.cities" option-label="name" option-picked="seen" placeholder="None yet" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct City {
    pub id: u32,
    pub name: String,
    pub caption: String,
    pub seen: bool,
}

#[derive(ruvi::Store)]
pub struct Trip {
    #[ruvi(default = "2")]
    pub to: String,
    #[ruvi(max = 4)]
    pub cities: Vec<City>,
}

impl Trip {
    pub fn init(&mut self) {
        let city = |id, name: &str, caption: &str| City {
            id,
            name: name.into(),
            caption: caption.into(),
            seen: false,
        };
        self.cities = vec![
            city(1, "Kathmandu", "Nepal"),
            city(2, "Lisbon", "Portugal"),
            city(3, "Nairobi", "Kenya"),
            city(4, "Quito", "Ecuador"),
        ];
    }
}
```

</div>

</div>

## More than one

With `multiple` the list stays open, and each option says whether it is `selected` and what a click does.

<div class="demo" data-demo="select-multiple" data-title="More than one" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/select-multiple.rui">
<div class="demo-stage" style="height:290px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub red: bool,
    pub blue: bool,
    pub green: bool,
}

impl Page {
    pub fn names(&self) -> String {
        let all = [("Red", self.red), ("Blue", self.blue), ("Green", self.green)];
        let on: Vec<_> = all.iter().filter(|c| c.1).map(|c| c.0).collect();
        on.join(", ")
    }

    pub fn clear(&mut self) {
        (self.red, self.blue, self.green) = (false, false, false);
    }
}
</rscript>

<template title="More than one" height="290">
    <col class="p-6">
        <select :model="page.names" @update:model="page.clear" label="Colors" multiple clearable placeholder="None" hint="Click as many as you like">
            <select-option label="Red" :selected="page.red" @click="page.red = !page.red" />
            <select-option label="Blue" :selected="page.blue" @click="page.blue = !page.blue" />
            <select-option label="Green" :selected="page.green" @click="page.green = !page.green" />
        </select>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="More than one" height="290">
    <col class="p-6">
        <select :model="page.names" @update:model="page.clear" label="Colors" multiple clearable placeholder="None" hint="Click as many as you like">
            <select-option label="Red" :selected="page.red" @click="page.red = !page.red" />
            <select-option label="Blue" :selected="page.blue" @click="page.blue = !page.blue" />
            <select-option label="Green" :selected="page.green" @click="page.green = !page.green" />
        </select>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub red: bool,
    pub blue: bool,
    pub green: bool,
}

impl Page {
    pub fn names(&self) -> String {
        let all = [("Red", self.red), ("Blue", self.blue), ("Green", self.green)];
        let on: Vec<_> = all.iter().filter(|c| c.1).map(|c| c.0).collect();
        on.join(", ")
    }

    pub fn clear(&mut self) {
        (self.red, self.blue, self.green) = (false, false, false);
    }
}
```

</div>

</div>

<div class="demo" data-demo="select-states" data-title="Looks and states" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/select-states.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Oslo")]
    pub city: String,
}
</rscript>

<template title="Looks and states" height="420">
    <col class="p-6 gap-3">
        <select v-model="page.city" label="Outlined" outlined clearable placeholder="Anywhere">
            <template #prepend><icon name="place" class="text-sm text-muted" /></template>
            <select-option v-model="page.city" value="Oslo" label="Oslo" caption="Norway" />
            <select-option v-model="page.city" value="Bern" label="Bern" caption="Switzerland" />
        </select>
        <select v-model="page.city" label="Filled and rounded" filled rounded>
            <select-option v-model="page.city" value="Oslo" label="Oslo" />
        </select>
        <select v-model="page.city" label="Wrong" error error-message="Too far">
            <select-option v-model="page.city" value="Oslo" label="Oslo" />
        </select>
        <select v-model="page.city" label="Loading" loading readonly />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks and states" height="420">
    <col class="p-6 gap-3">
        <select v-model="page.city" label="Outlined" outlined clearable placeholder="Anywhere">
            <template #prepend><icon name="place" class="text-sm text-muted" /></template>
            <select-option v-model="page.city" value="Oslo" label="Oslo" caption="Norway" />
            <select-option v-model="page.city" value="Bern" label="Bern" caption="Switzerland" />
        </select>
        <select v-model="page.city" label="Filled and rounded" filled rounded>
            <select-option v-model="page.city" value="Oslo" label="Oslo" />
        </select>
        <select v-model="page.city" label="Wrong" error error-message="Too far">
            <select-option v-model="page.city" value="Oslo" label="Oslo" />
        </select>
        <select v-model="page.city" label="Loading" loading readonly />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Oslo")]
    pub city: String,
}
```

</div>

</div>

With two or three choices, [radio buttons](radio.md) or a [button group](button-group.md) show them all at once.

## API

### `<select>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | none | The value picked. Not with `multiple` and `options`. |
| `options` | `Option<Vec<_>>` | none | What there is to pick, a list of the store, instead of options written inside. Its items have a `value` and a `label`, and may have a `caption` and a bool `disable`. |
| `option-value` | text | none | The field of an option that is its value. Else `value`. |
| `option-label` | text | none | The field of an option that is its text. Else `label`. |
| `option-disable` | text | none | The bool field that grays an option out. Else `disable`, if it has one. |
| `option-picked` | text | `picked` | With `multiple`, the bool field that says whether an option is picked. |
| `label` | text | none | What it is for, inside the field. |
| `display` | text | none | What the closed field shows, instead of the value. |
| `placeholder` | text | none | Shown while nothing is picked. |
| `multiple` | yes or no | no | The list stays open for more. With `options`, a bool field of each says whether it is picked; else give its options `selected` and `@click`. |
| `max-height` | number | `384` | Higher than this, in pixels, the list scrolls. |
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
| `readonly` | yes or no | no | It can be read, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. With `multiple`, do that here. |
| `@change` | Something was picked from `options`, or given up. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content; it also has the slots `#prepend`, `#append`.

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
