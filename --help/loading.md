# Loading

Covers the whole window, for the few things that nobody can go on without. For a part of the page there is [inner loading](inner-loading.md), and for work that others can go on beside, the [loading bar](loading-bar.md).

Put one `<loading />` in the page, anywhere:

<div class="demo" data-demo="loading-basic" data-title="Over the whole window" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/loading-basic.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Work {
    pub saved: usize,
    pub saving: bool,
}

impl Work {
    pub fn store(&mut self) {
        self.saving = true;
        ruvi::loading::show("Saving your work");
    }

    pub fn done(&mut self) {
        self.saving = false;
        self.saved += 1;
        ruvi::loading::hide();
    }
}
</rscript>

<template title="Over the whole window" height="200">
    <col class="p-6 gap-3">
        <loading delay="0.2" />
        <btn label="Save" icon="save" @click="work.store" />
        <text class="text-sm text-muted">{{ 'Saved ' + work.saved + ' times' }}</text>
        <!-- Stands in for work that takes a while. -->
        <box v-if="work.saving" class="h-px" @timer="work.done" timer="2" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Over the whole window" height="200">
    <col class="p-6 gap-3">
        <loading delay="0.2" />
        <btn label="Save" icon="save" @click="work.store" />
        <text class="text-sm text-muted">{{ 'Saved ' + work.saved + ' times' }}</text>
        <!-- Stands in for work that takes a while. -->
        <box v-if="work.saving" class="h-px" @timer="work.done" timer="2" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Work {
    pub saved: usize,
    pub saving: bool,
}

impl Work {
    pub fn store(&mut self) {
        self.saving = true;
        ruvi::loading::show("Saving your work");
    }

    pub fn done(&mut self) {
        self.saving = false;
        self.saved += 1;
        ruvi::loading::hide();
    }
}
```

</div>

</div>

| In an action | |
| --- | --- |
| `ruvi::loading::show("Saving")` | Covers the window. Called again, it only changes the message. |
| `ruvi::loading::hide()` | Takes the cover away, however often `show` was called. |

Or without code: `<loading :showing="work.saving" message="Saving" />`.

Neither a click nor a key gets through it, and Esc doesn't close it, so be sure to `hide` it also when the work fails. With `delay="0.2"` it comes only if the work takes longer than that; until then the page can be used.

All windows of an app share `show` and `hide`: each that has a `<loading />` is covered. Use `:showing` for only one of them.

What is inside it takes the place of the spinner and the message.

## API

### `<loading>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `showing` | yes or no | no | Whether it is there, also without `ruvi::loading::show()`. |
| `message` | text | none | The text under the spinner. That of `ruvi::loading::show()` comes first. |
| `delay` | number | `0` | So many seconds pass before it comes: what is done by then doesn't flicker. |
| `size` | number | `56` | The width and height of the spinner, in pixels. |
| `color` | color | `primary` | The color of the spinner: a token's name, or any color. |
| `text-color` | color | `text` | The color of the text. |
| `background` | color | `bg/85` | What is over the page. |

What is inside it is its content.
