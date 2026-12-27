# Data table

Rows and columns from the store: sorted by a click, filtered, and in pages. For a table that you write out yourself, with a `<tr>` for each row, there is [Table](table.md).

## Basic

The rows are any list of a store, the columns a list of `ruvi::Column`s. The table works out which rows to show, and in which order. Your list stays as it is.

<div class="demo" data-demo="data-table-basic" data-title="Sorted, filtered, in pages" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-basic.rui">
<div class="demo-stage" style="height:450px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub search: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub price: f32,
    pub added: String,
}

impl Part {
    /// How the price is shown; it is sorted by the number.
    pub fn cost(&self) -> String {
        format!("{:.2} €", self.price)
    }
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().width(100.0).sortable(),
            ruvi::Column::new("price", "Price").format("cost").right().width(100.0).sortable(),
            ruvi::Column::new("added", "Added").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: usize| Part {
            name: format!("{} M{}", names[i % 7], i % 9 + 2),
            stock: (i * 131 % 900) as u32,
            price: (i * 47 % 1_300) as f32 / 100.0,
            added: format!("2026-{:02}-{:02}", i % 12 + 1, i * 5 % 28 + 1),
        };
        self.parts = (0..95).map(part).collect();
    }
}
</rscript>

<template title="Sorted, filtered, in pages" height="450">
    <col class="p-6">
        <data-table title="Parts" :rows="page.parts" :columns="page.columns" :filter="page.search" rows-per-page="5">
            <template #top-right><search class="w-56" v-model="page.search" placeholder="Find a part" /></template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sorted, filtered, in pages" height="450">
    <col class="p-6">
        <data-table title="Parts" :rows="page.parts" :columns="page.columns" :filter="page.search" rows-per-page="5">
            <template #top-right><search class="w-56" v-model="page.search" placeholder="Find a part" /></template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub search: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub price: f32,
    pub added: String,
}

impl Part {
    /// How the price is shown; it is sorted by the number.
    pub fn cost(&self) -> String {
        format!("{:.2} €", self.price)
    }
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().width(100.0).sortable(),
            ruvi::Column::new("price", "Price").format("cost").right().width(100.0).sortable(),
            ruvi::Column::new("added", "Added").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: usize| Part {
            name: format!("{} M{}", names[i % 7], i % 9 + 2),
            stock: (i * 131 % 900) as u32,
            price: (i * 47 % 1_300) as f32 / 100.0,
            added: format!("2026-{:02}-{:02}", i % 12 + 1, i * 5 % 28 + 1),
        };
        self.parts = (0..95).map(part).collect();
    }
}
```

</div>

</div>

A column has a `name` and a `label`, and these if you need them:

| | What it does |
|---|---|
| `.field("price")` | The member of the row that is in it, if that isn't the column's name: a field, or a method like `pub fn total(&self) -> f32`. |
| `.format("cost")` | Another member that is shown instead. The rows are still sorted by the field. |
| `.sortable()` | A click on its head sorts by it. |
| `.width(90.0)` | Its width in pixels. The columns without one share the rest. |
| `.right()`, `.center()` | Where its texts are. |
| `.hidden()` | Not shown. `hidden` is a field, so the store can switch it. |
| `.required()` | Always shown: the user can't put it away. |

A field can be a number, a text or a `bool`. Numbers sort as numbers. Texts sort without regard to capitals, with `Part 2` before `Part 10`. Write dates as `2026-12-31`, and they are in the right order too; a `format` can show them another way. Rows that are equal stay in the order of the list.

## Sorting

A click on a head sorts up, a second one down, a third puts the rows back. With `binary-state-sort` there is no third, and `column-sort-order="da"` begins with down. Tab goes from head to head; Enter and Space do what a click does. `sort-by="price" descending` is where the table begins, and `v-model:sort-by` and `v-model:descending` tell the store.

## Filter

`filter` keeps the rows that have the text in one of the shown columns, as it is shown there. When it changes, the table goes back to page 1.

## The store's own choice

For another filter, or an order that no column has, give `order`: a `Vec<usize>` with the places of the rows to show. A click on a head then sorts these.

<div class="demo" data-demo="data-table-order" data-title="In the store&#x27;s order" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-order.rui">
<div class="demo-stage" style="height:390px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    /// The rows to show, by their places in `parts`: all that are left, the fewest first.
    pub scarce: Vec<usize>,
    pub few: bool,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
        let all = [("Bolt", 40), ("Nut", 0), ("Gear", 12), ("Axle", 3), ("Spring", 260), ("Bearing", 7)];
        self.parts = all.map(|(name, stock)| Part { name: name.into(), stock }).into();
        self.pick();
    }

    pub fn pick(&mut self) {
        let (parts, few) = (&self.parts, self.few);
        self.scarce = (0..parts.len()).filter(|&i| !few || parts[i].stock < 20).collect();
        self.scarce.sort_by_key(|&i| parts[i].stock);
    }
}
</rscript>

<template title="In the store's order" height="390">
    <col class="p-6">
        <data-table hide-bottom :rows="page.parts" :columns="page.columns" :order="page.scarce">
            <template #top-left><toggle v-model="page.few" label="Less than 20" @update:model="page.pick" /></template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In the store's order" height="390">
    <col class="p-6">
        <data-table hide-bottom :rows="page.parts" :columns="page.columns" :order="page.scarce">
            <template #top-left><toggle v-model="page.few" label="Less than 20" @update:model="page.pick" /></template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    /// The rows to show, by their places in `parts`: all that are left, the fewest first.
    pub scarce: Vec<usize>,
    pub few: bool,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
        let all = [("Bolt", 40), ("Nut", 0), ("Gear", 12), ("Axle", 3), ("Spring", 260), ("Bearing", 7)];
        self.parts = all.map(|(name, stock)| Part { name: name.into(), stock }).into();
        self.pick();
    }

    pub fn pick(&mut self) {
        let (parts, few) = (&self.parts, self.few);
        self.scarce = (0..parts.len()).filter(|&i| !few || parts[i].stock < 20).collect();
        self.scarce.sort_by_key(|&i| parts[i].stock);
    }
}
```

