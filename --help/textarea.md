# Textarea

Several lines of text. Enter adds a line and Ctrl+Enter runs `@submit`.

<div class="demo" data-demo="textarea-basic" data-title="Several lines" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/textarea-basic.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Dear all,\nthis field grows with its text.")]
    pub body: String,
}
</rscript>

<template title="Several lines" height="210">
    <col class="p-6 gap-3">
        <textarea v-model="page.body" label="Message" placeholder="Write something" rows="4" />
        <text class="text-sm text-muted">{{ len(page.body) }} characters</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Several lines" height="210">
    <col class="p-6 gap-3">
        <textarea v-model="page.body" label="Message" placeholder="Write something" rows="4" />
        <text class="text-sm text-muted">{{ len(page.body) }} characters</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "Dear all,\nthis field grows with its text.")]
    pub body: String,
}
```

</div>

</div>

## A limit and a hint

It takes what an [input](input.md) does: the looks, `hint`, `error`, `counter`, `clearable` and the slots.

<div class="demo" data-demo="textarea-more" data-title="A limit and a hint" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/textarea-more.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub bio: String,
}
</rscript>

<template title="A limit and a hint" height="250">
    <col class="p-6">
        <textarea v-model="page.bio" label="About you" rows="3" counter maxlength="120" clearable hint="Shown on your page" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A limit and a hint" height="250">
    <col class="p-6">
        <textarea v-model="page.bio" label="About you" rows="3" counter maxlength="120" clearable hint="Shown on your page" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub bio: String,
}
```

</div>

</div>

## API

### `<textarea>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The text. |
| `label` | text | none | What it is for, inside the field. |
| `placeholder` | text | none | Shown while it is empty. |
| `rows` | number | `3` | The fewest lines it is tall. |
| `prefix` | text | none | Text in front of what is typed, like `$`. |
| `suffix` | text | none | Text after what is typed, like `kg`. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it has the keyboard. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `counter` | yes or no | no | Counts the characters, under the field. |
| `maxlength` | number | `0` | The most characters it takes; 0 for any number. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `clearable` | yes or no | no | Has a button that empties it, while there is something in it. |
| `loading` | yes or no | no | Shows a spinner. |
| `color` | color | none | The color of the label and the border while it has the keyboard; `$primary` if not given. |
| `label-color` | color | `muted` | The color of the label while it doesn't. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it has the keyboard. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `readonly` | yes or no | no | It can be read, selected and copied, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |

Slots: `#prepend`, `#append`.
