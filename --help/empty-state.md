# Empty state

What a list shows while there is nothing in it: an icon, a title, a note, and inside it what to do about it.

<div class="demo" data-demo="empty-state-basic" data-title="An empty list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/empty-state-basic.rui">
<div class="demo-stage" style="height:244px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub notes: u32,
}
</rscript>

<template title="An empty list" height="244">
    <col class="p-6 gap-4">
        <empty-state v-if="page.notes == 0" icon="inbox" title="No notes yet" note="Write the first one">
            <btn label="Write one" class="mt-3" @click="page.notes += 1" />
        </empty-state>
        <row v-else class="gap-3 items-center">
            <text class="body">{{ page.notes }} notes</text>
            <btn label="Delete all" flat @click="page.notes = 0" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="An empty list" height="244">
    <col class="p-6 gap-4">
        <empty-state v-if="page.notes == 0" icon="inbox" title="No notes yet" note="Write the first one">
            <btn label="Write one" class="mt-3" @click="page.notes += 1" />
        </empty-state>
        <row v-else class="gap-3 items-center">
            <text class="body">{{ page.notes }} notes</text>
            <btn label="Delete all" flat @click="page.notes = 0" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub notes: u32,
}
```

</div>

</div>

## API

### `<empty-state>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | **needed** | What is missing. |
| `note` | text | none | What to do about it. |
| `icon` | text | none | An icon over the title. |

What is inside it is its content.