</div>

</div>

## Pages

`rows-per-page` is 10 if you don't say, and 0 shows all. `rows-per-page-options="5,10,25,0"` is what the user can choose from; without any there is no choice. `v-model:page` and `v-model:rows-per-page` keep them in the store.

A page can't have more rows than the list's `max`, which is 100 if you don't say. Set it as low as you can, like `#[ruvi(max = 25)]`: the table keeps room for that many.

## Pick rows

`selection="multiple"` puts a checkbox in front of each row, and one in the head for all that are shown, half checked while only some are picked. `selection="single"` lets one be picked.

<div class="demo" data-demo="data-table-select" data-title="Pick rows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-select.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    /// The numbers of the picked parts, one on each line.
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub number: u32,
    pub name: String,
    pub stock: u32,
    pub added: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().width(100.0).sortable(),
            ruvi::Column::new("added", "Added").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: usize| Part {
            number: i as u32 + 100,
            name: format!("{} M{}", names[i % 7], i % 9 + 2),
            stock: (i * 131 % 900) as u32,
            added: format!("2026-{:02}-{:02}", i % 12 + 1, i * 5 % 28 + 1),
        };
        self.parts = (0..18).map(part).collect();
        self.picked = "101\n103".into();
    }

    pub fn throw_away(&mut self) {
        let picked = std::mem::take(&mut self.picked);
        self.parts.retain(|p| !picked.lines().any(|n| n == p.number.to_string()));
    }
}
</rscript>

