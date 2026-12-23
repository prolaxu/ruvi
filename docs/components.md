# Components

`ruvi:kit` follows Quasar's component names and props, without the `q-` prefix.
`examples/gallery` shows every component that is done.

```html
<btn label="Save" color="positive" @click="form.save" />
<btn flat dense label="Cancel" />
<input v-model="form.name" label="Name" />
<toggle v-model="prefs.dark" label="Dark mode" />
```

Each component is a file like one of yours, `crates/ruvi-build/kit/<section>/<component>.rui`: its `Props`, `Emits` and state in `<rscript>`, then its `<template>`. `import { btn, input } from "ruvi:kit";` at the top of an `<rscript>` brings those, `import "ruvi:kit";` all of them, and `import "ruvi:kit/buttons";` a section.

Conventions:
- Flags are bare: `flat`, `outline`, `dense`, `rounded`.
- Colors are token names: `color="primary"`, `positive`, `negative`, `warning`, `info`, `secondary`, `dark`, or your own.
- Values use `v-model`, also on a field of a `v-for` item.
- Events use `@name`, with `emits` and `$emit` as in Vue.
- Parts are named slots: `<template #action>`.

| Status | Meaning |
| --- | --- |
| ✅ | done, in `crates/ruvi-build/kit/` (one file per component) |
| 🟡 | needs a compiler feature first |
| 🔴 | needs a runtime feature first |

## Features the components rely on

| Feature | Status | Unblocks |
| --- | --- | --- |
| Stores in Rust, Pinia style (`#[derive(ruvi::Store)]`) | ✅ | everything |
| Utility classes, `:class`, `hover:`/`press:`/`focus:`, `md:` breakpoints | ✅ | styling |
| A component's own `<rscript>` state, one copy per use (also inside `<component>`) | ✅ | expansion-item |
| Inline handlers: `@click="on = !on"`, `n += 1`, `a = b; store.save()` | ✅ | small components |
| `v-model` on components (a `model` prop), also in `v-for` rows | ✅ | checkbox, toggle, radio, tabs… |
| Named slots with fallback content (`<slot name="x">…</slot>`, `<template #x>`) | ✅ | card, layout, banner |
| Component events (`Remove` in `Emits`, `$emit('remove')`, `@remove` at the use site), with values (`Picked(i32)`, `$event`) | ✅ | chip, dialog |
| Bare flags (`<btn flat/>`) and color names (`color="primary"`) | ✅ | every component |
| Fixed `:class` entries overriding base utilities (`'h-8': dense`) | ✅ | size and style modifiers |
| `v-if` on a component's root | ✅ | tab-panel |
| Functions `mask`, `initials`, `len`, `upper`, `lower`, `hex` | ✅ | password, avatar, color-picker |
| Snapshots scrolled down (`RUVI_SNAPSHOT_SCROLL`) | ✅ | testing long pages |
| A component with its own state inside `v-for` (also nested): one copy of its store per row, `ui.expansion_item_1[row]` from Rust | ✅ | a list of expansion items |
| `v-for` inside `v-for`, 8 deep at most: `v-for="t in g.tasks"` in `v-for="(g, gi) in s.groups"`; both items and indexes readable; `s.move(gi, ti)` actions; `g.tasks.len` | ✅ | tree, grid of a list, calendar, kanban |
| Overlay layer: `<overlay v-if position @close auto-close hover passive>`, drawn on top, modal (unless `passive`), Esc closes; also in the rows of a `v-for` | ✅ | dialog, drawer, menu, select, notify, confirm, tooltip |
| Handlers and props resolved where they're written (fallthrough `@click`, `$emit` through a child) | ✅ | btn-dropdown, confirm |
| Hover snapshots (`RUVI_SNAPSHOT_CURSOR=x,y`) | ✅ | testing tooltips |
| Drag input: `@drag="..."` with `$event.x` / `$event.y` (0 to 1 across the box), `$event.dx` / `$event.dy`, `$event.start` and `$event.end` | ✅ | slider, range |
| Percent widths inside a row (were applied twice) | ✅ fixed | range, any `w-1/2` in a row |
| `#[ruvi(default = 20)]` for a float field (no Rust warning) | ✅ | |
| Icons: `<icon name="search">`, 874 names (Font Awesome 4.7 built in, plus Material names like `close`, `settings`, `more_vert`); `:name="on ? 'check' : 'close'"`; unknown names are a build error with a suggestion | ✅ | icon, icons in btn, chip, avatar, banner, notify, menu-item |
| Images: `<img src="assets/x.png">` (embedded at build time) or `:src` from a store (`ruvi::ImageSrc`); PNG, JPEG, WebP and still GIFs; `fit="cover"`/`contain`; loaded only once on screen | ✅ | img, avatar with a picture |
| Text editing: a caret, mouse and Shift selection, double-click words, Ctrl+A/C/X/V, Home/End, Ctrl+arrows by word, undo and redo; `multiline` inputs and wrapping text (`whitespace-normal`) | ✅ | textarea |
| Keyboard focus: Tab moves through buttons and fields in order, stays inside an open dialog, and scrolls the focused element into view | ✅ | forms, dialogs |
| Virtual lists: `v-for ... virtual` on fixed-height rows lays out only the rows on screen (10,000 rows cost the same as 30) | ✅ | virtual-scroll, long tables |
| Scroll areas: `<scroll class="h-80">` clips and scrolls its content, with its own wheel, scrollbar and hit testing | ✅ | scroll-area, virtual-scroll |
| Animation: `animate-spin` (turns an `arc`) and `animate-pulse`; still with `RUVI_REDUCED_MOTION=1` | ✅ | spinner, circular-progress, skeleton, btn `loading` |
| Keys: `@keydown.left`, `@keydown.ctrl.s`; up and down in open menus | ✅ | slider, range, number-input, rating, select |
| Right click: `@contextmenu`, and `<overlay position="pointer">` | ✅ | context-menu |
| `<overlay timeout="5">` closes by itself | ✅ | notify |
| Screen readers: `role` and `aria-…`; every component says what it is, its name and its state | ✅ | all |
| `opacity`, and `:disabled` for clicks, keys, focus and hover | ✅ | `disable` on buttons and inputs |

