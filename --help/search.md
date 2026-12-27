# Search

A search field with a button that clears it. `ruvi::Query` compares without upper and lower case, and an empty one matches everything.

<div class="demo" data-demo="search-basic" data-title="Filter a list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/search-basic.rui">
<div class="demo-stage" style="height:270px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub query: String,
    #[ruvi(max = 8)]
    pub found: Vec<Fruit>,
}

#[derive(ruvi::Item)]
pub struct Fruit {
    pub name: String,
}

impl Page {
    pub fn init(&mut self) {
        self.search();
    }

    pub fn search(&mut self) {
        let query = ruvi::Query::new(&self.query);
        let all = ["Apple", "Apricot", "Banana", "Cherry", "Mango", "Papaya"];
        let found = all.into_iter().filter(|f| query.matches(f));
        self.found = found.map(|f| Fruit { name: f.into() }).collect();
    }
}
</rscript>

<template title="Filter a list" height="270">
    <col class="p-6 gap-4">
        <search v-model="page.query" placeholder="Search fruit" @change="page.search" />
        <row class="gap-2 flex-wrap">
            <chip v-for="f in page.found" :label="f.name" clickable="false" />
        </row>
        <text v-if="page.found.len == 0" class="text-sm text-muted">No fruit is called that.</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Filter a list" height="270">
    <col class="p-6 gap-4">
        <search v-model="page.query" placeholder="Search fruit" @change="page.search" />
        <row class="gap-2 flex-wrap">
            <chip v-for="f in page.found" :label="f.name" clickable="false" />
        </row>
        <text v-if="page.found.len == 0" class="text-sm text-muted">No fruit is called that.</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub query: String,
    #[ruvi(max = 8)]
    pub found: Vec<Fruit>,
}

#[derive(ruvi::Item)]
pub struct Fruit {
    pub name: String,
}

impl Page {
    pub fn init(&mut self) {
        self.search();
    }

    pub fn search(&mut self) {
        let query = ruvi::Query::new(&self.query);
        let all = ["Apple", "Apricot", "Banana", "Cherry", "Mango", "Papaya"];
        let found = all.into_iter().filter(|f| query.matches(f));
        self.found = found.map(|f| Fruit { name: f.into() }).collect();
    }
}
```

</div>

</div>

## Looks

The looks are those of an [input](input.md#looks). `@clear` runs when the button empties it, after which `@change` runs too.

<div class="demo" data-demo="search-looks" data-title="Looks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/search-looks.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub a: String,
    pub b: String,
    #[ruvi(default = "still looking")]
    pub c: String,
}
</rscript>

<template title="Looks" height="250">
    <col class="p-6 gap-3">
        <search v-model="page.a" placeholder="Outlined" outlined color="info" />
        <search v-model="page.b" placeholder="Square and filled" filled square />
        <search v-model="page.c" loading />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks" height="250">
    <col class="p-6 gap-3">
        <search v-model="page.a" placeholder="Outlined" outlined color="info" />
        <search v-model="page.b" placeholder="Square and filled" filled square />
        <search v-model="page.c" loading />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub a: String,
    pub b: String,
    #[ruvi(default = "still looking")]
    pub c: String,
}
```

</div>

</div>

## API

### `<search>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The text. |
| `placeholder` | text | none | Shown while it is empty. |
| `loading` | yes or no | no | Shows a spinner. |
| `maxlength` | number | `0` | The most characters it takes; 0 for any number. |
| `color` | color | none | The color of the border while it has the keyboard; `$primary` if not given. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it has the keyboard. |
| `borderless` | yes or no | no | No border and no background. |
| `square` | yes or no | no | Square corners. |
| `readonly` | yes or no | no | It can be read, selected and copied, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |

Slots: `#prepend`, `#append`.