<template title="Pick rows" height="420">
    <col class="p-6">
        <data-table title="Parts" selection="multiple" row-key="number" v-model:selected="page.picked" :rows="page.parts" :columns="page.columns" rows-per-page="5">
            <template #top-selection="{ count }">
                <text class="text-lg font-semibold">{{ count }} picked</text>
                <btn size="sm" color="negative" icon="delete" label="Throw away" @click="page.throw_away" />
            </template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pick rows" height="420">
    <col class="p-6">
        <data-table title="Parts" selection="multiple" row-key="number" v-model:selected="page.picked" :rows="page.parts" :columns="page.columns" rows-per-page="5">
            <template #top-selection="{ count }">
                <text class="text-lg font-semibold">{{ count }} picked</text>
                <btn size="sm" color="negative" icon="delete" label="Throw away" @click="page.throw_away" />
            </template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    /// The numbers of the picked parts, one on each line.
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub number: u32,
    pub name: String,
    pub stock: u32,
    pub added: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().width(100.0).sortable(),
            ruvi::Column::new("added", "Added").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: usize| Part {
            number: i as u32 + 100,
            name: format!("{} M{}", names[i % 7], i % 9 + 2),
            stock: (i * 131 % 900) as u32,
            added: format!("2026-{:02}-{:02}", i % 12 + 1, i * 5 % 28 + 1),
        };
        self.parts = (0..18).map(part).collect();
        self.picked = "101\n103".into();
    }

    pub fn throw_away(&mut self) {
        let picked = std::mem::take(&mut self.picked);
        self.parts.retain(|p| !picked.lines().any(|n| n == p.number.to_string()));
    }
}
```

</div>

</div>

`v-model:selected` has the keys of the picked rows, one on each line: `self.selected.lines()` goes through them, and `lines(page.selected)` counts them. `row-key` names the field that is the key, which no two rows may share. Without it, the key is the row's place in the list, so rows that go away or move would pass their mark to others.

Rows stay picked on other pages, in another order, and when the filter hides them. With Shift, a click on a checkbox or the space bar changes all rows from the last one to this. `@selection` runs when the user changed something, with how many rows and whether they were picked. The slot `top-selection` is what the top shows while something is picked, in the place of the title: buttons for what can be done with the rows. It gets their `count`.

## Rows that open

With the slot `expand` every row has an arrow, and what is in the slot shows below a row that is open. It gets the `row` and its `index`.

<div class="demo" data-demo="data-table-expand" data-title="Rows that open, columns to choose" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-expand.rui">
<div class="demo-stage" style="height:430px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub orders: Vec<Order>,
    pub columns: Vec<ruvi::Column>,
}

#[derive(ruvi::Item)]
pub struct Order {
    pub number: String,
    pub name: String,
    pub total: f32,
    pub address: String,
    pub things: String,
}

impl Order {
    pub fn price(&self) -> String {
        format!("{:.2} €", self.total)
    }
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("number", "Order").width(80.0).sortable().required(),
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("total", "Total").format("price").right().width(90.0).sortable(),
            ruvi::Column::new("address", "Address").hidden(),
        ];
        let order = |number: &str, name: &str, total, address: &str, things: &str| Order {
            number: number.into(),
            name: name.into(),
            total,
            address: address.into(),
            things: things.into(),
        };
        self.orders = vec![
            order("A-1204", "Mira Lang", 48.5, "Graz", "2 lamps, 1 cable"),
            order("A-1207", "Jonas Berg", 129.0, "Oslo", "1 desk"),
            order("A-1211", "Ana Costa", 17.25, "Porto", "3 notebooks, 12 pencils"),
            order("A-1212", "Li Wei", 64.0, "Vienna", "1 chair cushion, 2 hooks, 1 rack"),
        ];
    }
}
</rscript>

<template title="Rows that open, columns to choose" height="430">
    <col class="p-6">
        <data-table title="Orders" column-chooser row-key="number" expanded="A-1207" separator="horizontal" hide-bottom :rows="page.orders" :columns="page.columns">
            <template #expand="{ row }">
                <col class="p-3 gap-1 rounded-lg bg-surface-2">
                    <text class="text-sm font-semibold">{{ row.things }}</text>
                    <text class="text-sm text-muted">To {{ row.name }}, {{ row.address }}</text>
                </col>
            </template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rows that open, columns to choose" height="430">
    <col class="p-6">
        <data-table title="Orders" column-chooser row-key="number" expanded="A-1207" separator="horizontal" hide-bottom :rows="page.orders" :columns="page.columns">
            <template #expand="{ row }">
                <col class="p-3 gap-1 rounded-lg bg-surface-2">
                    <text class="text-sm font-semibold">{{ row.things }}</text>
                    <text class="text-sm text-muted">To {{ row.name }}, {{ row.address }}</text>
                </col>
            </template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub orders: Vec<Order>,
    pub columns: Vec<ruvi::Column>,
}

#[derive(ruvi::Item)]
pub struct Order {
    pub number: String,
    pub name: String,
    pub total: f32,
    pub address: String,
    pub things: String,
}

impl Order {
    pub fn price(&self) -> String {
        format!("{:.2} €", self.total)
    }
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("number", "Order").width(80.0).sortable().required(),
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("total", "Total").format("price").right().width(90.0).sortable(),
            ruvi::Column::new("address", "Address").hidden(),
        ];
        let order = |number: &str, name: &str, total, address: &str, things: &str| Order {
            number: number.into(),
            name: name.into(),
            total,
            address: address.into(),
            things: things.into(),
        };
        self.orders = vec![
            order("A-1204", "Mira Lang", 48.5, "Graz", "2 lamps, 1 cable"),
            order("A-1207", "Jonas Berg", 129.0, "Oslo", "1 desk"),
            order("A-1211", "Ana Costa", 17.25, "Porto", "3 notebooks, 12 pencils"),
            order("A-1212", "Li Wei", 64.0, "Vienna", "1 chair cushion, 2 hooks, 1 rack"),
        ];
    }
}
```

</div>

</div>

`v-model:expanded` has the keys of the open rows, one on each line, as `selected` has those of the picked ones, and `row-key` counts for both. With `expand-single` one row is open at a time. Cards open too. Rows with `virtual-scroll` don't: they are all equally high.

## Columns the user chooses

`column-chooser` puts a button at the top, with a menu of the columns. What is chosen is in `v-model:visible-columns`, as names with commas between them, which you can save and give back. While it is empty, all columns show that aren't `hidden`; a hidden one is in the menu too, for those who want it. One with `required()` isn't, and always shows. The filter searches only what shows.

## Rows from a server

With `rows-number`, how many rows the server has, `rows` are only those of the page on screen. The table neither sorts nor filters them: it runs `@request` at the start, and whenever the user wants something else.