## Layout

| Component | Status | Notes |
| --- | --- | --- |
| page | ✅ | centered column, `max` width |
| layout | ✅ | as tall as the window: `#header`, `#drawer` (shown from md up) and `#footer` stay in place, the page scrolls |
| toolbar, toolbar-title | ✅ | |
| space | ✅ | pushes what follows to the end of a row |
| separator | ✅ | `vertical`, `spaced` |
| heading, section | ✅ | |
| card, card-section, card-actions | ✅ | `flat`, `bordered`, `align` |
| splitter | ✅ | `#before`, `#after`; `v-model` in percent, `min`, `max`; drag or arrow keys. Side by side only |
| scroll-area | ✅ | `<scroll>` with a height or `max-h-…`; one can hold another |
| drawer | ✅ | `v-model`, `side` left or right, over the page |

## Buttons

| Component | Status | Notes |
| --- | --- | --- |
| btn | ✅ | `color`, `text-color`, `flat`, `outline`, `unelevated`, `rounded`, `dense`, `size`, `disable`, `loading` (a spinner; ignores clicks) |
| btn-group | ✅ | |
| btn-toggle, btn-option | ✅ | one choice of several |
| btn with an icon | ✅ | `icon`, `icon-right`, `round` for icon-only |
| btn-dropdown | ✅ | a menu of its own |
| fab | ✅ | floats over a corner of the window: `icon`, `label`, `color`, `position` |

## Inputs

| Component | Status | Notes |
| --- | --- | --- |
| input | ✅ | label inside, `placeholder`, `password`, `dense`; `@submit`, `@change`, `maxlength`, `autofocus` |
| field | ✅ | label, `hint`, `error` with `error-message` |
| checkbox | ✅ | every input takes `disable` |
| toggle | ✅ | |
| radio | ✅ | |
| number-input | ✅ | `step`, `min`, `max`; up and down keys |
| search | ✅ | clear button |
| rating | ✅ | 5 stars |
| textarea | ✅ | `v-model`, `rows`; Enter adds a line, Ctrl+Enter submits |
| select, select-option | ✅ | `display` for what the closed field shows |
| autocomplete | ✅ | your store filters: `@change` fills a list of `<select-option>`s; `:empty` hides it |
| slider | ✅ | `min`, `max`, `step`, `label`; arrows, Page Up / Down, Home, End |
| range | ✅ | `v-model:lo` and `v-model:hi` (two fields), `min`, `max`, `step` |
| date | ✅ | a calendar; the value is `"2026-03-09"`; weeks start on Monday |
| time | ✅ | the value is `"14:30"`; `step` for the minutes |
| color-picker | ✅ | the value is a `ruvi::Color`: hue, saturation and brightness sliders, hex, swatches |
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
| table from data | ✅ | `<tr v-for>`; `<th>` is a header that sorts: `sorted`, `descending`, `@click` |
| tree-item | ✅ | a row per open node, from one list: `level`, `open`, `leaf`, `selected`; sends `toggled` |
| virtual-scroll | ✅ | `virtual` on a `v-for` of fixed-height rows inside a `<scroll>` |
| circular-progress | ✅ | `value` 0 to 1, `size`, `thickness`, `indeterminate`; holds a label |

## Display

| Component | Status | Notes |
| --- | --- | --- |
| avatar | ✅ | initials from `label`, or `text`; `size`, `square` |
| badge | ✅ | `outline` |
| chip | ✅ | `selected`, `outline`, `dense`, `removable` (sends `remove`) |
| kbd | ✅ | |
| empty-state | ✅ | |
| skeleton | ✅ | `kind` text, rect or circle; fades in and out unless `still` |
| icon | ✅ | `name`, `class="text-lg text-primary"` for size and color |
| img | ✅ | `src`/`:src`, `fit`, `alt` |
| spinner | ✅ | `size`, `thickness`, `color` |

## Navigation

| Component | Status | Notes |
| --- | --- | --- |
| tabs, tab, tab-panel | ✅ | each takes the same `v-model` |
| breadcrumbs, breadcrumb | ✅ | `last` |
| pagination | ✅ | ‹ Page 3 of 10 › |
| steps, step | ✅ | `last` |
| menu, menu-item | ✅ | under a `<box>` parent, `above`; a click on an item closes it |
| context-menu | ✅ | opens at the pointer, from `@contextmenu` |

## Feedback

| Component | Status | Notes |
| --- | --- | --- |
| banner | ✅ | `color`, `dense`, `#action` |
| dialog | ✅ | `v-model`, `persistent`, `position`, `width` |
| confirm | ✅ | `title`, `message`, `ok`, `cancel`, `color`; sends `ok` |
| notify (toast) | ✅ | the page stays usable; `v-model`, `message`, `caption`, `color`, `position`; closes after `timeout` seconds (5; 0 for never) |
| tooltip | ✅ | `text`, `above`; inside a `<box>` |
| popover | ✅ | under a `<box>` parent, `above`, `width`; clicks inside leave it open |
| inner-loading | 🟡 | one element drawn over another in the page |

## Next

- Gradients that run sideways, for a palette to drag in.
- **splitter:** panes above each other.
- **inner-loading:** an element drawn over its sibling.
- **file picker:** the system's dialog, which needs a new dependency.
- A `<scroll>` inside `v-for`.
