# Reference

Every element, attribute, event and key. The [guide](guide.md) explains how they fit together.


## Elements

| Element | Meaning |
| --- | --- |
| `<col>` | Stacks children top to bottom. |
| `<row>` | Stacks children left to right. Children without a width share the space left over. With `wrap="true"`, children move to a new line when they no longer fit at their `min-width`. |
| `<box>` | A column that draws itself: background, border, corner radius, shadow. A `row` or `col` also draws itself if it has `bg`, `shadow`, `border` or `id`. |
| `<text>` | Text, with `{{ expr }}` for values. It wraps when it doesn't fit, unless `whitespace-nowrap` or `truncate`; `font-mono` and `highlight="path::to::fn"` are for code; `text-center` centers the lines then. |
| `<icon name="search">` | An icon from the built-in set (Font Awesome 4.7, plus Material names), or one of your own from `<icons>`. |
| `<img src="...">` | A PNG, JPEG or WebP picture, or the first frame of a GIF. `alt` says what it shows; `alt=""` that it is only there for its looks. `preload` reads it before it is shown. |
| `<line x1 y1 x2 y2 stroke="2 $accent">` | A line between two points of what it is in, taking no room. `curve` makes it leave and arrive level, for joining boxes. The ends are pixels or percentages, and can follow state: `:x1="p.x + '%'"`; so can the stroke: `:stroke="'2 ' + p.color"`. |
| `<scroll>` | A column with a `height`, or a `max-height`, whose content scrolls. It can hold other `<scroll>`s. `sideways`: it scrolls left and right instead, with room for its bar below while it does. |
| `<overlay>` | Content on top of the page: dialogs, drawers, menus, tooltips. Never wider than the window; `position="anchor"` opens above its parent when there is no room below, and `position="caret"` does the same at the caret of the field being typed in. [More](#overlays). |
| `<slot/>`, `<slot name="footer"/>` | In a component: the children it was given, or those given in `<template #footer>`. What is inside the `<slot>` shows when nothing was given. |
| `<template #footer>` | Directly in a component: what goes in its slot `footer`. The same as `<template v-slot:footer>`. |
| `<my-component>` | A component, with its props as attributes and its events as `@event`. |

Every element also takes `v-if`, `v-else-if`, `v-else` and `v-for`, and with `v-for` a `:key`: a member of the item that no other item has, so that a component's own state follows its item. All but `<line>` take [`role` and `aria-…`](#screen-readers).

## Components

| In a component's `<rscript>` | Means |
| --- | --- |
| `#[derive(ruvi::Props)] struct Props { ... }` | Its props, one per field. `String` is text, `f32` and other numbers a number, `bool` a flag (default `false`), `ruvi::Color` a color or token, `Todo` or `Vec<Todo>` a list's item or a list. `Option<String>` need not be given: test it with `note.is_some()` or `note.is_none()`. |
| `#[ruvi(default = "...")]` on a prop | Its default; without one (and not a `bool`), the prop must be given. A prop that the component changes and that isn't given is its own state. |
| `#[ruvi(each = "my-tab.name")]` on a `String` prop | What the attribute `name` is of each `<my-tab>` right in it, a line for each. The component finds it itself. |
| `#[ruvi(from = "btn-group")]` on a prop | When it isn't given, it takes the value of the same prop of the nearest `<btn-group>` around it. Several names, `from = "list table"`: the nearest of any of them. |
| `#[ruvi(start)]` on a prop | For one that the component changes. `page="3"` is then where it begins, and the component changes it by itself. Without it, a fixed value for such a prop is an error, since nothing would take the change. |
| `$slots.footer`, `$slots['top-bar']` | Whether that slot was given; `$slots.default` for the children. Known when the app is built: what a `v-if="$slots.footer"` leaves out costs nothing. |
| `<slot name="row" :item="it" :index="i">` | A slot with values, for the use to take: `<template #row="{ item, index }">`. |
| `$emit('change')` | In a component whose root is a `v-model` box: runs the use's `@change`, for text that a button changed. |
| `#[derive(ruvi::Emits)] enum Emits { ... }` | Its events, one per variant: `ValueChanged` is `@value-changed`, sent with `$emit('value-changed')`. `Picked(i32)` carries a value: `$emit('picked', id)`, read as `$event` in the handler. `Moved(i32, i32)` carries several, `$event.0` and `$event.1`; `Opened(Todo)` an item, `$event.name`. |
| `Change`, `Submit` in `Emits` | Events of its own with these names, when its root isn't a `v-model` box. |
| `import { a, b } from "...";` | At the top: components from `ruvi:kit`, a folder or a `.rui` file. `import "...";` takes a whole `.rui` file, or a store in a `.rs` file. Paths are relative, or start at the project's `ui/` folder: `@/components/card.rui`. |

| Where it is used | Means |
| --- | --- |
| `:open="page.open"` | Gives a prop its value. The component can't change it. |
| `v-model="page.on"`, `v-model:open="page.open"` | Also lets the component change the field: a store's, or a `v-for` item's. |
| `@update:open="page.asked($event)"` | Runs when the component changes `open`, with the new value. |
| `color="primary"` | For a `ruvi::Color` prop: a token by its name, or `#hex`, `$token`. |
| `class`, `:class` | Go on its root and win over the root's own: `<btn class="w-40"/>`. `:class` adds to the root's `:class`. |
| `:note="note"` | With a `note` that is an optional prop of the component around, and not given: not given here either. |
| `v-model.trim="page.name"` | For text: without the spaces around it once the field is left or submitted. |
| `#[derive(ruvi::Store)] struct ...` | Its own state, used by bare name; a copy per use, and per `v-for` row. |

The short forms, `props="label tone=$accent"` and `emits="confirmed"` on the `<template>` or `<component>`, mean the same; a component uses one form or the other.

## Layout attributes

These go on `row`, `col` and `box`, or in a `<class>`. Attributes on the element override its class.

| Attribute | Values |
| --- | --- |
| `width` | `fill` (default: the available width; flexible in a row), `fit` (as wide as the content, but no wider than there is room for if it can wrap), a number, `50%`, or bound: `:width="x"`, `:width="x + '%'"`. `:width="x \|\| fill"` is `fill` while `x` is 0, and `:width="max(x, fill)"` is never less than `x`: for what is in a `<scroll sideways>`. |
| `min-width`, `max-width` | Numbers. In a wrapping row, `min-width` is where the element wraps; it never pushes content past the window edge. |
| `height` | Default: the content height. Also a number, `:height="x"`, `fill`: a share of the parent's leftover height, and at least the content (a `<scroll>` takes just its share), or `screen`: as tall as the window. |
| `left`, `top` | Takes the element out of the flow and puts it there, from where the content of its parent starts: a number, `50%`, or bound. It takes no room, is as wide as its content unless it has a `width`, and covers what comes before it. A percentage of the height needs a parent with a `height`. As classes, `left-4` and `top-[30]`. |
| `right`, `bottom` | The same from the other sides. With `left` and `right` it is as wide as what is between them. |
| `position` | `absolute`: out of the flow, where it would have been. `sticky`, in a `<scroll>`: with `top` or `bottom`, it stays at that edge while what it is in scrolls by; with `left`, at the left of the `<scroll sideways>` around it. `top` and `left` may follow state. In a component, `:top="pinned && far"` gives it one only with the fixed prop `pinned`. `fixed`: its `left`, `top`, `right` and `bottom` are places in what the `<scroll>` around it shows, or the window. As classes, `absolute`, `sticky` and `fixed`. |
| `z` | 0 to 999, `z-10` as a class: over its siblings that have less, wherever they are written. |
| `translate-x`, `translate-y`, `scale` | Drawn that many pixels further, or bigger by that factor, with all in it. The layout stays as it is. Bound: `:translate-y="page.open ? 0 : 40"`. |
| `min-height` | Number. Content shorter than it is lined up in it by `justify` / `align`. |
| `max-height` | On a `<scroll>`: a number, or `screen`. |
| `overflow` | `hidden` cuts everything inside off at the rounded edge. |
| `child-radius` | The corner radius of its children, over their own: `*:rounded-none`. |
| `padding`, `margin` | 1–4 numbers, as in CSS. The padding can follow state: `:padding="n"`, or a text to pick, `:padding="small ? '4 8' : '12 16'"`; so can one side, `:padding-left="depth * 16"`. |
| `gap` | Space between children, or `gap-x` and `gap-y`. Bound: `:gap="small ? 4 : 12"`, but not around the rows of a `v-for`. |
| `justify` | Main axis: `start`, `center`, `end`, `between`, `around`, `evenly`. Can follow state by picking: `:justify="page.last ? 'end' : 'start'"`. |
| `align` | Cross axis: `start`, `center`, `end`, `stretch`, `baseline`. Can follow state like `justify`, but for `stretch`. |
| `wrap` | `true` on a `<row>`. |

For the grid, order, automatic margins and the rest, use [classes](layout-grid.md#all-classes).

## Style attributes

| Attribute | Values |
| --- | --- |
| `bg` | `#hex`, `$color`, `$gradient`, `linear(#a, #b)`, `transparent`, or bound: `:bg="on ? $accent : transparent"`. |
| `border` | `width color`, like `1 #334155` or `1 $line`, or bound: `:border="on ? '2 ' + color : 'none'"`. |
| `radius` | Corner radius. |
| `shadow` | `x y blur color`, `$shadow`, or `none`. Bound, it picks between those: `:shadow="on ? '0 4 12 #00000066' : 'none'"`. |
| `transition` | Milliseconds. State changes ease instead of jumping. |
| `opacity` | 0 to 1, or `opacity-50`: fades the box and all in it. Bound: `:opacity="on ? 1 : 0.5"`. |
| `arc` | 0 to 1: draws only that part of a ring as wide as the `border`, clockwise from the top. Bound: `:arc="job.done"`. |
| `arc-from`, `arc-back` | Where the `arc` starts, in turns from the top (`0.25` is the right), and that it goes on from there counterclockwise. |
| `animate` | `pulse` fades the box out and in; `spin` turns its `arc`. As classes, `animate-pulse` and `animate-spin`; `animate-none` stops one. `beat`, `stretch` and `ping` make the box itself smaller and bigger: for spinners. `timeout`, for a line in an `<overlay timeout>`, makes it as wide as there is time left. `animate-delay="200"` is so many milliseconds behind the others. Only what is on screen is redrawn, and `RUVI_REDUCED_MOTION=1` keeps it still. |
| `id` | snake_case. Clicks report it, Tab can focus it, and it generates a `BOX_<ID>` index. |
| `class` | Name of a `<class>`. |

## Interaction attributes

Any of these makes a box interactive:

| Attribute | Values |
| --- | --- |
| `hover-bg`, `press-bg` | Same values as `bg`. |
| `hover-border` | A color. |
| `hover-shadow` | Same values as `shadow`. |
| `hover-scale`, `press-scale` | Like `1.02` or `0.96`. The box's contents scale with it. |
| `hover-lift` | Pixels the box rises on hover. |
| `ripple` | A color, `true`, or `none`. As classes, `ripple`, `ripple-accent/20` and `ripple-none`. |
| `@click` | An action: `store.name`, or with what the method takes, `store.name(i, 'text', n + 1)`. See [Stores](state.md#stores-are-rust). |
| `@drag` | Runs while the pointer is pressed on the box: `$event.x` and `$event.y` are 0 to 1 across it, `$event.dx` and `$event.dy` are how many pixels it moved since the last time. `$event.start` is true when it begins and `$event.end` when it is let go; a handler without `$event.end` isn't run for that. `@drag.parent` measures across its parent instead, for a handle that moves in it. `$event.set` is true when a screen reader sets the value of a `role="slider"`; `$event.x` and `$event.y` are both how far that is from its smallest to its largest then. |
| `@keydown.<key>` | Runs when the key is pressed while this element, or one in it, has the focus: `@keydown.enter`, `@keydown.ctrl.s`. The page's outermost element also hears keys when nothing has the focus, so shortcuts go there. Keys are `a`-`z`, `0`-`9`, `left`, `right`, `up`, `down`, `home`, `end`, `page-up`, `page-down`, `enter`, `space`, `esc`, `delete`, `backspace`, `insert` and `tab`, after any of `ctrl.`, `alt.` and `shift.`. A text field keeps the keys it uses itself, unless the name ends in `.capture`: `@keydown.tab.capture`. A method that returns `false` lets the key through. |
| `cursor` | The pointer's shape over it: `cursor-grab` as a class. |
| `href` | A link that a click opens in the user's browser or mail program, after what `@click` does: `href="https://..."`, `:href="page.url"`. `http`, `https`, `mailto` and `tel` only. See [Links](helpers.md#links). |
| `to` | A page of the app that a click opens, after what `@click` does: `to="/orders"`, `:to="'/orders/' + o.id"`. See [routes](routes.md). |
| `@contextmenu` | Runs on a right click, like `@click`. |
| `@dblclick` | The second of two clicks within 400 ms, not on a button in it. The keyboard has no such thing, so offer the same in another way too. |
| `@click.repeat` | Like `@click`, and while it stays pressed it runs again and again: for a plus and a minus. |
| `@hold`, `@hold.800` | Pressed for 600 ms without moving, or as many as it says, 100 to 10000. There is no click then. |
| `@pan` | Dragged from anywhere in it. `$event.x` and `$event.y` are how many pixels from where it began, `$event.dx` and `$event.dy` since the last time, `$event.direction` is `'left'`, `'right'`, `'up'` or `'down'`. `$event.start` is true at the first and `$event.end` at the last; a handler without `$event.end` isn't run for that. |
| `@swipe` | Flicked: at least 24 pixels, and still moving when it is let go. `$event.direction`, and `$event.x` and `$event.y`, how far it went. |
| `@focus`, `@blur` | When the keyboard comes to it or to something in it, and when it leaves: to show something then, as `@mouseenter` does for the mouse. A click doesn't count. On a text field, see below. |
| `:disabled` | A condition: while it is true, the element takes no clicks, drags, keys or focus, and doesn't react to the pointer. |

`@pan` and `@swipe` can be for some ways only: `@pan.left`, `.right`, `.up`, `.down`, `.horizontal` and `.vertical`. `@pan.down.edge` begins only once what the element is in can't be scrolled further that way. More about them in [Gestures](input.md#gestures).

These go on a box with `v-model`, a text field:

| Attribute | Values |
| --- | --- |
| `@submit`, `@change` | On Enter, and after each edit that changes the text. |
| `@focus`, `@blur` | When the keyboard comes to it, and when it leaves. `@blur` runs before what the click elsewhere does. |
| `readonly` | Its text can be selected and copied, not changed. Can follow state: `:readonly="page.locked"`. |
| `accept="number"` | Takes only digits, a sign and a decimal mark (`.` or `,`), also when pasting. |
| `mask="##/##"` | What is typed goes in this form; see [Masks](components/input.md#masks) for the marks. Can follow state. The `<text>` inside that shows the value shows it in the mask. |
| `fill-mask="_"` | The character in the places that are empty; `_` without a value. It is only shown, not stored. |
| `reverse-fill-mask` | Fills the mask from the right, for an amount. |
| `unmasked-value` | The store gets only what was typed, without what the mask adds. |
| `maxlength` | The most characters it takes; `0` is no limit. |
| `debounce="300"` | `@change` waits that many milliseconds after the last edit. Enter, and leaving the field, end the wait. The text itself is always up to date. |

A button inside such a box leaves it the keyboard if it had it.

These are for [forms](components/form.md):

| Attribute | Values |
| --- | --- |
| `rules` | On a kit field: what has to be true of it, `:rules="[required, min_length(3), page.free]"`. What isn't shows as its error. |
| `rules="$rules"` | In a component of your own: the `rules` that it was given, for the field in it. |
| `lazy-rules` | They are looked at once the field was left; `ondemand`, only when the form is submitted or validated. |
| `type` | On a `<btn>` in a `<form>`, `submit` or `reset`: what a click does there, after its `@click`. On a box of your own, too. |
| `form` | Makes an element a form; the kit's `<form>` is one. It takes `greedy`, `autofocus`, `no-error-focus`, `no-reset-focus`, `@submit`, `@reset`, `@validation-success` and `@validation-error`. |

`ruvi::submit("id")`, `validate`, `reset` and `reset_validation` do it from a store.

In an action, `condition && statement` runs the statement only while the condition holds: `@click="!page.busy && page.save"`. In a `@keydown`, a key that none of its conditions holds for goes on to what is around the element.

An interactive box with an `id` or `@click` is clickable. It shows a pointer cursor and is reachable with Tab. It has no effects but those you give it, and they change at once unless it has a `transition`.

### Where things are

| Attribute | Values |
| --- | --- |
| `@scroll` | On a `<scroll>`, or on something in one: when it scrolls, when it first shows, and when its size or its content's changes. `$event.x`, `$event.y`: how far it is scrolled. `$event.dx`, `$event.dy`: since the last time. `$event.size`: how much of it shows. `$event.max`: how far it can go. `$event.down`: true on the way to the end. `$event.turn`: where it last turned round. `$event.at`: how far this element is below the top of what shows. |
| `@resize` | When it gets its size, and when that changes: `$event.w` and `$event.h`. |
| `@visible` | When it comes into view (`$event` is true) and when it leaves it, by scrolling or otherwise. In a `v-for` too, `virtual` or not. |
| `@wheel` | When the wheel turns over it, or two fingers move there: `$event.x` and `$event.y`, in pixels. `$event.focus` is true while it, or something in it, has the keyboard. Nothing scrolls then, unless a list in it can. As with a key, what none of its conditions holds for goes on: `@wheel="page.zooming && page.zoom($event.y)"`. |
| `@drop-files` | When files are dropped on it. `$event` is their paths, one in each line. [More](input.md#dropped-files) |
| `@drag-files` | When files are held over the window (`$event` is true), and when they aren't any more. |
| `@mouseenter`, `@mouseleave` | When the pointer comes onto it, or something in it, and when it leaves. Not for a finger. |
| `@timer` with `timer="5"` | After so many seconds, and again after as many, as long as it can be seen. `timer` can follow state, 0 stops it, and it starts over when it changes or when `timer-key`, a text, does. `$event.passed` is how long it really was. `$event.still` is true for people who want less motion, and in a window with `no-animation`: don't move anything by yourself then. |
| `@loading` | When code called something of `ruvi::loading` or `ruvi::loading_bar`, for a [cover](components/loading.md) of your own. |

They run after the layout, before it is drawn, so what they change shows in the same frame. A handler that changes the size it is told about is told again, a few times a frame at most. Nothing is worked out for elements without them.

From a store, `ruvi::scroll_to("list", y)` scrolls the `<scroll id="list">` to a place, 0 to `f32::MAX` for its end, and `ruvi::scroll_around(y)` the one that the clicked element is in.

### Turning effects off

| Attribute | Turns off |
| --- | --- |
| `no-ripple` | Click ripples. |
| `no-animation` | Everything that eases or moves: ripples, transitions, press and hover movement, `animate`. Colors still change on hover and press. |

They go on an element, a component or the window's `<template>`, and count for everything inside. `no-ripple="false"` turns ripples back on in a part. On the window they can follow state, like `:no-animation="settings.calm"`; there `no-animation` also stops smooth scrolling.

## Overlays

`<overlay>` holds one element and takes:

| Attribute | Values |
| --- | --- |
| `v-if` | While it is open. It is also closed while an element around it is hidden. |
| `position` | `center`, `top`, `bottom`, `left`, `right`, `top-left`, `top-right`, `bottom-left`, `bottom-right`; `anchor` or `anchor-top` for under or above its parent, `anchor-left` or `anchor-right` for beside it, each on the other side when there is no room; `pointer` for where the right click was. |
| `align` | At an `anchor`: `start` (default), `center` or `end`, the side that is in line with its parent's. Can follow state. |
| `offset` | At an `anchor`: pixels between it and its parent. Default 6. |
| `fit` | At an `anchor`: at least as wide as its parent. |
| `@close` | Runs on Esc or a click outside it. |
| `persistent`, `no-esc-dismiss`, `no-backdrop-dismiss` | Esc and a click outside, only Esc, or only a click outside don't run `@close`. They can follow state: `:persistent="page.busy"`. |
| `backdrop-submits` | A click outside submits the `<form>` in it, instead of running `@close`. If something in it is wrong it stays open. Can follow state. |
| `auto-close` | A menu: a click inside closes it too, and the up and down keys move in it. |
| `submenu="open"` | The menu of an item in another menu, its parent, at `anchor-right`. It takes the place of `v-if` and `@close`: `open` is a `bool` that is true while it is open. It opens when the pointer rests on the item, on a click and with the right arrow, and the menus around it stay in use. |
| `passive` | A toast: the page under it stays usable. |
| `timeout` | Runs `@close` after this many seconds, or never for 0. It starts again when the pointer leaves it, and when the number changes: `:timeout="page.busy ? 0 : 5"`. |
| `restart` | `:restart="page.saves"`: the `timeout` starts again when this number changes. |
| `swipe` | A finger moves one at a side of the window (`position="left"`, `"right"`, `"top"`, `"bottom"`) out of it, and that runs `@close`. The mouse does so with one at the top or the bottom. Can follow state: `:swipe="!page.busy"`. |
| `swipe-open` | And a finger from the left or the right edge pulls it in. That sets to true what `@close` sets to false. |
| `pinned` | A `hover` one shows while this holds, also without the pointer. |
| `@open`, `@closed` | Run once it is open, and once it isn't any more, whatever did that. `@close` is what closes it. |
| `hover` | A tooltip: shown while the pointer or the keyboard is on its parent, and for a while after a long press with a finger. A click, Escape, typing and scrolling take it away. |
| `delay`, `hide-delay` | With `hover`: how many milliseconds it waits before it shows, and before it goes. |
| `backdrop` | A color. |

One that closes gives the focus back to what had it before; a dialog opened from a menu item, to where the menu was opened. `autofocus` on a field in one takes the keyboard each time it opens, also in the rows of a `v-for`. `passive` ones with `@close` at the same place go beside each other, and a drawer at the left or right leaves at least 48 pixels of the window free.

In the rows of a `v-for`, one row's is open at a time: the first whose `v-if` holds. A tooltip there doesn't name its control for screen readers, so give that an `aria-label`. An anchored one can't be in a `<scroll>` that is itself in the row, and a list in one can't be `virtual`.

## Screen readers

What an element is and says is worked out from the page: a box with `@click` is a button named by the text in it, or else by its tooltip; a `v-model` box is a text field; a `v-for` is a list; an `<overlay>` is a dialog named by its first text, and a `passive` one is read out when it opens. These attributes say more, or something else:

| Attribute | Values |
| --- | --- |
| `role` | What it is: `button`, `link`, `checkbox`, `switch`, `radio`, `radiogroup`, `tab`, `tablist`, `tabpanel`, `menu`, `menuitem`, `combobox`, `listbox`, `option`, `slider`, `progressbar`, `dialog`, `alertdialog`, `alert`, `status`, `tooltip`, `heading`, `img`, `list`, `listitem`, `tree`, `treeitem`, `table` and its parts, `form`. |
| `aria-label` | Its name, over the text in it. |
| `aria-checked`, `aria-selected`, `aria-expanded` | True or false, usually bound: `:aria-checked="on"`. |
| `aria-valuenow`, `aria-valuemin`, `aria-valuemax` | The numbers of a slider or a progress bar. |
| `aria-description` | More about it, read after its name: a hint, or what is wrong. |
| `aria-invalid` | What is entered in it is wrong. |
| `aria-readonly` | It can't be changed; a `readonly` text field says so by itself. |
| `aria-hidden` | It and what is in it are left out. |

[For everyone](accessibility.md#screen-readers) has an example.

## Lists in expressions

| | |
| --- | --- |
| `page.todos.len` | How many items. |
| `count(page.todos, 'done')` | For how many of them a bool field is true. |
| `find(page.people, 'id', page.picked, 'name')` | The `name` of the first whose `id` is that; empty if there is none. |
| `each(page.people, 'name')` | The names of all, each on a line of its own: for `line(text, 0)` and `lines(text)`. |
| `join(page.people, 'invited', 'name')` | The names of those that are invited, with commas. Without `'invited'`, of all. |
| `sum(page.items, 'price')` | A number field of all of them, added up. |
| `cell(row, column.name)` | In a `v-for`, the field of the row with that name, as text; empty if it has none. The name can follow state, so a table can have its columns in the store. |

In a component that takes any list, `pub options: Vec<_>`, a prop can name a field: `o[option_label]` is the field of `o` that `option_label` says. `o.caption ?? ''` is `''` if the items have no `caption`. Both are settled when the app is built, so the name can't follow state.

### Rows in another order

`v-by` shows the rows of one list in the order of another, a `Vec<usize>` with their places in it. Rows that aren't in it aren't shown. Nothing is copied, and the list stays as it is:

```html
<row v-for="(p, i) in page.people" v-by="v in page.order"><text>{{ p.name }}</text></row>
```

`i` is the place in `page.people`, not on the screen. `virtual` goes with it.

### Work that follows state

`v-watch` runs an action at the start, and again whenever something it reads has changed, before that is shown. It is for components with a store of their own that work something out from their props:

```html
<col v-watch="own.arrange(rows, fields(rows), filter)">
```

It is the only place where a method can take whole lists, as `&[Todo]`, or as `&[T]` for any list. `fields(rows)` is a function that reads a field of a row by its name, `slots(rows)` how many of its rows can be on screen without `virtual`. The method can't take a list of its own store; it has that as `self`. `<data-table>` is made with both.

## Text

`<text>` takes:

- `size`
- `color`: `#hex`, `$color`, or bound: `:color="..."`
- `weight`: `normal`, `medium`, `semibold`, `bold`, or 100–900
- `id` and `class`

A weight the font doesn't have falls back to the nearest one it does, as in CSS. Colors are sRGB: `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.

## Theme

In a `<style>`; [Your look](theming.md) explains them.

| | |
| --- | --- |
| `<color name value light>` | A color token, `$name`. `value` in dark mode, and in light mode too without `light`. Both can be `#hex`, another token, `$token/20` or `light-dark()`. |
| `<theme mode>` | `dark` (the default), `light`, or `auto`: the system's. Once in an app. |
| `<font name src>` | A `.ttf` or `.otf` file for `sans` (all text), `mono` (`font-mono`) or a name of yours (`title`: `font-title`), put in the binary. One per weight. |
| `<icons src prefix>` | A folder: each `.svg` in it is an `<icon>` with the file's name, after `prefix` if there is one. Only those you use are put in the binary. One with a built-in icon's name [replaces it](theming.md#icons-of-your-own). |
| `<defaults for="notify" position="top">` | Props of every `<notify>` that doesn't give them. |
| `<defaults for="words" cancel="Abbrechen">` | [What the kit says](theming.md#the-kits-words) by itself. |

| Where a color goes | |
| --- | --- |
| `$token/20` | With 20% of its opacity. |
| `light-dark(a, b)` | `a` in light mode, `b` in dark mode. |
| `dark:bg-line`, `light:text-faint` | A utility for one mode, for colors: background, text, border, shadow, ripple; before or after `hover:` and `press:`. It wins over the same utility without a mode. |
| `is_dark()` | In an expression: whether the app is dark now. |
| `word('cancel')`, `part('a\|b', 1)` | A word of the kit, and a part of a list. |

| `ruvi::theme` | |
| --- | --- |
| `set(Mode::Auto)`, `mode()`, `is_dark()` | The mode: `Dark`, `Light` or `Auto`. |
| `set_color("primary", color)?` | Another value for a token, in both modes. |
| `reset_color("primary")?`, `reset_colors()` | The value of the `<style>` again. |
| `color("primary")` | What a token is now. |
| `ruvi::color::contrast(a, b)` | How well one can be read on the other, 1 to 21. |

## Generated API

| From | You get |
| --- | --- |
| the main `<template>` | `ui::WINDOW` and `ui::UiState::new()` |
| a store `Notes` | a `pub notes: Notes` field on `UiState` |
| a `Vec` field `all` | `Notes::ALL_MAX` |
| `<color>` tokens | `ui::colors::NAME`, as `[f32; 4]`: the token, which follows the theme wherever it is shown |
| an `id` | `ui::BOX_ID` / `ui::TEXT_ID` (outside lists) |
| `v-model` fields | `ui.focus(Some("notes.title"))`, `ui.focused_input()` |
| a store that is a field of `Notes` | `ui.notes.<field>` |
| a component with its own state | a field per use: `ui.confirm_button_1`, a `Vec` when it is in a `v-for` |

## Events

| Event | Meaning |
| --- | --- |
| `Event::Start` | The window opened, before the first frame. Load data here, and start a timer with `control.set_tick(Some(duration))`. |
| `Event::Tick` | The timer fired. |
| `Event::Click { x, y, target, item }` | A press and release on the same element, or Enter / Space on the focused element. `target` is the `id` of the topmost box with an id; `item` is its row index when it is inside a list. |
| `Event::Hover { target, item }` | The cursor moved onto a different box with an id. |
| `Event::Key { key, text, modifiers }` | A key the runtime didn't use for focus or scrolling. |
| `Event::Resize { width, height }` | The window was resized. |
| `Event::Close` | The user is closing the window. It closes after this, unless you call `control.stay_open()`. Not sent when the app closes it itself, with `control.close()` or `ruvi::close()`, or ends, with `control.exit()` or `ruvi::exit()`. |

With `ruvi::launch`, each of these calls the `App` method of the same name. `view` is called after `start`, `tick`, `click`, `key` and `close`; `@click` actions run before `click`.

## Keyboard

| Key | Action |
| --- | --- |
| Tab / Shift+Tab | Move focus. The focus ring appears only when you use the keyboard. |
| Enter / Space | Activate the focused element. |
| Esc | Hide the focus ring. Once it is hidden, Esc goes to your app. |
| Arrows, Home / End, Ctrl+A/C/X/V | Move the caret and edit, in a text field. |
| Up / Down | Move in an open menu or list of choices; there, Home and End go to the first and last item, and typing goes to the item that starts with the letters. In the kit, arrows also change a focused slider, range, number or rating. |
| Page Up / Page Down / Home / End | Scroll the area the focus is in, else the page. |
