# Checkbox

Turns something on or off, usually before a form is sent. For a setting that works at once, use a [toggle](toggle.md).

## Basic

<div class="demo" data-demo="checkbox-basic" data-title="Checkboxes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/checkbox-basic.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mail: bool,
    pub news: bool,
    pub off: bool,
}
</rscript>

<template title="Checkboxes" height="190">
    <col class="p-6 gap-2">
        <checkbox v-model="page.mail" label="Mail me when it is done" />
        <checkbox v-model="page.news" label="Send me news" color="positive" />
        <checkbox v-model="page.off" label="Not available" disable />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Checkboxes" height="190">
    <col class="p-6 gap-2">
        <checkbox v-model="page.mail" label="Mail me when it is done" />
        <checkbox v-model="page.news" label="Send me news" color="positive" />
        <checkbox v-model="page.off" label="Not available" disable />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mail: bool,
    pub news: bool,
    pub off: bool,
}
```

</div>

</div>

## In a list

`v-model` works on a field of the item of a `v-for`.

<div class="demo" data-demo="checkbox-list" data-title="In a list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/checkbox-list.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 5)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
    pub done: bool,
}

impl Page {
    pub fn init(&mut self) {
        let all = ["Write the template", "Add a store", "Ship it"];
        self.todos = all.map(|t| Todo { title: t.into(), done: false }).into();
        self.todos[0].done = true;
    }

    pub fn left(&self) -> usize {
        self.todos.iter().filter(|t| !t.done).count()
    }
}
</rscript>

<template title="In a list" height="210">
    <col class="p-6 gap-2">
        <checkbox v-for="t in page.todos" v-model="t.done" :label="t.title" />
        <text class="text-sm text-muted">{{ page.left }} left</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In a list" height="210">
    <col class="p-6 gap-2">
        <checkbox v-for="t in page.todos" v-model="t.done" :label="t.title" />
        <text class="text-sm text-muted">{{ page.left }} left</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 5)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
    pub done: bool,
}

impl Page {
    pub fn init(&mut self) {
        let all = ["Write the template", "Add a store", "Ship it"];
        self.todos = all.map(|t| Todo { title: t.into(), done: false }).into();
        self.todos[0].done = true;
    }

    pub fn left(&self) -> usize {
        self.todos.iter().filter(|t| !t.done).count()
    }
}
```

</div>

</div>

## Some of them, icons and sizes

`indeterminate` shows a dash, for a checkbox that stands for a list where only some are checked. A click then checks it.

<div class="demo" data-demo="checkbox-more" data-title="Some of them, icons and sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/checkbox-more.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub tea: bool,
    pub milk: bool,
    pub like: bool,
    pub small: bool,
    #[ruvi(default = true)]
    pub large: bool,
}

impl Page {
    pub fn all(&self) -> bool {
        self.tea && self.milk
    }

    pub fn set(&mut self, on: bool) {
        (self.tea, self.milk) = (on, on);
    }
}
</rscript>

<template title="Some of them, icons and sizes" height="300">
    <col class="p-6 gap-2">
        <checkbox v-model="page.tea" label="Tea" />
        <checkbox v-model="page.milk" label="Milk" />
        <checkbox :model="page.all" @update:model="page.set($event)" :indeterminate="page.tea != page.milk" label="All of it" />
        <checkbox v-model="page.like" label="I like it" checked-icon="favorite" unchecked-icon="favorite_border" color="negative" />
        <row class="gap-6 flex-wrap">
            <checkbox v-model="page.small" label="Small" size="sm" />
            <checkbox v-model="page.large" label="Large" size="lg" left-label />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Some of them, icons and sizes" height="300">
    <col class="p-6 gap-2">
        <checkbox v-model="page.tea" label="Tea" />
        <checkbox v-model="page.milk" label="Milk" />
        <checkbox :model="page.all" @update:model="page.set($event)" :indeterminate="page.tea != page.milk" label="All of it" />
        <checkbox v-model="page.like" label="I like it" checked-icon="favorite" unchecked-icon="favorite_border" color="negative" />
        <row class="gap-6 flex-wrap">
            <checkbox v-model="page.small" label="Small" size="sm" />
            <checkbox v-model="page.large" label="Large" size="lg" left-label />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub tea: bool,
    pub milk: bool,
    pub like: bool,
    pub small: bool,
    #[ruvi(default = true)]
    pub large: bool,
}

impl Page {
    pub fn all(&self) -> bool {
        self.tea && self.milk
    }

    pub fn set(&mut self, on: bool) {
        (self.tea, self.milk) = (on, on);
    }
}
```

</div>

</div>

## API

### `<checkbox>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is checked. |
| `indeterminate` | yes or no | no | Neither: it shows a dash, like one for a list where only some are checked. A click checks it. |
| `label` | text | none | The text next to it. |
| `left-label` | yes or no | no | Puts the text in front of it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `keep-color` | yes or no | no | Keeps the color while it isn't checked. |
| `checked-icon` | text | none | Shown while it is checked, instead of the box. |
| `unchecked-icon` | text | none | Shown while it isn't checked, instead of the box. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `error` | yes or no | no | Something is wrong: a red edge, and `error-message` under the text. |
| `error-message` | text | none | What is wrong. |
| `dense` | yes or no | no | Less space around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

What is inside it is its content.