<div class="demo" data-demo="data-table-server" data-title="Rows from a server" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-server.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub cities: Vec<City>,
    pub columns: Vec<ruvi::Column>,
    /// How many the server has.
    pub count: f32,
    pub loading: bool,
    pub search: String,
    #[ruvi(skip)]
    load: ruvi::Background<(Vec<City>, usize)>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
    pub people: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "City").sortable(),
            ruvi::Column::new("people", "People, thousands").right().sortable(),
        ];
    }

    pub fn fetch(&mut self, page: i32, many: i32, sort_by: String, descending: bool, filter: String) {
        self.loading = true;
        // A new one: answers that are still on their way to the old one get lost.
        self.load = ruvi::Background::default();
        self.load.run(move || ask_server(page, many, &sort_by, descending, &filter));
    }

    pub fn on_background(&mut self) {
        while let Some((cities, count)) = self.load.take() {
            self.cities = cities;
            self.count = count as f32;
            self.loading = false;
        }
    }
}

/// Stands in for a request over the network.
fn ask_server(page: i32, many: i32, sort_by: &str, descending: bool, filter: &str) -> (Vec<City>, usize) {
    let names = "Oslo Bergen Kyiv Lisbon Porto Madrid Rome Turin Vienna Graz Prague Brno Warsaw Gdansk Berlin Munich Paris Lyon Bern Basel Athens Patras Dublin Cork";
    let city = |(i, n): (usize, &str)| City { name: n.into(), people: 100 + (i * 739 % 3500) as u32 };
    let mut found: Vec<City> = names.split(' ').enumerate().map(city).collect();
    found.retain(|c| c.name.to_lowercase().contains(&filter.to_lowercase()));
    match sort_by {
        "name" => found.sort_by(|a, b| a.name.cmp(&b.name)),
        "people" => found.sort_by_key(|c| c.people),
        _ => {}
    }
    if descending {
        found.reverse();
    }
    let count = found.len();
    let from = ((page - 1) * many) as usize;
    (found.into_iter().skip(from).take(many as usize).collect(), count)
}
</rscript>

<template title="Rows from a server" height="400">
    <col class="p-6">
        <data-table title="Cities" :rows-number="page.count" :loading="page.loading" :filter="page.search" rows-per-page="5" rows-per-page-options="5,10"
                    :rows="page.cities" :columns="page.columns" @request="page.fetch">
            <template #top-right><search v-model="page.search" debounce="300" class="w-48" /></template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rows from a server" height="400">
    <col class="p-6">
        <data-table title="Cities" :rows-number="page.count" :loading="page.loading" :filter="page.search" rows-per-page="5" rows-per-page-options="5,10"
                    :rows="page.cities" :columns="page.columns" @request="page.fetch">
            <template #top-right><search v-model="page.search" debounce="300" class="w-48" /></template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub cities: Vec<City>,
    pub columns: Vec<ruvi::Column>,
    /// How many the server has.
    pub count: f32,
    pub loading: bool,
    pub search: String,
    #[ruvi(skip)]
    load: ruvi::Background<(Vec<City>, usize)>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
    pub people: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "City").sortable(),
            ruvi::Column::new("people", "People, thousands").right().sortable(),
        ];
    }

    pub fn fetch(&mut self, page: i32, many: i32, sort_by: String, descending: bool, filter: String) {
        self.loading = true;
        // A new one: answers that are still on their way to the old one get lost.
        self.load = ruvi::Background::default();
        self.load.run(move || ask_server(page, many, &sort_by, descending, &filter));
    }

    pub fn on_background(&mut self) {
        while let Some((cities, count)) = self.load.take() {
            self.cities = cities;
            self.count = count as f32;
            self.loading = false;
        }
    }
}

