# Confirm

A dialog with a question and two buttons.

<div class="demo" data-demo="confirm-basic" data-title="Ask first" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/confirm-basic.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub ask: bool,
    #[ruvi(default = 3)]
    pub notes: u32,
}

impl Page {
    pub fn delete(&mut self) {
        self.notes = self.notes.saturating_sub(1);
    }
}
</rscript>

<template title="Ask first" height="320">
    <col class="p-6 gap-3">
        <btn label="Delete a note" color="negative" :disable="page.notes == 0" @click="page.ask = true" />
        <text class="text-sm text-muted">{{ page.notes }} notes</text>
        <confirm v-model="page.ask" title="Delete this note?" message="This can't be undone." ok="Delete" color="negative" @ok="page.delete" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Ask first" height="320">
    <col class="p-6 gap-3">
        <btn label="Delete a note" color="negative" :disable="page.notes == 0" @click="page.ask = true" />
        <text class="text-sm text-muted">{{ page.notes }} notes</text>
        <confirm v-model="page.ask" title="Delete this note?" message="This can't be undone." ok="Delete" color="negative" @ok="page.delete" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub ask: bool,
    #[ruvi(default = 3)]
    pub notes: u32,
}

impl Page {
    pub fn delete(&mut self) {
        self.notes = self.notes.saturating_sub(1);
    }
}
```

</div>

</div>

`@cancel` runs for the other button, a click outside and Esc. With `cancel=""` there is only one button, for a message.

<div class="demo" data-demo="confirm-text" data-title="Something to fill in" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/confirm-text.rui">
<div class="demo-stage" style="height:340px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub ask: bool,
    pub name: String,
}
</rscript>

<template title="Something to fill in" height="340">
    <col class="p-6 gap-3">
        <btn label="Delete the project" color="negative" @click="page.ask = true" />
        <confirm v-model="page.ask" title="Delete it?" message="Type its name, moon, to go on." icon="warning" ok="Delete" color="negative"
                 :ok-disable="page.name != 'moon'" width="340" @ok="page.name = ''" @cancel="page.name = ''">
            <input v-model="page.name" label="Name" autofocus />
        </confirm>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Something to fill in" height="340">
    <col class="p-6 gap-3">
        <btn label="Delete the project" color="negative" @click="page.ask = true" />
        <confirm v-model="page.ask" title="Delete it?" message="Type its name, moon, to go on." icon="warning" ok="Delete" color="negative"
                 :ok-disable="page.name != 'moon'" width="340" @ok="page.name = ''" @cancel="page.name = ''">
            <input v-model="page.name" label="Name" autofocus />
        </confirm>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub ask: bool,
    pub name: String,
}
```

</div>

</div>

`@open` and `@close` run when it came and when it went, whatever did that.

## API

### `<confirm>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `title` | text | **needed** | The question. |
| `message` | text | none | What happens if one agrees. |
| `icon` | text | none | An icon before the question, in the button's color. |
| `ok` | text | none | The text of the button that agrees; "OK" if not given. |
| `cancel` | text | none | The text of the button that doesn't; "Cancel" if not given. Empty: there is none, just a message. |
| `color` | color | `primary` | The color of the button that agrees. |
| `text-color` | color | `on-primary` | The color of the text on it. |
| `ok-disable` | yes or no | no | The button that agrees can't be pressed yet. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. |
| `width` | text | `420` | Its width, in pixels. |

| Event | When |
| --- | --- |
| `@ok` | The user agreed. |
| `@cancel` | The user didn't: the other button, a click outside or Esc. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
