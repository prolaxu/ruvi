# Lists, scrolling and pictures

Show a `Vec` as rows, keep a long one fast, let a part of the page scroll, and show pictures.

## Lists

`v-for` repeats an element for each item of a `Vec` in a store:

[Example: A list with checkboxes](../site/live/demos/inputs/checkbox-list.rui)

```html
<col class="gap-2">
    <row v-for="(p, i) in table.procs" class="gap-3 hover:bg-wash/8">
        <text>{{ i + 1 }}. {{ p.name }}</text>
        <btn flat dense label="End" @click="table.end(i)" />
    </row>
</col>
```

- The element is laid out like its siblings: put it in a `<row>` to have the items side by side.
- `v-model="t.done"` on something in a row changes that item's field.
- **A list shows its first 100 items.** `#[ruvi(max = 500)]` on the field sets another number. If it can grow without a limit, make it [`virtual`](#long-lists).
- `v-by` shows the rows [in another order](reference.md#rows-in-another-order), sorted or filtered, without copying them.
- The kit has [lists](components/list.md), [tables](components/table.md), a [data table](components/data-table.md) with sorting and pages, [trees](components/tree.md) and [endless lists](components/infinite-scroll.md).

### Change a list

In Rust it is a plain `Vec`: push, remove and sort as you like. After an event only the rows that differ from what is shown are written again.

[`ruvi::Items`](state.md#helpers-for-stores) has methods that take an index and can't panic. `ruvi::assign` refills a list in place, keeping its allocation, for one that is read anew every second:

```rust
ruvi::assign(&mut self.procs, rows.iter().take(Self::PROCS_MAX), |p| ProcRow { name: p.name.clone(), cpu: p.cpu });
```

### Long lists

Add `virtual`, and put the list in a `<scroll>`. Only the rows on screen are laid out and drawn, however long the `Vec` is, and `max` doesn't apply:

```html
<scroll class="h-80">
    <row v-for="r in files.rows" virtual class="h-10 px-4 items-center">
        <text>{{ r.name }}</text>
    </row>
</scroll>
```

[Example: Ten thousand rows](../site/live/demos/lists/list-virtual.rui)

- Rows with a fixed height, as here, cost the least.
- Without one, each is as tall as what is in it, like the messages of a chat. ruvi learns a row's height when it first comes into view, and takes the others to be like those it knows. So the scrollbar can move a little as you go; the rows on screen stay where they are.
- There is room for 64 rows on screen.
- The rows can't have a `v-if`, and no `<scroll>` or `<form>` in them. Leave items out in the store, or with [`v-by`](reference.md#rows-in-another-order).

### A list that is cut off

A list longer than its `max` shows only the first `max` items. `ruvi dev` and `Screen::check` call that an error, and every build, a release too, prints it once:

```text
ruvi: board.cards has 120 items but shows only the first 100
```

If you cut it on purpose, say so on the page:

```html
<text v-if="board.cards.len > 100">{{ board.cards.len - 100 }} more</text>
```

### Lists in lists

Repeat a `Vec` field of the outer item, or any store's list. Inside, all items and indexes around can be read, and an action can take the indexes:

```html
<col v-for="(g, gi) in board.groups">
    <text>{{ g.name }} ({{ g.tasks.len }})</text>
    <row v-for="(t, ti) in g.tasks" v-if="g.open" @click="board.toggle(gi, ti)">
        <text>{{ t.title }}</text>
    </row>
</col>
```

```rust
#[derive(ruvi::Item)]
pub struct Group {
    pub name: String,
    pub open: bool,
    #[ruvi(max = 12)]
    pub tasks: Vec<Task>,
}

impl Board {
    pub fn toggle(&mut self, group: usize, task: usize) { /* ... */ }
}
```

- Every outer row has room for the inner list's `max` items, so keep both small: their product is at most 4,000.
- Lists can be 8 deep.
- A nested list can't be `virtual` itself. It can be in the rows of a `virtual` one, as the cells of a table: up to 125 in each row.

### Components in rows

A component with [state of its own](own-components.md#state-of-its-own) can be repeated too. This opens one row at a time:

```html
<expansion-item v-for="g in shop.groups" :key="g.id" :label="g.name">
    <text>{{ g.about }}</text>
</expansion-item>
```

- With a `:key`, the state goes with the item when rows are moved, added or removed. The key is a member of the item that no other item has.
- Without one it stays with the place, not the item, as in Vue.
- It can't be in a `virtual` list, whose rows show other items as you scroll. Keep the state in the item there.
- From Rust the store is a `Vec`, one for each place: `ui.expansion_item_1[2].open`.

### Menus and popups in rows

A row can have an `<overlay>` with a `v-if` on the item, like `v-if="t.menu"`, or a component with one, such as `<menu>`, `<select>`, `<tooltip>` or `<date>`. One is open at a time: the first row whose `v-if` holds.

### How it works

- The template is compiled once. When the app starts, `max` copies of the row's boxes are made, 64 for a `virtual` list. Those beyond the current items are hidden.
- An app with [its own event code](app-events.md) hears of a click on an element with an `id` in a row: it gets that `id`, and the row's index as `item`. For a row of an inner list, `item` is `outer * max + inner`.

## Placing things freely

`left` and `top` take an element out of the flow and put it where you say. `<line>` joins two points. With what `@drag` tells, that is enough for a chart, a board or a node editor:

```html
<box class="h-80 overflow-hidden">
    <line v-for="w in graph.wires" :x1="w.x1" :y1="w.y1" :x2="w.x2" :y2="w.y2" stroke="2 $line" curve />
    <box v-for="(n, i) in graph.nodes" class="w-40 p-3 rounded-xl bg-surface" :left="n.x" :top="n.y"
         @drag="graph.slide(i, $event.dx, $event.dy)">
        <text>{{ n.name }}</text>
    </box>
</box>
```

- What comes later covers what comes before it, labels too.
- Places in percent follow the size of the parent, so a chart drawn with them stretches with the window: `:x1="p.x + '%'"`.
- `examples/mission-control` has a chart, a board and a node editor.

## Scroll areas

A page that is taller than the window scrolls by itself. For a part of it, use `<scroll>`: a column whose content scrolls inside it, with its own scrollbar.

| | |
| --- | --- |
| `<scroll class="h-80">` | It needs a height: `h-80`, `h-[320]` or `h-full`. |
| `<scroll class="max-h-80">` | As tall as its content, up to that. `max-h-screen` too. |
| `<scroll sideways>` | Left and right, with a touchpad or the wheel and Shift. Without a height it is as tall as its content. |

- The wheel scrolls the area under the pointer until its end, then the one around it, then the page.
- In a `v-for`, each row's `<scroll>` scrolls on its own, like the columns of a board.

| To | Write |
| --- | --- |
| Know how far it is | `@scroll="page.y = $event.y"` |
| Go to a place from Rust | `ruvi::scroll_to("log", f32::MAX)`: the end of `<scroll id="log">` |
| Know when something comes into view | `@visible` on it |
| Keep a title at the top | `class="sticky top-0"` |

[Example: Titles that stay](../site/live/demos/grid/style-sticky.rui)

More about these: [scrolling and sizes](layout-grid.md#knowing-about-scrolling-and-sizes).

**A table wider than its place**: put its header, and a `<scroll height="fill">` with the rows, in one `<scroll sideways>`. The header then moves sideways with the rows, and stays when they go up and down. `examples/db-client` has one.

## Pictures

```html
<img src="assets/logo.png" class="w-12 h-12 rounded-full" alt="Our logo" />
<img :src="page.photo" class="w-80 h-60" fit="contain" alt="The photo you picked" />
```

| | |
| --- | --- |
| `src="assets/logo.png"` | Is in the binary. |
| `:src="page.photo"` | A file whose path is in a `String` of a store. It is loaded on another thread once it is on screen; until then its place is empty. It needs a width and a height, like `w-80 h-60`. |
| `fit="cover"` | Fills the box and crops. This is the default. |
| `fit="contain"` | Shows the whole picture. |

PNG, JPEG and WebP work, and of a GIF the first frame.

### Load one ahead of time

A picture that isn't on screen yet, in a dialog or on another page, is only read when it is shown, so it can come in a moment late.

- `<img preload ...>` reads it in the background from the start, even inside a `v-if` that is false.
- `ruvi::preload(path)` does so for pictures that only your code knows:

```rust
pub fn show(&mut self, i: usize) {
    self.current = self.photos[i].path.clone();
    // The next one appears without a wait.
    if let Some(next) = self.photos.get(i + 1) {
        ruvi::preload(&next.path);
    }
}
```

What is on screen is read first. Pictures from files are kept on the GPU up to 128 MB together. Above that, nothing more is preloaded, and those not shown for the longest go.

### Video

There is none: no player, and no way to show frames that your code makes in memory. A picture is a file, and is kept by its path, so writing a new frame to the same file doesn't show it.

A short animation of a few pictures works: give each a file of its own, `ruvi::preload` them, and change the path with [`@timer`](reference.md#where-things-are). For anything longer, open the file in the user's own player.
