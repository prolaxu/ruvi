# Table

Rows and columns, written out or with a `v-for`. A [data table](data-table.md) sorts, filters and turns pages by itself.

## Basic

Columns share the width evenly. A `width` on a cell fixes it; give it to that cell in every row.

<div class="demo" data-demo="table-basic" data-title="A table" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-basic.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="A table" height="230">
    <col class="p-6">
        <markup-table>
            <tr header><td label="Name" header /><td label="Language" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="Rust" /><td label="120" align="right" /></tr>
            <tr><td label="quasar" /><td label="JavaScript" /><td label="26,000" align="right" /></tr>
            <tr><td label="wgpu" /><td label="Rust" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A table" height="230">
    <col class="p-6">
        <markup-table>
            <tr header><td label="Name" header /><td label="Language" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="Rust" /><td label="120" align="right" /></tr>
            <tr><td label="quasar" /><td label="JavaScript" /><td label="26,000" align="right" /></tr>
            <tr><td label="wgpu" /><td label="Rust" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
```

</div>

</div>

## Sort by a column

`<th>` shows by which column the list is sorted and sends clicks. The store does the sorting.

<div class="demo" data-demo="table-sort" data-title="Sort by a column" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-sort.rui">
<div class="demo-stage" style="height:270px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 8)]
    pub files: Vec<File>,
    pub by_size: bool,
    pub down: bool,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub size: u32,
}

impl Page {
    pub fn init(&mut self) {
        let all = [("notes.db", 81_920), ("app.rui", 4_310), ("icon.png", 18_204), ("main.rs", 212)];
        self.files = all.map(|(n, size)| File { name: n.into(), size }).into();
        self.sort();
    }

    pub fn sort_by(&mut self, size: bool) {
        self.down = self.by_size == size && !self.down;
        self.by_size = size;
        self.sort();
    }

    fn sort(&mut self) {
        match self.by_size {
            true => self.files.sort_by_key(|f| f.size),
            false => self.files.sort_by(|a, b| a.name.cmp(&b.name)),
        }
        if self.down {
            self.files.reverse();
        }
    }
}
</rscript>

<template title="Sort by a column" height="270">
    <col class="p-6">
        <markup-table>
            <tr header>
                <th label="Name" :sorted="!page.by_size" :descending="page.down" @click="page.sort_by(false)" />
                <th label="Size" align="right" :sorted="page.by_size" :descending="page.down" @click="page.sort_by(true)" />
            </tr>
            <tr v-for="f in page.files"><td :label="f.name" /><td :label="bytes(f.size)" align="right" /></tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sort by a column" height="270">
    <col class="p-6">
        <markup-table>
            <tr header>
                <th label="Name" :sorted="!page.by_size" :descending="page.down" @click="page.sort_by(false)" />
                <th label="Size" align="right" :sorted="page.by_size" :descending="page.down" @click="page.sort_by(true)" />
            </tr>
            <tr v-for="f in page.files"><td :label="f.name" /><td :label="bytes(f.size)" align="right" /></tr>
        </markup-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 8)]
    pub files: Vec<File>,
    pub by_size: bool,
    pub down: bool,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub size: u32,
}

impl Page {
    pub fn init(&mut self) {
        let all = [("notes.db", 81_920), ("app.rui", 4_310), ("icon.png", 18_204), ("main.rs", 212)];
        self.files = all.map(|(n, size)| File { name: n.into(), size }).into();
        self.sort();
    }

    pub fn sort_by(&mut self, size: bool) {
        self.down = self.by_size == size && !self.down;
        self.by_size = size;
        self.sort();
    }

    fn sort(&mut self) {
        match self.by_size {
            true => self.files.sort_by_key(|f| f.size),
            false => self.files.sort_by(|a, b| a.name.cmp(&b.name)),
        }
        if self.down {
            self.files.reverse();
        }
    }
}
```

</div>

</div>

## Lines, and less space

`separator` is `horizontal`, `vertical`, `cell` or `none`. `dense` makes the rows less high, `flat` leaves out the background, and `square` the round corners. Say it once, on the table.

