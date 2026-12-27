# Your own components

Make a component for what appears more than once, or to split a long page. It is a `.rui` file with a `<template>`, and its tag is the file's name.

## Components

Two files: the component, and a page that uses it. `components/person-row.rui`:

```html
<rscript>
import "ruvi:kit";

#[derive(ruvi::Props)]
pub struct Props {
    pub name: String,
    pub online: bool,
}
</rscript>

<template>
    <row class="p-3 gap-3 items-center">
        <avatar :label="name" />
        <text class="body">{{ name }}</text>
        <badge v-if="online" label="online" color="positive" />
    </row>
</template>
```

```html
<rscript>
import person-row from "components/person-row.rui";
</rscript>

<template title="People">
    <person-row name="Ada" online />
</template>
```

| In Vue | In its `<rscript>` |
| --- | --- |
| `defineProps` | `#[derive(ruvi::Props)] pub struct Props { ... }` |
| `defineEmits` | `#[derive(ruvi::Emits)] pub enum Emits { ... }` |
| `ref`, `reactive` | `#[derive(ruvi::Store)] pub struct ... { ... }` |

`Props` and `Emits` exist only for the compiler: they are filled in when the app is built, and cost nothing while it runs.

### One with everything

A button that asks before it acts has props, an event and state of its own. `components/confirm-button.rui`:

```html
<rscript>
import "../theme.rui";
import action-button from "action-button.rui";

/// What the parent passes in.
#[derive(ruvi::Props)]
pub struct Props {
    pub label: String,
    #[ruvi(default = "Sure?")]
    pub ask: String,
}

/// What it tells the parent.
#[derive(ruvi::Emits)]
pub enum Emits {
    Confirmed,
}

/// Its own state: each <confirm-button> has one.
#[derive(ruvi::Store)]
pub struct ConfirmButton {
    pub asking: bool,
}
</rscript>

<template>
    <row class="w-fit gap-2">
        <action-button v-if="!asking" :label="label" @click="asking = true" />
        <action-button v-if="asking" :label="ask" @click="asking = false; $emit('confirmed')" />
        <action-button v-if="asking" label="No" @click="asking = false" />
    </row>
</template>
```

```html
<confirm-button label="Reset" @confirmed="counter.reset" v-if="counter.count != 0" />
```

It is in `examples/counter`, with a test.

### Props

Each field is a prop. Inside it is used by name, `{{ label }}` or `:bg="tone"`. The page gives it as `label="..."`, or `:label="expr"`.

| Field | |
| --- | --- |
| `pub label: String` | Has to be given. |
| `#[ruvi(default = "Sure?")]` | Doesn't have to. |
| `pub flat: bool` | `false` if it isn't given. `<btn flat/>` is enough to set it. |
| `pub note: Option<String>` | May be missing: `v-if="note.is_some()"` tells whether it is there, and `{{ note }}` is its value. Numbers, `bool` and `ruvi::Color` can be optional too. |
| `pub color: ruvi::Color` | `color="primary"` names a token, `color="#hex"` is a color. Bound, a token has its `$`: `:color="page.hot ? $negative : $primary"`. |

- Types are checked when the app is built: `size="big"` for an `f32` is an error, and so is `:size="user.name"`.
- Text, numbers, colors and flags like `selected` or `loading` can follow state.
- A prop that decides the component's shape, like `size`, `dense`, `flat` or `align`, can't. It is settled when the app is built, so it costs nothing. The error names the prop.

### Events

Each variant of `Emits` is an event, in kebab case: `ValueChanged` is `@value-changed`. `$emit('value-changed')` sends it, and the page handles it like `@click`. An event that the component doesn't declare is an error where it is used.

An event can carry a value:

| Variant | Sent with | Taken with |
| --- | --- | --- |
| `Picked(i32)` | `$emit('picked', id)` | `@picked="page.at = $event"` |
| `Moved(i32, i32)` | `$emit('moved', from, to)` | `$event.0` and `$event.1` |
| `Opened(Todo)`, a list's item | `$emit('opened', todo)` | `$event.name`, its fields |

