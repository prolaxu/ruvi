# Components

`rui:kit` follows Quasar's component names and props, without the `q-` prefix.
`examples/gallery` shows every component that is done.

```html
<btn label="Save" color="positive" @click="form.save" />
<btn flat dense label="Cancel" />
<input v-model="form.name" label="Name" />
<toggle v-model="prefs.dark" label="Dark mode" />
```

Each component is a file like one of yours, `crates/rui-build/kit/<section>/<component>.rui`: its `Props`, `Emits` and state in `<rscript>`, then its `<template>`. `<import src="rui:kit" />` brings them all; a section (`rui:kit/buttons`) or one component (`rui:kit/buttons/btn`) can be imported alone.

Conventions:
- Flags are bare: `flat`, `outline`, `dense`, `rounded`.
- Colors are token names: `color="primary"`, `positive`, `negative`, `warning`, `info`, `secondary`, `dark`, or your own.
- Values use `v-model`.
- Events use `@name`, with `emits` and `$emit` as in Vue.
- Parts are named slots: `<template #action>`.

| Status | Meaning |
| --- | --- |
| ✅ | done, in `crates/rui-build/kit/` (one file per component) |
| 🟡 | needs a compiler feature first |
| 🔴 | needs a runtime feature first |

## Features the components rely on

| Feature | Status | Unblocks |
| --- | --- | --- |
| Stores in Rust, Pinia style (`#[derive(rui::Store)]`) | ✅ | everything |
| Utility classes, `:class`, `hover:`/`press:`/`focus:`, `md:` breakpoints | ✅ | styling |
| A component's own `<rscript>` state, one copy per use (also inside `<component>`) | ✅ | expansion-item |
| Inline handlers: `@click="on = !on"`, `n += 1`, `a = b; store.save()` | ✅ | small components |
| `v-model` on components (a `model` prop) | ✅ | checkbox, toggle, radio, tabs… |
| Named slots with fallback content (`<slot name="x">…</slot>`, `<template #x>`) | ✅ | card, layout, banner |
| Component events (`emits="remove"`, `$emit('remove')`, `@remove` at the use site), with a value (`Picked(i32)`, `$event`) | ✅ | chip, dialog |
| Bare flags (`<btn flat/>`) and color names (`color="primary"`) | ✅ | every component |
| Fixed `:class` entries overriding base utilities (`'h-8': dense`) | ✅ | size and style modifiers |
| `v-if` on a component's root | ✅ | tab-panel |
| Functions `mask`, `initials`, `len`, `upper`, `lower` | ✅ | password, avatar |
| Snapshots scrolled down (`RUI_SNAPSHOT_SCROLL`) | ✅ | testing long pages |
| A component with its own state inside `v-for` (also nested): one copy of its store per row, `ui.expansion_item_1[row]` from Rust | ✅ | a list of expansion items |
| `v-for` inside `v-for`, two deep: `v-for="t in g.tasks"` in `v-for="(g, gi) in s.groups"`; both items and indexes readable; `s.move(gi, ti)` actions; `g.tasks.len` | ✅ | tree, grid of a list, calendar, kanban |
| Overlay layer: `<overlay v-if position @close auto-close hover passive>`, drawn on top, modal (unless `passive`), Esc closes | ✅ | dialog, drawer, menu, select, notify, confirm, tooltip |
| Handlers and props resolved where they're written (fallthrough `@click`, `$emit` through a child) | ✅ | btn-dropdown, confirm |
| Hover snapshots (`RUI_SNAPSHOT_CURSOR=x,y`) | ✅ | testing tooltips |
| Drag input: `@drag="..."` with `$event.x` / `$event.y` (0 to 1 across the box), and `$event.start` | ✅ | slider, range |
| Percent widths inside a row (were applied twice) | ✅ fixed | range, any `w-1/2` in a row |
| `#[rui(default = 20)]` for a float field (no Rust warning) | ✅ | |
| Icons: `<icon name="search">`, 874 names (Font Awesome 4.7 built in, plus Material names like `close`, `settings`, `more_vert`); `:name="on ? 'check' : 'close'"`; unknown names are a build error with a suggestion | ✅ | icon, icons in btn, chip, avatar, banner, notify, menu-item |
| Images: `<img src="assets/x.png">` (embedded at build time) or `:src` from a store (`rui::ImageSrc`); PNG and JPEG; `fit="cover"`/`contain`; loaded only once on screen | ✅ | img, avatar with a picture |
| Text editing: a caret, mouse and Shift selection, double-click words, Ctrl+A/C/X/V, Home/End, Ctrl+arrows by word; `multiline` inputs and wrapping text (`whitespace-normal`) | ✅ | textarea |
| Keyboard focus: Tab moves through buttons and fields in order, stays inside an open dialog, and scrolls the focused element into view | ✅ | forms, dialogs |
| Virtual lists: `v-for ... virtual` on fixed-height rows lays out only the rows on screen (10,000 rows cost the same as 30) | ✅ | virtual-scroll, long tables |
| Scroll areas: `<scroll class="h-80">` clips and scrolls its content, with its own wheel, scrollbar and hit testing | ✅ | scroll-area, virtual-scroll |
| Animation over time | 🔴 | spinner, circular-progress, skeleton shimmer |

## Layout