/// Stands in for a request over the network.
fn ask_server(page: i32, many: i32, sort_by: &str, descending: bool, filter: &str) -> (Vec<City>, usize) {
    let names = "Oslo Bergen Kyiv Lisbon Porto Madrid Rome Turin Vienna Graz Prague Brno Warsaw Gdansk Berlin Munich Paris Lyon Bern Basel Athens Patras Dublin Cork";
    let city = |(i, n): (usize, &str)| City { name: n.into(), people: 100 + (i * 739 % 3500) as u32 };
    let mut found: Vec<City> = names.split(' ').enumerate().map(city).collect();
    found.retain(|c| c.name.to_lowercase().contains(&filter.to_lowercase()));
    match sort_by {
        "name" => found.sort_by(|a, b| a.name.cmp(&b.name)),
        "people" => found.sort_by_key(|c| c.people),
        _ => {}
    }
    if descending {
        found.reverse();
    }
    let count = found.len();
    let from = ((page - 1) * many) as usize;
    (found.into_iter().skip(from).take(many as usize).collect(), count)
}
```

</div>

</div>

The method that `@request` runs gets the page, from 1, the rows per page, the name of the column to sort by or an empty text, whether from the highest down, and the filter:

```rust
pub fn fetch(&mut self, page: i32, many: i32, sort_by: String, descending: bool, filter: String) {
    self.loading = true;
    self.load = ruvi::Background::default(); // forgets what is still on its way
    self.load.run(move || ask_server(page, many, &sort_by, descending, &filter));
}
```

**Answers can come late.** While somebody types a filter, the answer for "bo" may come after the one for "bolt", and would replace it. The second line prevents that: each request has a `Background` of its own, and what is sent to the old one gets lost. If your answers come another way, like over a connection that stays open, count the requests, send the number along, and drop every answer whose number isn't the last:

```rust
self.asked += 1;
let number = self.asked;
// ... and when an answer comes:
if answer.number == self.asked {
    self.rows = answer.rows;
}
```

Give the filter's field a `debounce="300"`, so that not every letter is a request. `loading` dims the rows and keeps clicks off them. Start with `rows-number` at 0; the pages come with the first answer. To load the same rows again, call your method with what it got last. The table can show as many rows of a page as the list's `max`, and never asks for more.

## Cells of your own

The slot `body-cell` is what every cell shows. It gets the `row`, the `column`, the `value` as text, and the `index` of the row in your list. `header-cell` does the same for the heads, and `body` for a whole row. A head of your own doesn't sort by itself.

<div class="demo" data-demo="data-table-cells" data-title="Cells of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-cells.rui">
<div class="demo-stage" style="height:290px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub said: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub by: String,
    pub stock: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("by", "Made by").sortable(),
            ruvi::Column::new("stock", "In stock").width(110.0).sortable(),
            ruvi::Column::new("more", "").right().width(90.0),
        ];
        let all = [("Bolt", "Ada Holm", 0), ("Gear", "Ben Ortiz", 12), ("Axle", "Cleo Park", 240)];
        self.parts = all.map(|(name, by, stock)| Part { name: name.into(), by: by.into(), stock }).into();
    }

    pub fn order(&mut self, name: &str) {
        self.said = format!("{name} is on its way");
    }
}
</rscript>

<template title="Cells of your own" height="290">
    <col class="p-6 gap-3">
        <data-table hide-bottom :rows="page.parts" :columns="page.columns">
            <template #body-cell="{ row, column, value }">
                <row v-if="column.name == 'by'" class="gap-2 items-center"><avatar size="xs" :label="letter(row.by, 0)" /><text class="text-sm">{{ value }}</text></row>
                <badge v-if="column.name == 'stock'" :label="row.stock == 0 ? 'None' : value" :color="row.stock == 0 ? $danger : $positive" />
                <btn v-if="column.name == 'more'" size="sm" flat label="Order" @click="page.order(row.name)" />
                <text v-if="column.name == 'name'" class="text-sm font-semibold">{{ value }}</text>
            </template>
        </data-table>
        <text class="text-sm text-muted">{{ page.said }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Cells of your own" height="290">
    <col class="p-6 gap-3">
        <data-table hide-bottom :rows="page.parts" :columns="page.columns">
            <template #body-cell="{ row, column, value }">
                <row v-if="column.name == 'by'" class="gap-2 items-center"><avatar size="xs" :label="letter(row.by, 0)" /><text class="text-sm">{{ value }}</text></row>
                <badge v-if="column.name == 'stock'" :label="row.stock == 0 ? 'None' : value" :color="row.stock == 0 ? $danger : $positive" />
                <btn v-if="column.name == 'more'" size="sm" flat label="Order" @click="page.order(row.name)" />
                <text v-if="column.name == 'name'" class="text-sm font-semibold">{{ value }}</text>
            </template>
        </data-table>
        <text class="text-sm text-muted">{{ page.said }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub said: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub by: String,
    pub stock: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("by", "Made by").sortable(),
            ruvi::Column::new("stock", "In stock").width(110.0).sortable(),
            ruvi::Column::new("more", "").right().width(90.0),
        ];
        let all = [("Bolt", "Ada Holm", 0), ("Gear", "Ben Ortiz", 12), ("Axle", "Cleo Park", 240)];
        self.parts = all.map(|(name, by, stock)| Part { name: name.into(), by: by.into(), stock }).into();
    }

    pub fn order(&mut self, name: &str) {
        self.said = format!("{name} is on its way");
    }
}
```

</div>

</div>

## Looks and loading

<div class="demo" data-demo="data-table-looks" data-title="Lines, less space, loading" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-looks.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub busy: bool,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub shelf: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").center().sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
        let part = |i: usize| Part {
            name: format!("Part {}", i * 7 % 40 + 1),
            stock: (i * 131 % 900) as u32,
            shelf: format!("{}{}", ["A", "B", "C"][i % 3], i % 8 + 1),
        };
        self.parts = (0..40).map(part).collect();
    }
}
</rscript>

