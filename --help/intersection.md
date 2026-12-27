# Intersection

Keeps its content out of the page until it comes into view, and takes it out again when it leaves. On a page with much on it, only what can be seen costs anything.

<div class="demo" data-demo="intersection-basic" data-title="Rising into view" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/intersection-basic.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 12)]
    pub parts: Vec<Part>,
    pub end: bool,
}

impl Page {
    pub fn init(&mut self) {
        self.parts = (1..=12).map(|n| Part { name: format!("Part {n}") }).collect();
    }
}
</rscript>

<template title="Rising into view" height="330">
    <col class="p-6 gap-2">
        <scroll class="h-60 rounded-xl border border-line">
            <col class="p-3 gap-3">
                <intersection v-for="p in page.parts" once transition="rise" :height="64">
                    <card class="w-full h-16 px-4 justify-center"><text>{{ p.name }}</text></card>
                </intersection>
                <intersection keep @visibility="page.end = $event"><text class="text-sm text-muted">The end</text></intersection>
            </col>
        </scroll>
        <text class="text-sm text-muted">{{ page.end ? 'You have seen it all' : 'Scroll down' }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rising into view" height="330">
    <col class="p-6 gap-2">
        <scroll class="h-60 rounded-xl border border-line">
            <col class="p-3 gap-3">
                <intersection v-for="p in page.parts" once transition="rise" :height="64">
                    <card class="w-full h-16 px-4 justify-center"><text>{{ p.name }}</text></card>
                </intersection>
                <intersection keep @visibility="page.end = $event"><text class="text-sm text-muted">The end</text></intersection>
            </col>
        </scroll>
        <text class="text-sm text-muted">{{ page.end ? 'You have seen it all' : 'Scroll down' }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 12)]
    pub parts: Vec<Part>,
    pub end: bool,
}

impl Page {
    pub fn init(&mut self) {
        self.parts = (1..=12).map(|n| Part { name: format!("Part {n}") }).collect();
    }
}
```

</div>

</div>

Until the content was there once, nobody knows how high it is: say it with `:height`, or the page jumps. With `once` it stays after it came, and `:margin="200"` brings it 200 pixels early. `transition` lets it `fade` in, or `rise`.

`@visibility` runs when it comes into view (`$event` is true) and when it leaves. With `keep` the content is always there, and that is all it does; on any box, `@visible` is the same.

For the long list of a store, `<item v-for="p in page.people" virtual>` in a [scroll](../layout-grid.md) needs less of all.

## API

### `<intersection>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `height` | number | `100` | How high it is before its content was there, in pixels. After that it stays as high as that was. |
| `margin` | number | `0` | Its content comes so many pixels before it can be seen. |
| `once` | yes or no | no | Once its content is there, it stays. |
| `keep` | yes or no | no | Its content is always there. |
| `transition` | text | `none` | How its content comes: `none`, `fade`, or `rise`, which also moves up a little. |

| Event | When |
| --- | --- |
| `@visibility` | It came into view (`$event` is true), or left it. |

What is inside it is its content.