<div class="demo" data-demo="table-separators" data-title="Lines, and less space" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-separators.rui">
<div class="demo-stage" style="height:370px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Lines, and less space" height="370">
    <col class="p-6 gap-4">
        <markup-table separator="horizontal" dense>
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
        <markup-table separator="cell" dense flat square>
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Lines, and less space" height="370">
    <col class="p-6 gap-4">
        <markup-table separator="horizontal" dense>
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
        <markup-table separator="cell" dense flat square>
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
```

</div>

</div>

## On a phone

With `min-width`, a table scrolls sideways where the window is narrower, instead of squeezing its columns. Without it, long texts go on in a second line, or end in `…` with `:wrap-cells="false"`.

<div class="demo" data-demo="table-narrow" data-title="Wider than the window" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-narrow.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Wider than the window" height="220">
    <col class="p-6">
        <markup-table min-width="560" separator="horizontal">
            <tr header><td label="Order" header width="70" /><td label="Customer" header /><td label="City" header /><td label="Total" header align="right" /></tr>
            <tr><td label="1041" width="70" /><td label="Ada Lovelace" /><td label="London" /><td label="240.00" align="right" /></tr>
            <tr><td label="1042" width="70" /><td label="Grace Hopper" /><td label="New York" /><td label="99.50" align="right" /></tr>
            <tr><td label="1043" width="70" /><td label="Alan Turing" /><td label="Manchester" /><td label="12.00" align="right" /></tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Wider than the window" height="220">
    <col class="p-6">
        <markup-table min-width="560" separator="horizontal">
            <tr header><td label="Order" header width="70" /><td label="Customer" header /><td label="City" header /><td label="Total" header align="right" /></tr>
            <tr><td label="1041" width="70" /><td label="Ada Lovelace" /><td label="London" /><td label="240.00" align="right" /></tr>
            <tr><td label="1042" width="70" /><td label="Grace Hopper" /><td label="New York" /><td label="99.50" align="right" /></tr>
            <tr><td label="1043" width="70" /><td label="Alan Turing" /><td label="Manchester" /><td label="12.00" align="right" /></tr>
        </markup-table>
    </col>
</template>
```

</div>

</div>

## Pick rows

`active` highlights a row, and tells screen readers that it is selected.

<div class="demo" data-demo="table-select" data-title="Pick rows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-select.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 8)]
    pub files: Vec<File>,
    pub all: bool,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub size: u32,
    pub on: bool,
}

impl Page {
    pub fn init(&mut self) {
        let all = [("app.rui", 4_310), ("icon.png", 18_204), ("main.rs", 212)];
        self.files = all.map(|(n, size)| File { name: n.into(), size, on: size == 212 }).into();
    }

    pub fn pick_all(&mut self, on: bool) {
        self.all = on;
        for f in &mut self.files {
            f.on = on;
        }
    }
}
</rscript>

<template title="Pick rows" height="260">
    <col class="p-6">
        <markup-table>
            <tr header><td width="24"><checkbox :model="page.all" aria-label="All" @update:model="page.pick_all($event)" /></td><td label="Name" header /><td label="Size" header align="right" /></tr>
            <tr v-for="f in page.files" :active="f.on">
                <td width="24"><checkbox v-model="f.on" :aria-label="f.name" /></td>
                <td :label="f.name" /><td :label="bytes(f.size)" align="right" />
            </tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pick rows" height="260">
    <col class="p-6">
        <markup-table>
            <tr header><td width="24"><checkbox :model="page.all" aria-label="All" @update:model="page.pick_all($event)" /></td><td label="Name" header /><td label="Size" header align="right" /></tr>
            <tr v-for="f in page.files" :active="f.on">
                <td width="24"><checkbox v-model="f.on" :aria-label="f.name" /></td>
                <td :label="f.name" /><td :label="bytes(f.size)" align="right" />
            </tr>
        </markup-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 8)]
    pub files: Vec<File>,
    pub all: bool,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub size: u32,
    pub on: bool,
}

impl Page {
    pub fn init(&mut self) {
        let all = [("app.rui", 4_310), ("icon.png", 18_204), ("main.rs", 212)];
        self.files = all.map(|(n, size)| File { name: n.into(), size, on: size == 212 }).into();
    }

    pub fn pick_all(&mut self, on: bool) {
        self.all = on;
        for f in &mut self.files {
            f.on = on;
        }
    }
}
```

</div>

</div>

## Loading

`loading` grays the rows out and takes no clicks until they are there.

<div class="demo" data-demo="table-loading" data-title="On its way" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-loading.rui">
<div class="demo-stage" style="height:270px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub loading: bool,
}
</rscript>

<template title="On its way" height="270">
    <col class="p-6 gap-4">
        <toggle v-model="page.loading" label="Loading" />
        <markup-table :loading="page.loading">
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="On its way" height="270">
    <col class="p-6 gap-4">
        <toggle v-model="page.loading" label="Loading" />
        <markup-table :loading="page.loading">
            <tr header><td label="Name" header /><td label="Stars" header align="right" /></tr>
            <tr><td label="ruvi" /><td label="120" align="right" /></tr>
            <tr><td label="wgpu" /><td label="13,000" align="right" /></tr>
        </markup-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub loading: bool,
}
```