<template title="Lines, less space, loading" height="330">
    <col class="p-6 gap-3">
        <toggle v-model="page.busy" label="Loading" />
        <data-table dense square separator="cell" :loading="page.busy" sort-by="stock" descending rows-per-page="5" rows-per-page-options="" :rows="page.parts" :columns="page.columns" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Lines, less space, loading" height="330">
    <col class="p-6 gap-3">
        <toggle v-model="page.busy" label="Loading" />
        <data-table dense square separator="cell" :loading="page.busy" sort-by="stock" descending rows-per-page="5" rows-per-page-options="" :rows="page.parts" :columns="page.columns" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub busy: bool,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub shelf: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").center().sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
        let part = |i: usize| Part {
            name: format!("Part {}", i * 7 % 40 + 1),
            stock: (i * 131 % 900) as u32,
            shelf: format!("{}{}", ["A", "B", "C"][i % 3], i % 8 + 1),
        };
        self.parts = (0..40).map(part).collect();
    }
}
```

</div>

</div>

## Thousands of rows

Pages can come from a list of any length. To scroll through all of it instead, use `virtual-scroll` and give the table a height. Then only the rows on screen are laid out, and all are equally high, so `wrap-cells` doesn't go with it.

<div class="demo" data-demo="data-table-virtual" data-title="Ten thousand rows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-virtual.rui">
<div class="demo-stage" style="height:430px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub search: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub number: u32,
    pub name: String,
    pub shelf: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("number", "No.").width(80.0).sortable(),
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: u32| Part {
            number: i + 1,
            name: format!("{} {}", names[i as usize * 3 % 7], i * 7919 % 10_007),
            shelf: format!("{}{:02}", ["A", "B", "C", "D"][i as usize % 4], i % 60),
        };
        self.parts = (0..10_000).map(part).collect();
    }
}
</rscript>

<template title="Ten thousand rows" height="430">
    <col class="p-6">
        <data-table class="h-96" title="All parts" virtual-scroll dense :rows="page.parts" :columns="page.columns" :filter="page.search">
            <template #top-right><search class="w-48" v-model="page.search" /></template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Ten thousand rows" height="430">
    <col class="p-6">
        <data-table class="h-96" title="All parts" virtual-scroll dense :rows="page.parts" :columns="page.columns" :filter="page.search">
            <template #top-right><search class="w-48" v-model="page.search" /></template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 25)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub search: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub number: u32,
    pub name: String,
    pub shelf: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("number", "No.").width(80.0).sortable(),
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").sortable(),
        ];
        let names = ["Bolt", "Nut", "Washer", "Gear", "Axle", "Spring", "Bearing"];
        let part = |i: u32| Part {
            number: i + 1,
            name: format!("{} {}", names[i as usize * 3 % 7], i * 7919 % 10_007),
            shelf: format!("{}{:02}", ["A", "B", "C", "D"][i as usize % 4], i % 60),
        };
        self.parts = (0..10_000).map(part).collect();
    }
}
```

</div>

</div>

## On a phone

A column without a width is never narrower than 90 pixels, or 80 if it is `dense`. Where they don't all fit, the table scrolls sideways, its heads too. `min-width` sets another limit, and `sticky-column` keeps the first column, and the checkboxes, in view meanwhile.

With `grid-below="600"` the rows are cards instead where the table has less room than that. It goes by the table, not by the window, so it is right in a drawer too. `grid` makes them cards everywhere. As many stand beside each other as fit, each at least `card-width` wide.

<div class="demo" data-demo="data-table-cards" data-title="Cards where it is narrow" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-cards.rui">
<div class="demo-stage" style="height:640px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 12)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub shelf: String,
    pub made: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
            ruvi::Column::new("made", "Made").sortable(),
        ];
        let part = |i: usize| Part {
            name: format!("Part {}", i * 7 % 40 + 1),
            stock: (i * 131 % 900) as u32,
            shelf: format!("{}{}", ["A", "B", "C"][i % 3], i % 8 + 1),
            made: format!("2026-{:02}-{:02}", i * 5 % 12 + 1, i * 11 % 28 + 1),
        };
        self.parts = (0..40).map(part).collect();
    }
}
</rscript>

<template title="Cards where it is narrow" height="640">
    <scroll class="h-screen p-6">
        <data-table title="Parts" grid-below="600" selection="multiple" row-key="name" v-model:selected="page.picked" rows-per-page="4" rows-per-page-options="" :rows="page.parts" :columns="page.columns" />
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Cards where it is narrow" height="640">
    <scroll class="h-screen p-6">
        <data-table title="Parts" grid-below="600" selection="multiple" row-key="name" v-model:selected="page.picked" rows-per-page="4" rows-per-page-options="" :rows="page.parts" :columns="page.columns" />
    </scroll>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 12)]
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: u32,
    pub shelf: String,
    pub made: String,
}

