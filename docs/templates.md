# Templates

A template says what is on screen. It is written like Vue's: tags, `{{ }}` for values, `:` for what follows the state and `@` for what happens on a click.

[Example: A list with checkboxes](../site/live/demos/inputs/checkbox-list.rui)

## A `.rui` file

A file is a list of sections, like a Vue single-file component. A page usually has two:

```html
<rscript>
import "ruvi:kit";

#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
}
</rscript>

<template title="Hello" width="480" height="320">
    <col class="p-6 gap-3">
        <input v-model="page.name" label="Your name" />
        <text v-if="page.name != ''">Hello, {{ page.name }}!</text>
    </col>
</template>
```

| Section | What it holds |
| --- | --- |
| `<rscript>` | [Imports](own-components.md#imports), then Rust: stores, their items, helpers, `use`s. `<rscript src="store.rs"/>` keeps it in its own file. |
| `<template>` | The layout. In the app's main file it is the window, in an imported file a component named after the file. |
| `<style>` | `<color>`, `<gradient>` and `<shadow>` tokens, `<class>`es, and what [sets up your look](theming.md): `<theme>`, `<font>`, `<icons>` and `<defaults>`. |
| `<import src="..."/>` | Another `.rui` file: its tokens, classes, components and stores. `ruvi:kit` and `ruvi:theme` are built in. The same as `import "...";` in an `<rscript>`. |
| `<component name="...">` | A component, for files that hold several. |

### The window

The `<template>` of the main file takes `title`, `app-id`, `icon`, `width`, `height`, `min-width`, `min-height`, `bg`, `resizable`, `frameless` (for a [title bar of your own](components/window-bar.md)) and `focus-color`. [Shipping](shipping.md#name-it) says what `app-id` and `icon` are for.

### Tokens and classes of your own

```html
<style>
    <color name="surface" value="#1e293b" />
    <gradient name="brand" from="#4f46e5" to="#7c3aed" />
    <shadow name="card" x="0" y="10" blur="28" color="#00000066" />
    <class name="card" apply="p-6 gap-3 rounded-2xl bg-surface shadow-card hover:lift-3" />
</style>
```

`apply` takes utility classes. Attributes work too, and win over it: `<class name="card" apply="p-5 rounded-2xl bg-surface" radius="18"/>`.

## Template syntax

### Show and change values

| To | Write |
| --- | --- |
| Show a value | `<text>{{ notes.total }} notes</text>` |
| Let an attribute follow the state | `:bg="page.on ? $primary : $surface"`, `:width="p.cpu + '%'"`. Without the `:` it is plain text: `width="50%"`. |
| Tie a field to the state, both ways | `v-model="page.name"`. `v-model.trim` drops the spaces around the text. |
| Run an action | `@click="page.save"`, or `@click="page.remove(i)"` with a value. |
| Run it only sometimes | `@click="page.open && page.close"` |
| Change a field right there | `@click="page.count += 1; page.open = false"` |

A text field also has `@submit` (Enter) and `@change`. All events are in [Keyboard, mouse, touch and files](input.md) and the [reference](reference.md#interaction-attributes).

### Show it only sometimes, or repeat it

```html
<text v-if="page.todos.len == 0">Nothing to do.</text>
<text v-else-if="page.left == 0">All done.</text>
<text v-else>{{ page.left }} left</text>

<row v-for="(t, i) in page.todos">
    <text>{{ i + 1 }}. {{ t.title }}</text>
</row>
```

- What `v-if` hides takes no space and no gap, draws nothing and can't be clicked.
- `i` counts from 0, and is a number in expressions. Leave it out if you don't need it: `v-for="t in page.todos"`.
- `v-for="n in 5"` counts from 1. How far has to be known when the app is built, and is 200 at most. `v-if="n <= page.count"` leaves out the rest.
- More about lists, nested and long ones too: [Lists](lists.md).

### If you know Vue

Most of it is the same: `v-if`, `v-else-if`, `v-else`, `v-for`, `v-model`, `:attr`, `@event`, `$emit`, `$event`, `$slots`, `<slot name>`, `<template #name>`, and attributes that fall through to a component's root. These are different:

| In Vue | Here |
| --- | --- |
| `{{ }}` anywhere | In `<text>`. |
| `v-model="field"` | `v-model="store.field"`: a field of a store, of a `v-for` item or a component's prop. |
| `v-for="p in sorted"` | `v-for="p in store.list" v-by="v in store.order"`: [rows in another order](reference.md#rows-in-another-order), without copying them. |
| `watchEffect` | `v-watch="own.work(count)"` in a component: [runs when what it reads changed](reference.md#work-that-follows-state). |
| `$emit('moved', a, b)` with several values | They are `$event.0` and `$event.1`. |
| `&lt;` and `&amp;&amp;` in attributes | Not needed: write `<` and `&&`, in `{{ }}` too. |

## Utility classes

`class` takes Tailwind's names. Each becomes a plain attribute when the app is built, so they cost nothing while it runs:

```html
<box class="p-5 gap-2 rounded-2xl bg-surface border border-line shadow-card hover:bg-surface-2 hover:lift-2">
    <text class="text-xs font-semibold text-muted">CPU</text>
    <text class="text-2xl font-bold text-text">{{ fixed(system.cpu, 0) }}%</text>
</box>
```

- **Sizes**: a step is 4 pixels, so `p-4` is 16. `p-[13]` is 13.
- **Colors, gradients and shadows** are your tokens: `bg-danger` is `$danger`. So they follow your theme and the kit's.
- **Only sometimes**: `hover:`, `press:`, `focus:`, `disabled:`, `dark:` and `light:` go in front.
- **By the window's width**: `sm:` to `2xl:`, `max-md:` and `landscape:`. Write the phone's layout first: `class="flex-col gap-3 md:flex-row md:gap-6"`.

[Layout, grid and classes](layout-grid.md) has all of them, with examples.

### Classes that follow the state

`:class="{ 'bg-accent': page.on, 'bg-danger': page.failed }"`, as in Vue. The last one that holds wins, and without any the static class counts.

Text color, background, border, corners, shadow, opacity, padding, gap, `justify-` and `items-` can change this way. For the rest, switch between two elements with `v-if` and `v-else`.

### Which one wins

- An element's own attributes beat its utilities, and these beat its named classes. `class="card pt-0"` keeps the card's other padding.
- Two utilities that set the same thing, `rounded rounded-lg`, are an error.
- A typo is one too, and names the right one: `unknown value 'xxl'; did you mean 'rounded-xl'?`
- Widths change the layout: direction, sizes, padding, margin, gap, wrap, justify, align and what is shown. Colors and text sizes they can't.

## Expressions

What is in `{{ }}` and in `:` attributes is compiled to Rust, and its types are checked when the app is built.

[Example: A button that follows the state](../site/live/demos/buttons/btn-loading.rui)

| | |
| --- | --- |
| Values | `12`, `0.5`, `'text'`, `true`, `#22c55e`, `$token`, `transparent` |
| Names | `store.field`, `store.getter`, `store.list.len`, `item.field`, `i`, a prop |
| Logic | `a && b`, `a \|\| b`, `!a`, `a ? b : c` (also `and`, `or`, `not`) |
| Compare | `==`, `!=`, `>`, `>=`, `<`, `<=` |
| Math | `+`, `-`, `*`, `/`, `%`; `+` also joins text: `'CPU ' + n` |
| Cases | `match state { 'R' \| 'D': $ok, 'Z': $danger, _: $faint }`. The `_` is needed, and comes last. |

### Format numbers, times and dates

| Write | To show |
| --- | --- |
| `fixed(n, 1)` | `12.3` |
| `thousands(n)` | `1,234` |
| `bytes(n)` | `1.5 KB` |
| `duration(secs)` | `3h 2m` |
| `clock12('14:30')` | `2:30 PM` |
| `format_date(page.due, 'D MMM YYYY')` | `9 Mar 2026`: [all masks](helpers.md#dates) |

Keep raw numbers in stores and format them here. Then Rust only copies plain facts, comparing numbers costs nothing, and text is made only when its value changed.

### All other functions

| | |
| --- | --- |
| Numbers | `percent(part, whole)`, `round`, `floor`, `ceil`, `abs`, `min(a, b)`, `max(a, b)`, `clamp(x, lo, hi)`. `snap(x, step, from)`: the nearest step, without float noise: `0.7`, not `0.70000005`. |
| Lists | `list.len`, `count(list, 'done')`, `find(list, 'id', value, 'name')`, `join(list, 'done', 'name')`, `sum(list, 'price')`, `cell(row, 'price')`: [all about them](reference.md#lists-in-expressions) |
| Text | `len(text)`, `upper(text)`, `lower(text)`, `capitalize(text)`, `trim(text)`, `initials(name)`, `replace(text, '/', ' to ')` |
| Letters | `letter(text, n)`: the character at place `n`, from 0. `mask(text)`: a dot for each. `masked(text, 'phone')`: in an [input mask](components/input.md#masks). |
| Lines | `lines(text)`: how many. `line(text, n)`: one, from 0. `file_name(text)`: the last part of a path, of several with commas. |
| Colors | `$token/20` (a fifth of its opacity), `alpha(color, 0.5)`, `mix(a, b, t)`, `light-dark(#fff, #000)`, `hex(color)` as text |
| Theme | `is_dark()` |
| Pages | `on_route('/orders')`, `on_path(path, '/orders/:id')`, `path_part(path, 1)`: [routes](routes.md) |
| Words | `word('cancel')`: what the kit says by itself, in [the app's language](theming.md#the-kits-words). `part('a\|b', 1)`: a part of a list. |
