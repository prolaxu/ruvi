# Bottom sheet

What can be done with something, at the bottom of the window where a thumb reaches it. A click on an action runs its `@click` and closes the sheet.

<div class="demo" data-demo="bottom-sheet-basic" data-title="Actions at the bottom" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/bottom-sheet-basic.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub note: bool,
    pub share: bool,
    pub did: String,
    pub ways: Vec<Way>,
}

#[derive(ruvi::Item)]
pub struct Way {
    pub label: String,
    pub caption: String,
}

impl Page {
    pub fn init(&mut self) {
        let way = |label: &str, caption: &str| Way { label: label.into(), caption: caption.into() };
        self.ways = vec![way("Ann", "ann@example.org"), way("Bob", "Seen 2 hours ago"), way("The whole team", "12 people")];
    }
}
</rscript>

<template title="Actions at the bottom" height="420">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Note" icon="more" @click="page.note = true" />
            <btn label="Send to" outline @click="page.share = true" />
        </row>
        <text class="text-sm text-muted">{{ page.did == '' ? 'Nothing done yet' : page.did }}</text>
        <bottom-sheet v-model="page.note" title="Shopping list">
            <bottom-sheet-item label="Rename" icon="edit" @click="page.did = 'Renamed'" />
            <bottom-sheet-item label="Copy" icon="copy" @click="page.did = 'Copied'" />
            <separator />
            <bottom-sheet-item label="Delete" icon="delete" color="negative" @click="page.did = 'Deleted'" />
        </bottom-sheet>
        <bottom-sheet v-model="page.share" title="Send to" message="They get a link to this note." :actions="page.ways" @pick="page.did = 'Sent to ' + $event" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Actions at the bottom" height="420">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Note" icon="more" @click="page.note = true" />
            <btn label="Send to" outline @click="page.share = true" />
        </row>
        <text class="text-sm text-muted">{{ page.did == '' ? 'Nothing done yet' : page.did }}</text>
        <bottom-sheet v-model="page.note" title="Shopping list">
            <bottom-sheet-item label="Rename" icon="edit" @click="page.did = 'Renamed'" />
            <bottom-sheet-item label="Copy" icon="copy" @click="page.did = 'Copied'" />
            <separator />
            <bottom-sheet-item label="Delete" icon="delete" color="negative" @click="page.did = 'Deleted'" />
        </bottom-sheet>
        <bottom-sheet v-model="page.share" title="Send to" message="They get a link to this note." :actions="page.ways" @pick="page.did = 'Sent to ' + $event" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub note: bool,
    pub share: bool,
    pub did: String,
    pub ways: Vec<Way>,
}

#[derive(ruvi::Item)]
pub struct Way {
    pub label: String,
    pub caption: String,
}