impl Page {
    pub fn init(&mut self) {
        self.columns = vec![
            ruvi::Column::new("name", "Part").sortable(),
            ruvi::Column::new("shelf", "Shelf").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
            ruvi::Column::new("made", "Made").sortable(),
        ];
        let part = |i: usize| Part {
            name: format!("Part {}", i * 7 % 40 + 1),
            stock: (i * 131 % 900) as u32,
            shelf: format!("{}{}", ["A", "B", "C"][i % 3], i % 8 + 1),
            made: format!("2026-{:02}-{:02}", i * 5 % 12 + 1, i * 11 % 28 + 1),
        };
        self.parts = (0..40).map(part).collect();
    }
}
```

</div>

</div>

A card has the names of the columns and their values, with your `body-cell` if you have one. The slot `item` fills it another way; it gets the `row`, its `index` and whether it is `selected`. Border, checkbox and clicks are the table's. Instead of the heads there is a menu to sort by, unless you `hide-header`. Cards have different heights, so `virtual-scroll` doesn't count for them: they come in pages.

## A head that stays

`sticky-header` keeps the head at the top of the page, or of the `<scroll>` around the table, until its last row has gone by. In a `<layout>` it stops below the header of that; `sticky-top` moves it further down. With `virtual-scroll` the head always stays.

<div class="demo" data-demo="data-table-sticky" data-title="A head and a column that stay" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/data-table-sticky.rui">
<div class="demo-stage" style="height:380px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 30)]
    pub cities: Vec<City>,
    pub columns: Vec<ruvi::Column>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
    pub spring: f32,
    pub summer: f32,
    pub autumn: f32,
    pub winter: f32,
    pub rain: u32,
    pub sun: u32,
}

impl Page {
    pub fn init(&mut self) {
        let column = |name, label| ruvi::Column::new(name, label).right().width(90.0).sortable();
        self.columns = vec![
            ruvi::Column::new("name", "City").width(100.0).sortable(),
            column("spring", "Spring"),
            column("summer", "Summer"),
            column("autumn", "Autumn"),
            column("winter", "Winter"),
            column("rain", "Rain, mm"),
            column("sun", "Sun, h"),
        ];
        let names = "Oslo Bergen Kyiv Lisbon Porto Madrid Rome Turin Vienna Graz Prague Brno Warsaw Gdansk Berlin Munich Paris Lyon Bern Basel Athens Patras Dublin Cork";
        let city = |(i, name): (usize, &str)| {
            let at = |low: i32, n: usize| (low + (i * n % 90) as i32) as f32 / 10.0;
            City {
                name: name.into(),
                spring: at(60, 37),
                summer: at(170, 53),
                autumn: at(80, 41),
                winter: at(-40, 29),
                rain: 400 + (i * 137 % 1200) as u32,
                sun: 1300 + (i * 211 % 1500) as u32,
            }
        };
        self.cities = names.split(' ').enumerate().map(city).collect();
    }
}
</rscript>

<template title="A head and a column that stay" height="380">
    <scroll class="h-screen p-6">
        <data-table sticky-header sticky-column separator="horizontal" selection="multiple" row-key="name" rows-per-page="0" hide-bottom :rows="page.cities" :columns="page.columns" />
        <box class="pt-6"><text class="text-muted">The head leaves with its table.</text></box>
        <box class="h-40" />
    </scroll>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A head and a column that stay" height="380">
    <scroll class="h-screen p-6">
        <data-table sticky-header sticky-column separator="horizontal" selection="multiple" row-key="name" rows-per-page="0" hide-bottom :rows="page.cities" :columns="page.columns" />
        <box class="pt-6"><text class="text-muted">The head leaves with its table.</text></box>
        <box class="h-40" />
    </scroll>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 30)]
    pub cities: Vec<City>,
    pub columns: Vec<ruvi::Column>,
}

#[derive(ruvi::Item)]
pub struct City {
    pub name: String,
    pub spring: f32,
    pub summer: f32,
    pub autumn: f32,
    pub winter: f32,
    pub rain: u32,
    pub sun: u32,
}

impl Page {
    pub fn init(&mut self) {
        let column = |name, label| ruvi::Column::new(name, label).right().width(90.0).sortable();
        self.columns = vec![
            ruvi::Column::new("name", "City").width(100.0).sortable(),
            column("spring", "Spring"),
            column("summer", "Summer"),
            column("autumn", "Autumn"),
            column("winter", "Winter"),
            column("rain", "Rain, mm"),
            column("sun", "Sun, h"),
        ];
        let names = "Oslo Bergen Kyiv Lisbon Porto Madrid Rome Turin Vienna Graz Prague Brno Warsaw Gdansk Berlin Munich Paris Lyon Bern Basel Athens Patras Dublin Cork";
        let city = |(i, name): (usize, &str)| {
            let at = |low: i32, n: usize| (low + (i * n % 90) as i32) as f32 / 10.0;
            City {
                name: name.into(),
                spring: at(60, 37),
                summer: at(170, 53),
                autumn: at(80, 41),
                winter: at(-40, 29),
                rain: 400 + (i * 137 % 1200) as u32,
                sun: 1300 + (i * 211 % 1500) as u32,
            }
        };
        self.cities = names.split(' ').enumerate().map(city).collect();
    }
}
```

</div>

</div>

## Screen readers

The table is read with its rows, cells and column heads, and a head says how it is sorted. Picked rows are read as selected, and each checkbox by the first column of its row. `title` names the table; without one, give it an `aria-label`.

## API

