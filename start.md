# Getting started

You need [Rust](https://rustup.rs) 1.90 or newer. On Linux, Vulkan or OpenGL has to work, which it does on any desktop.

## Make an app

```sh
cargo install ruvi-cli

ruvi new my-app
cd my-app
ruvi dev
```

The first build takes a few minutes, as all of the graphics library is compiled; later ones take seconds. `ruvi dev` opens the app and, after every change you save, opens it again as it was. On Windows use `cargo run` for now.

## What a page looks like

This is a whole app in one file. Try it, then look at its two parts.

<div class="demo" data-demo="input-submit" data-title="A to-do list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-submit.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub text: String,
    #[ruvi(max = 3)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
}

impl Page {
    pub fn add(&mut self) {
        let title = std::mem::take(&mut self.text);
        if !title.trim().is_empty() {
            self.todos.insert(0, Todo { title });
            self.todos.truncate(3);
        }
    }
}
</rscript>

<template title="Enter to submit" height="230">
    <col class="p-6 gap-3">
        <input v-model="page.text" label="New to-do" placeholder="Press Enter to add it" maxlength="40" @submit="page.add" />
        <text v-if="page.todos.len == 0" class="text-sm text-muted">Nothing to do.</text>
        <text v-for="t in page.todos" class="body">{{ t.title }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Enter to submit" height="230">
    <col class="p-6 gap-3">
        <input v-model="page.text" label="New to-do" placeholder="Press Enter to add it" maxlength="40" @submit="page.add" />
        <text v-if="page.todos.len == 0" class="text-sm text-muted">Nothing to do.</text>
        <text v-for="t in page.todos" class="body">{{ t.title }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub text: String,
    #[ruvi(max = 3)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
}

impl Page {
    pub fn add(&mut self) {
        let title = std::mem::take(&mut self.text);
        if !title.trim().is_empty() {
            self.todos.insert(0, Todo { title });
            self.todos.truncate(3);
        }
    }
}
```

</div>

</div>

**The script is plain Rust.** `Page` is a store: a struct whose `pub` fields the template can show. The template calls it `page`, its name in snake case.

- A method that takes `&mut self`, like `add`, is an action. It changes fields, and that is all: ruvi finds out what changed and draws only that.
- A method that takes `&self` is a getter, and is shown like a field.
- A list has items with `#[derive(ruvi::Item)]`. `max` is how many rows the page has room for.

**The template is Vue's.**

- `v-model="page.text"` ties the input to a field, both ways.
- `@submit="page.add"` runs the action on Enter.
- `v-if` shows something only at times, and `v-for` repeats it.
- `{{ t.title }}` shows a value.
- `class` takes names like Tailwind's: `p-6` is padding, `gap-3` the space between.

A mistake in either fails the build at its line in the `.rui` file, and says what is there instead.

## Try an example in an app of your own

**Copy file** over an example copies all of it. Paste it over `ui/app.rui` in a new app and save.

## Where to go from here

- The [components](components.md), each with examples to click on.
- The [guide](guide.md): stores, components of your own, lists, background work and tests.
- The [dev kit](devkit.md): an inspector, live state and going back in time.
- [Shipping](shipping.md) an app, and the [platforms](platforms.md) it runs on.