- The value is a number, `bool`, `String`, `ruvi::Color` or a list's item.
- A method written alone gets the value: `@picked="page.pick"` calls `fn pick(&mut self, id: i32)`, and `@opened="page.open"` calls `fn open(&mut self, todo: &Todo)`.
- In a `v-for`, the index comes first: `@picked="page.pick(i, $event)"`.

### v-model

A prop named `model` is what `v-model="store.field"` ties to a field. Setting it in the component changes the field:

```html
<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub model: bool,
    pub label: String,
}
</rscript>

<template>
    <box class="p-3 rounded-lg" @click="model = !model">
        <text>{{ model ? 'On: ' : 'Off: ' }}{{ label }}</text>
    </box>
</template>
```

- For more than one, name the prop: `v-model:title="store.title"` ties `title`.
- It works on a field of a `v-for` item too: `<checkbox v-for="t in page.todos" v-model="t.done" />`.

Who can change a prop depends on how the page gives it:

| The page writes | When the component sets it |
| --- | --- |
| `v-model:open="page.open"` | The page's field changes. |
| `:open="page.open"` | The build fails there: it is read-only. |
| `:open="page.open" @update:open="page.asked($event)"` | The page's method decides. |
| Nothing, and the prop has a default | It is the component's own: `<fold-box label="More" />` opens and closes by itself. |

### State of its own