| Component | Status | Notes |
| --- | --- | --- |
| page | ✅ | centered column, `max` width |
| layout | ✅ | `#header`, `#drawer` (shown from md up), `#footer` |
| toolbar, toolbar-title | ✅ | |
| space | ✅ | pushes what follows to the end of a row |
| separator | ✅ | `vertical`, `spaced` |
| heading, section | ✅ | |
| card, card-section, card-actions | ✅ | `flat`, `bordered`, `align` |
| splitter | 🟡 | drag works; needs a drag measured against the parent, not the handle |
| scroll-area | ✅ | `<scroll>` with a height or `max-h-…`; one can hold another |
| drawer | ✅ | `v-model`, `side` left or right, over the page |

## Buttons

| Component | Status | Notes |
| --- | --- | --- |
| btn | ✅ | `color`, `text-color`, `flat`, `outline`, `unelevated`, `rounded`, `dense`, `size`, `loading` (ignores clicks) |
| btn-group | ✅ | |
| btn-toggle, btn-option | ✅ | one choice of several |
| btn with an icon | ✅ | `icon`, `icon-right`, `round` for icon-only |
| btn-dropdown | ✅ | a menu of its own |
| fab | 🔴 | overlay, icons |

## Inputs

| Component | Status | Notes |
| --- | --- | --- |
| input | ✅ | label inside, `placeholder`, `password`, `dense`; `@submit`, `@change`, `maxlength`, `autofocus` |
| field | ✅ | label, `hint`, `error` with `error-message` |
| checkbox | ✅ | |
| toggle | ✅ | |
| radio | ✅ | |
| number-input | ✅ | `step`, `min`, `max` |
| search | ✅ | clear button |
| rating | ✅ | 5 stars |
| textarea | ✅ | `v-model`, `rows`; Enter adds a line, Ctrl+Enter submits |
| select, select-option | ✅ | `display` for what the closed field shows |
| autocomplete | 🔴 | overlay |
| slider | ✅ | `min`, `max`, `step`, `label` |
| range | ✅ | `:lo` and `:hi` (two fields), `min`, `max`, `step` |
| date, time | 🔴 | overlay, nested `v-for` |
| color | 🔴 | overlay, drag |
| file picker | 🔴 | system dialog |

## List and data

| Component | Status | Notes |
| --- | --- | --- |
| list, item, item-section, item-label | ✅ | `bordered`, `separator`, `clickable`, `active`, `dense`, `side`, `avatar`, `caption`, `header` |
| expansion-item | ✅ | keeps its own open state |
| markup-table, tr, td | ✅ | `header`, `clickable`, `active`, `align`, `width` |
| timeline, timeline-entry | ✅ | `color`, `last` |
| linear-progress | ✅ | `value` 0 to 1 |
| stat | ✅ | |
| table from data (columns from a list) | 🟡 | nested `v-for` |
| tree | 🟡 | nested `v-for` |
| virtual-scroll | ✅ | `virtual` on a `v-for` of fixed-height rows inside a `<scroll>` |
| circular-progress | 🔴 | arcs |

## Display

| Component | Status | Notes |
| --- | --- | --- |
| avatar | ✅ | initials from `label`, or `text`; `size`, `square` |
| badge | ✅ | `outline` |
| chip | ✅ | `selected`, `outline`, `dense`, `removable` (sends `remove`) |
| kbd | ✅ | |
| empty-state | ✅ | |
| skeleton | ✅ (still) | `kind` text, rect or circle; 🔴 for the shimmer |
| icon | ✅ | `name`, `class="text-lg text-primary"` for size and color |
| img | ✅ | `src`/`:src`, `fit`, `alt` |
| spinner | 🔴 | animation |

## Navigation

| Component | Status | Notes |
| --- | --- | --- |
| tabs, tab, tab-panel | ✅ | each takes the same `v-model` |
| breadcrumbs, breadcrumb | ✅ | `last` |
| pagination | ✅ | ‹ Page 3 of 10 › |
| steps, step | ✅ | `last` |
| menu, menu-item | ✅ | under a `<box>` parent, `above`; a click on an item closes it |
| context menu | 🔴 | overlay, right click |

## Feedback

| Component | Status | Notes |
| --- | --- | --- |
| banner | ✅ | `color`, `dense`, `#action` |
| dialog | ✅ | `v-model`, `persistent`, `position`, `width` |
| confirm | ✅ | `title`, `message`, `ok`, `cancel`, `color`; sends `ok` |
| notify (toast) | ✅ | the page stays usable; `v-model`, `message`, `caption`, `color`, `position`; auto-hide after a delay needs a timer (🔴) |
| tooltip | ✅ | `text`, `above`; inside a `<box>` |
| popup-proxy, popover | 🔴 | overlay |
| inner-loading | 🔴 | overlay, animation |

## Next

1. ✅ Overlay layer and its components. Still open: autocomplete (needs filtering in Rust; a `search` with a `menu` works today), date and time (need nested `v-for`), context menu (right click).
2. ✅ Drag, slider and range. Still open: splitter and color picker (drag against the parent box; an `hsv()` function).
3. ✅ Icons and images.
4. ✅ Text editing, then textarea.
5. ✅ Scroll areas and virtual lists, then scroll-area and virtual-scroll. Still open: a `<scroll>` inside `v-for`.
6. Animation, then spinner, circular-progress and the skeleton shimmer.
7. ✅ Compiler: component state inside `v-for`, and nested `v-for`. Still open: tree and the data table (the compiler side is ready).