### `<data-table>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `rows` | `Vec<_>` | **needed** | The rows: a list of the store. On a page it shows as many as the list's `max`, which is 100 if you don't say. |
| `columns` | `Vec<_>` | **needed** | The columns: a list of `ruvi::Column`s in a store. |
| `title` | text | none | What it is about, above the table. |
| `aria-label` | text | none | Its name for screen readers, if it has no `title`. |
| `filter` | text | none | Shows only the rows that have this text in a column, in small or capital letters. |
| `sort-by` | text | none | The name of the column it is sorted by; empty for none. |
| `descending` | yes or no | no | It is sorted downwards. |
| `binary-state-sort` | yes or no | no | A click on a head sorts up, then down, and doesn't go back to unsorted. |
| `column-sort-order` | text | `ad` | What the first click on a head does: `ad` sorts up, `da` down. |
| `order` | `Option<Vec<_>>` | none | The store's own choice of rows, in its own order: a `Vec<usize>` of their places in `rows`. A click on a head sorts these. |
| `page` | number | `1` | The page, from 1. |
| `rows-per-page` | number | `10` | How many rows are on a page; 0 for all of them. |
| `rows-per-page-options` | text | `5,10,25,50,0` | What the user can choose for that, with commas; 0 for all. |
| `virtual-scroll` | yes or no | no | For thousands of rows without pages: lays out only those on screen. The table needs a height for that, like `class="h-96"`. |
| `selection` | text | `none` | Which rows can be picked, with a checkbox in front of each: `none`, `single` or `multiple`. |
| `selected` | text | none | The keys of the picked rows, one on each line. They stay picked on other pages and in another order. |
| `row-key` | text | none | The member of the rows that no two have alike, like an `id`, to tell them apart in `selected`. Without it, that is their place in `rows`, from 0. |
| `clickable` | yes or no | no | The rows answer to the pointer and the keyboard, for `@row-click`. |
| `loading` | yes or no | no | The rows are on their way: grayed out, without clicks. |
| `min-width` | number | `0` | Where there is less room than this, in pixels, it scrolls sideways. By itself that is when the columns without a width get narrower than 90, or 80 with `dense`. |
| `bordered` | yes or no | yes | A line around it. |
| `flat` | yes or no | no | Not filled: what it is in shows through. |
| `square` | yes or no | no | Without round corners. |
| `dense` | yes or no | no | Less space in its rows. |
| `separator` | text | `horizontal` | Lines between the rows (`horizontal`), the columns (`vertical`), both (`cell`), or `none`. |
| `wrap-cells` | yes or no | no | Long text goes on in a second line; if not, it ends in `…`. |
| `hide-header` | yes or no | no | Without the names of the columns. |
| `hide-bottom` | yes or no | no | Without what is below the rows. |
| `hide-pagination` | yes or no | no | Without the arrows to other pages, if you have your own &lt;pagination>. |
| `hide-no-data` | yes or no | no | Says nothing when there are no rows. |
| `no-data-label` | text | none | What it says when there are no rows. In the user's language if not given. |
| `no-results-label` | text | none | What it says when no row has the text of the filter. |
| `rows-per-page-label` | text | none | What it says in front of the choice of rows per page. |
| `visible-columns` | text | none | The names of the columns that show, with a comma between them. Empty: all that aren't `hidden`. |
| `column-chooser` | yes or no | no | A button at the top with a menu in which the user chooses the columns, but not whether those with `required()` show. |
| `expanded` | text | none | The keys of the rows that are open, one on each line, for the slot `expand`. |
| `expand-single` | yes or no | no | Opening a row closes the one that was open. |
| `rows-number` | number | `-1` | How many rows a server has. Then `rows` are only those of this page, and `@request` says which to fetch. -1: all rows are in `rows`. |
| `sticky-header` | yes or no | no | The head stays in view while the rows go by under it, in the page or in a `<scroll>`. With `virtual-scroll` it does anyway. |
| `sticky-top` | number | `0` | So far from the top, in pixels, like under a header that stays there too. |
| `sticky-column` | yes or no | no | The first column stays at the left while the others scroll sideways. |
| `grid` | yes or no | no | Each row is a card, not a line of a table. |
| `grid-below` | number | `0` | Where the table has less room than this, in pixels, its rows are cards, like on a phone. 0: never. |
| `card-width` | number | `240` | The least a card is wide, in pixels: so many go beside each other as there is room for. |
| `color` | color | `primary` | The color of what is chosen: a token's name, or any color. |

| Event | When |
| --- | --- |
| `@row-click` | A row was clicked: its place in `rows`, from 0. With `clickable`. |
| `@selection` | The user picked rows or let them go: how many, and whether they were picked. `selected` has it already. |
| `@request` | With `rows-number`: fetch these rows. The page, from 1, how many rows, 0 for all, the column they are sorted by, whether from the highest down, and the filter. Runs at the start, and whenever one of these is another. |

What is inside it is its content; it also has the slots `#top`, `#top-right`, `#header`, `#header-cell`, `#body`, `#body-cell`, `#expand`, `#item`, `#loading`.