A `#[derive(ruvi::Store)]` in a component is its own state. Inside it is used by bare name, like `asking` above. Every use has its own copy, also in the [rows of a `v-for`](lists.md#components-in-rows).

A store in a file of its own, `import "@/stores/todos.rs";`, is shared by all of them instead.

### What goes on its root

Attributes that aren't props, like `@click`, `id`, `v-if`, `width` and `class`, go on the component's outermost element, as in Vue.

- A handler there runs after the component's own for the same event.
- Classes add up, and yours win over the component's: `<btn class="w-40" />`.
- If the root is an `<overlay>`, they go on what it shows.

### Props from around it, and from inside it

- **From a component around it**: `#[ruvi(from = "btn-group")]` on a prop. If it isn't given, it has the value of the same prop of the nearest `<btn-group>` around it. So `<btn-group flat>` makes all its buttons flat, and `<btn :flat="false">` in it isn't.
  - Several names go with spaces, `from = "list table"`: the nearest counts.
  - Both props need the same type.
  - A pub field of that component's own store counts as well, so parts can follow its state.
  - It is Vue's `provide` and `inject`, worked out when the app is built.
- **From the parts in it**: `#[ruvi(each = "my-tab.name")]` on a `String` prop collects an attribute of each `<my-tab>` right in the component, a line for each, also of those with `v-if` and `v-for`. `line(names, 0)` is the first.

### Several in one file, and the short form

- `<component name="...">` blocks keep several components in one file, each with its own `<rscript>` or `props`.
- `<template props="label tone=$accent" emits="confirmed">` is an older, shorter form. It still works for small components.

## Slots

A slot is where a component shows what the page puts in it. `components/panel.rui`:

```html
<template>
    <col class="card">
        <row v-if="$slots.header"><slot name="header" /></row>
        <slot><text>Nothing here yet.</text></slot>
        <slot name="footer" />
    </col>
</template>
```

```html
<panel>
    <template #header><text class="h2">Notes</text></template>
    <text>What isn't in a template goes in the plain slot.</text>
</panel>
```

[Example: Content of your own in a button](../site/live/demos/buttons/btn-slot.rui)

- What is inside a `<slot>` shows when nothing was given for it.
- `$slots.header` tells whether it was given, `$slots['top-bar']` for a name with a `-`, and `$slots.default` for the plain one. It is known when the app is built, so an empty header costs nothing.
- Names in it mean what they mean where it is written: the page's stores, the item of the `v-for` it is in.
- A component can pass a slot on: `<panel><template #header><slot name="title" /></template></panel>`.
- `<template v-slot:header>` is the long way to write `<template #header>`.

A slot can hand values to the page, each a plain name:

```html
<slot name="row" :item="it" :index="i" />                               <!-- in the component -->
<template #row="{ item, index }"><text>{{ item.name }}</text></template> <!-- in the page -->
```

One that is a field of a store or a prop can be changed there, with `v-model="value"`.

Two things differ from Vue:

- A `v-if` on `<template #header>` can't follow state. Put it on what is in the template.
- A name the component doesn't have, the same one twice, and children for a component without a `<slot/>` are errors, at your line. Vue drops them, with a warning at most.

## Imports

Imports go at the top of the `<rscript>`:

```html
<rscript>
import { btn, checkbox } from "ruvi:kit";
import todo-item from "components/todo-item.rui";
import { todos-page, about-page } from "pages";
import "theme.rui";
import "@/stores/todos.rs";
</rscript>
```

| Import | What you get |
| --- | --- |
| `{ btn } from "ruvi:kit"` | Only the components you name, with what they use. |
| `todo-item from "components/todo-item.rui"` | The component in that file. |
| `{ todos-page } from "pages"` | From a folder, the file `todos-page.rui` in it. From a `.rui` file that holds several, a `<component>` of it. |
| `"theme.rui"` | Everything in the file: its tokens, classes, components and stores. |
| `"@/stores/todos.rs"` | A store, shared by every file that imports it. |

- **Paths** are relative to the importing file, or start with `@/`: the project's `ui/` folder, so the path is the same from every file. What isn't in `ui/` is looked for in the project's own folder.
- **Names** stay: `import card from "big-card.rui"` is an error. `TodoItem` is another way to write `todo-item`.
- **Each file is read once**, however many import it. So let a file import what it uses. What one file imports can be used in all of them.
- **Outside the `<rscript>`**, `<import src="..." />` does the same for a whole file, and `<rscript src="...">` for a store.

## The built-in kit

The kit has 109 components: buttons, inputs, lists, cards, tabs, dialogs, menus and more. [Components](components.md) has them all, with their props and examples.

| Import | What you get |
| --- | --- |
| `import { btn, input } from "ruvi:kit";` | These two, and the kit's theme. |
| `import "ruvi:kit";` | All of it. What a page doesn't use isn't in the binary. |
| `import "ruvi:kit/buttons";` | One section. |
| `import "ruvi:theme";` | Just the theme: [colors](theming.md#the-kits-colors) like `bg`, `surface`, `text`, `muted` and `primary`, and classes for text: `h1`, `h2`, `body`, `label` and `sub`. |

To change the kit, declare a token, class or component with the same name. Yours takes its place everywhere, inside the kit's components too. This recolors every button:

```html
<style><color name="primary" value="#f472b6"/></style>
```

Each component is a file like yours, with its props in `<rscript>`. So [its source](../crates/ruvi-build/kit) is also an example to copy. If something you give one is wrong, the error points at your line. In a checkout, `cargo run -p gallery` shows them all.

## Setting up your look

Put it in one file that the others import, `ui/theme.rui`:

```html
<import src="ruvi:kit" />

<style>
    <theme mode="auto" />                                           <!-- dark, light, or the system's -->
    <color name="primary" value="#fb7185" light="#be123c" />        <!-- the brand, in dark and light mode -->
    <font name="sans" src="fonts/Inter-Regular.ttf" />              <!-- goes into the binary -->
    <icons src="icons" />                                           <!-- each .svg in ui/icons/ is an <icon> -->
    <defaults for="notify" position="bottom" timeout="3" />         <!-- for every <notify> that doesn't say -->
</style>
```

- Without a `<theme>` an app is dark.
- A store changes the mode with `ruvi::theme::set(Mode::Light)`, and a color with `ruvi::theme::set_color("primary", color)`.
- A template has `is_dark()`, and the utilities `dark:` and `light:`.

[Your look](theming.md) has all of it.