</div>

</div>

## Thousands of rows

Put the rows in a `<scroll>` with a height, and `virtual` on their `v-for`. The header stays above them. This can't be combined with `min-width`.

<div class="demo" data-demo="table-virtual" data-title="Ten thousand rows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/table-virtual.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10000)]
    pub lines: Vec<Line>,
    pub at: usize,
}

#[derive(ruvi::Item)]
pub struct Line {
    pub n: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.lines = (1..=10_000).map(|n| Line { n }).collect();
    }
}
</rscript>

<template title="Ten thousand rows" height="320">
    <col class="p-6">
        <markup-table>
            <tr header><td label="Number" header /><td label="Squared" header align="right" /></tr>
            <scroll class="h-52">
                <tr v-for="(l, i) in page.lines" virtual clickable class="h-9" :active="page.at == i" @click="page.at = i">
                    <td :label="thousands(l.n)" /><td :label="thousands(l.n * l.n)" align="right" />
                </tr>
            </scroll>
        </markup-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Ten thousand rows" height="320">
    <col class="p-6">
        <markup-table>
            <tr header><td label="Number" header /><td label="Squared" header align="right" /></tr>
            <scroll class="h-52">
                <tr v-for="(l, i) in page.lines" virtual clickable class="h-9" :active="page.at == i" @click="page.at = i">
                    <td :label="thousands(l.n)" /><td :label="thousands(l.n * l.n)" align="right" />
                </tr>
            </scroll>
        </markup-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10000)]
    pub lines: Vec<Line>,
    pub at: usize,
}

#[derive(ruvi::Item)]
pub struct Line {
    pub n: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.lines = (1..=10_000).map(|n| Line { n }).collect();
    }
}
```

</div>

</div>

## API

### `<markup-table>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `bordered` | yes or no | yes | A line around it. |
| `flat` | yes or no | no | Not filled: what it is in shows through. |
| `square` | yes or no | no | Without round corners. |
| `dense` | yes or no | no | Less space in its rows. |
| `separator` | text | `none` | Lines between the rows (`horizontal`), the columns (`vertical`), both (`cell`), or `none`. |
| `wrap-cells` | yes or no | yes | Long text goes on in a second line; if not, it ends in `…`. |
| `min-width` | number | `0` | Where there is less room than this, in pixels, it scrolls sideways instead of squeezing its columns. |
| `loading` | yes or no | no | Its rows are on their way: grayed out, without clicks. |

What is inside it is its content.

### `<tr>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `header` | yes or no | no | The first row, with the names. |
| `clickable` | yes or no | no | Answers to the pointer: hover and press. |
| `active` | yes or no | no | Highlighted, like a row that is open or selected. |
| `disable` | yes or no | no | Takes no clicks, keys or focus. |
| `dense` | yes or no | no | Less space around it. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |
| `separator` | text | `none` | The lines around it: `horizontal`, `vertical`, `cell` or `none`. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |

What is inside it is its content.

### `<td>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | Its text; or put elements inside. |
| `header` | yes or no | no | Looks like a heading. |
| `align` | text | `left` | `left`, `center` or `right`. |
| `dense` | yes or no | no | Less space around it. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |
| `separator` | text | `none` | The lines around it: `horizontal`, `vertical`, `cell` or `none`. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |
| `wrap-cells` | yes or no | yes | Long text goes on in a second line; if not, it ends in `…`. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |

What is inside it is its content.

### `<th>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The name of the column. |
| `sortable` | yes or no | no | A click on it sorts: shows a faint arrow while it isn't `sorted`. |
| `sorted` | yes or no | no | The list is sorted by it: shows an arrow. |
| `descending` | yes or no | no | The arrow points down. |
| `align` | text | `left` | `left`, `center` or `right`. |
| `disable` | yes or no | no | Takes no clicks, keys or focus. |
| `dense` | yes or no | no | Less space around it. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |
| `separator` | text | `none` | The lines around it: `horizontal`, `vertical`, `cell` or `none`. The table's, if it isn't given. If not given, that of the `<data-table>` or `<markup-table>` around it. |
