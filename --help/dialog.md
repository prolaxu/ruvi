# Dialog

Something to do before going on with the page. The focus stays in it, and a click outside or Esc closes it unless it is `persistent`.

<div class="demo" data-demo="dialog-basic" data-title="A dialog" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/dialog-basic.rui">
<div class="demo-stage" style="height:340px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    pub name: String,
}
</rscript>

<template title="A dialog" height="340">
    <col class="p-6 gap-3">
        <btn label="Rename" @click="page.open = true" />
        <text class="text-sm text-muted">{{ page.name == '' ? 'It has no name.' : 'It is called ' + page.name + '.' }}</text>
        <dialog v-model="page.open" width="340">
            <card>
                <card-section title="Rename the file">
                    <input v-model="page.name" label="Name" @submit="page.open = false" />
                </card-section>
                <card-actions><btn label="Done" flat @click="page.open = false" /></card-actions>
            </card>
        </dialog>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A dialog" height="340">
    <col class="p-6 gap-3">
        <btn label="Rename" @click="page.open = true" />
        <text class="text-sm text-muted">{{ page.name == '' ? 'It has no name.' : 'It is called ' + page.name + '.' }}</text>
        <dialog v-model="page.open" width="340">
            <card>
                <card-section title="Rename the file">
                    <input v-model="page.name" label="Name" @submit="page.open = false" />
                </card-section>
                <card-actions><btn label="Done" flat @click="page.open = false" /></card-actions>
            </card>
        </dialog>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    pub name: String,
}
```

</div>

</div>

A `maximized` one covers the window: give it a button that closes it. A `seamless` one leaves the page beside it usable. A text field with `autofocus` has the keyboard as soon as the dialog opens, and what had it before gets it back.

<div class="demo" data-demo="dialog-kinds" data-title="Sizes, and one that has to be answered" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/overlays/dialog-kinds.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub full: bool,
    pub stuck: bool,
    pub beside: bool,
}
</rscript>

<template title="Sizes, and one that has to be answered" height="400">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Maximized" @click="page.full = true" />
        <btn label="Persistent" outline @click="page.stuck = true" />
        <btn label="Seamless" outline @click="page.beside = true" />
        <dialog v-model="page.full" maximized>
            <row class="p-4 items-center">
                <text class="h2">All of the window</text>
                <space />
                <btn icon="close" round flat aria-label="Close" @click="page.full = false" />
            </row>
        </dialog>
        <dialog v-model="page.stuck" persistent width="300">
            <card>
                <card-section title="Do you agree?" />
                <card-actions><btn label="Yes" flat @click="page.stuck = false" /></card-actions>
            </card>
        </dialog>
        <dialog v-model="page.beside" seamless position="bottom" width="280">
            <card>
                <card-section title="The page still works" />
                <card-actions><btn label="Close" flat @click="page.beside = false" /></card-actions>
            </card>
        </dialog>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sizes, and one that has to be answered" height="400">
    <row class="p-6 gap-3 flex-wrap">
        <btn label="Maximized" @click="page.full = true" />
        <btn label="Persistent" outline @click="page.stuck = true" />
        <btn label="Seamless" outline @click="page.beside = true" />
        <dialog v-model="page.full" maximized>
            <row class="p-4 items-center">
                <text class="h2">All of the window</text>
                <space />
                <btn icon="close" round flat aria-label="Close" @click="page.full = false" />
            </row>
        </dialog>
        <dialog v-model="page.stuck" persistent width="300">
            <card>
                <card-section title="Do you agree?" />
                <card-actions><btn label="Yes" flat @click="page.stuck = false" /></card-actions>
            </card>
        </dialog>
        <dialog v-model="page.beside" seamless position="bottom" width="280">
            <card>
                <card-section title="The page still works" />
                <card-actions><btn label="Close" flat @click="page.beside = false" /></card-actions>
            </card>
        </dialog>
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub full: bool,
    pub stuck: bool,
    pub beside: bool,
}
```

</div>

</div>

`@open` and `@close` run when it came and when it went, whatever did that.

## API

### `<dialog>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is open. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. |
| `no-esc-dismiss` | yes or no | no | Esc doesn't close it. |
| `no-backdrop-dismiss` | yes or no | no | A click outside doesn't close it. |
| `auto-close` | yes or no | no | A click on anything in it closes it. |
| `seamless` | yes or no | no | The page beside it stays usable: no backdrop, and only you or Esc close it. |
| `position` | text | `center` | `center`, `top` or `bottom`; a `seamless` one also in a corner, like `bottom-right`. |
| `width` | text | `480` | Its width, in pixels. |
| `full-width` | yes or no | no | As wide as the window, but for a margin. |
| `maximized` | yes or no | no | Covers the window. Put a way to close it in it. |

| Event | When |
| --- | --- |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content.