impl Page {
    pub fn init(&mut self) {
        let way = |label: &str, caption: &str| Way { label: label.into(), caption: caption.into() };
        self.ways = vec![way("Ann", "ann@example.org"), way("Bob", "Seen 2 hours ago"), way("The whole team", "12 people")];
    }
}
```

</div>

</div>

If the choices are in the store, give them as `:actions`. `@pick` then says which one it was: its `value`, or its `label` if the items have none. An icon has to be written in the page, so for actions with icons put a `<bottom-sheet-item>` for each in it.

With `grid` they are beside each other, three in a row on a phone and four in a wider window. A sheet that has fields or switches in it takes `:auto-close="false"`; then it stays until you close it.

<div class="demo" data-demo="bottom-sheet-grid" data-title="A grid, and content of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/bottom-sheet-grid.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    pub filter: bool,
    pub did: String,
    pub mine: bool,
    pub done: bool,
}
</rscript>

<template title="A grid, and content of your own" height="420">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Add" icon="add" @click="page.open = true" />
            <btn label="Filter" outline @click="page.filter = true" />
        </row>
        <text class="text-sm text-muted">{{ page.did == '' ? 'Nothing added yet' : page.did + ' added' }}</text>
        <bottom-sheet v-model="page.open" grid>
            <bottom-sheet-item label="Picture" icon="image" @click="page.did = 'Picture'" />
            <bottom-sheet-item label="File" icon="file" @click="page.did = 'File'" />
            <bottom-sheet-item label="Place" icon="map" @click="page.did = 'Place'" />
            <bottom-sheet-item label="Date" icon="calendar" @click="page.did = 'Date'" />
            <bottom-sheet-item label="Person" icon="person" @click="page.did = 'Person'" />
        </bottom-sheet>
        <bottom-sheet v-model="page.filter" title="Filter" :auto-close="false" width="360">
            <col class="px-3 pb-2 gap-2">
                <checkbox v-model="page.mine" label="Only mine" />
                <checkbox v-model="page.done" label="Also what is done" />
                <btn label="Show" @click="page.filter = false" />
            </col>
        </bottom-sheet>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A grid, and content of your own" height="420">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Add" icon="add" @click="page.open = true" />
            <btn label="Filter" outline @click="page.filter = true" />
        </row>
        <text class="text-sm text-muted">{{ page.did == '' ? 'Nothing added yet' : page.did + ' added' }}</text>
        <bottom-sheet v-model="page.open" grid>
            <bottom-sheet-item label="Picture" icon="image" @click="page.did = 'Picture'" />
            <bottom-sheet-item label="File" icon="file" @click="page.did = 'File'" />
            <bottom-sheet-item label="Place" icon="map" @click="page.did = 'Place'" />
            <bottom-sheet-item label="Date" icon="calendar" @click="page.did = 'Date'" />
            <bottom-sheet-item label="Person" icon="person" @click="page.did = 'Person'" />
        </bottom-sheet>
        <bottom-sheet v-model="page.filter" title="Filter" :auto-close="false" width="360">
            <col class="px-3 pb-2 gap-2">
                <checkbox v-model="page.mine" label="Only mine" />
                <checkbox v-model="page.done" label="Also what is done" />
                <btn label="Show" @click="page.filter = false" />
            </col>
        </bottom-sheet>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    pub filter: bool,
    pub did: String,
    pub mine: bool,
    pub done: bool,
}
```

</div>

</div>

## Closing it

A finger or the mouse drags it down. If there is more in it than fits, it scrolls first, and goes down from its top. The handle at the top is a button too, for a click, the keyboard and screen readers; Esc and a click outside also close it. `no-swipe-close` leaves out the dragging, and `persistent` all of these.

## Keys

| Key | |
|---|---|
| Up, Down | The one before or after. In a grid, that above or below, and Left and Right too |
| Home, End | The first, and the handle |
| A letter | The next one that begins with it |
| Enter, Space | Does it |
| Esc | Closes it |

## API

### `<bottom-sheet>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `title` | text | none | A line at its top. |
| `message` | text | none | A smaller text under that. |
| `actions` | `Option<Vec<_>>` | none | What there is to choose from: a list of the store, whose items have a `label`. They can have a `caption`, an `img` (the path of a picture), a `value` for `@pick`, and `disable`. For ones with icons, put `<bottom-sheet-item>`s in it. |
| `grid` | yes or no | no | The actions beside each other, each under its icon. |
| `auto-close` | yes or no | yes | A click on anything in it closes it. Turn it off for a sheet with fields in it. |
| `persistent` | yes or no | no | Only you close it: no handle, and a click outside and Esc do nothing. |
| `no-swipe-close` | yes or no | no | It can't be dragged down. |
| `width` | text | `480` | Its width, in pixels. In a narrow window it is as wide as there is room. |

| Event | When |
| --- | --- |
| `@pick` | One of `actions` was chosen: its `value`, or its `label` if it has none. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.

### `<bottom-sheet-item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The text on it. |
| `caption` | text | none | A smaller second line. |
| `icon` | text | none | Its icon. |
| `img` | text | none | The path of a picture instead of an icon. |
| `color` | color | `text` | The color of its text and icon. |
| `grid` | yes or no | no | Its text goes under its icon; as the sheet it is in, if it doesn't say. If not given, that of the `<bottom-sheet>` around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

What is inside it is its content.
