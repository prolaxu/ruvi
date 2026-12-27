// The .rui schema, for completion and hover. Keep in step with
// crates/ruvi-build/src/parse.rs (ruvi check reports the real errors).
//
// A file is a list of sections, as in a Vue single-file component:
// <import>, <rscript> (Rust), <style>, <component> and <template>.
'use strict';

const values = {
  bool: ['true', 'false'],
  align: ['start', 'center', 'end', 'stretch', 'baseline'],
  justify: ['start', 'center', 'end', 'between', 'around', 'evenly'],
  width: ['fill', 'fit'],
  height: ['fill', 'screen'],
  weight: ['normal', 'medium', 'semibold', 'bold', '100', '200', '300', '400', '500', '600', '700', '800', '900'],
  shadow: ['none'],
  ripple: ['true', 'none'],
};

// kind: what a value refers to, for `$token` completion and ranking.
// color: colors; fill: colors, gradients, linear(); shadow: shadow tokens;
// number / size: numbers (size also `50%`).
const layout = {
  width: { doc: '`fill` (default; flexible in a row), `fit` (content width), a number or `50%`. Bound: `:width="store.pct + \'%\'"`.', values: values.width, kind: 'size' },
  height: { doc: 'Default: content height. A number, or `fill`: a share of the parent\'s leftover height.', values: values.height, kind: 'size' },
  'min-width': { doc: 'Smallest width. In a wrapping row, where the element wraps.', kind: 'number' },
  'max-width': { doc: 'Largest width.', kind: 'number' },
  'min-height': { doc: 'Smallest height.', kind: 'number' },
  left: { doc: 'Places the element freely, this far from where the content of its parent starts: pixels, `50%`, or bound. It takes no room.', kind: 'text' },
  top: { doc: 'Places the element freely, this far down from where the content of its parent starts: pixels, `50%`, or bound. It takes no room.', kind: 'text' },
  right: { doc: 'Like `left`, from the right side of its parent.', kind: 'text' },
  bottom: { doc: 'Like `top`, from the bottom of its parent.', kind: 'text' },
  z: { doc: 'What it is drawn over: `z="10"` is over what has less, in the same element. 0 to 999; as a class, `z-10`.', kind: 'number' },
  'translate-x': { doc: 'Moves it sideways without a change to the layout. Bound: `:translate-x="page.open ? 0 : -200"`.', kind: 'number' },
  'translate-y': { doc: 'Moves it down without a change to the layout. Bound: `:translate-y="page.open ? 0 : 40"`.', kind: 'number' },
  'max-height': { doc: 'On a `<scroll>`: as tall as its content up to this, a number or `screen`.', kind: 'text' },
  overflow: { doc: '`hidden` cuts what is inside off at the rounded edge.', kind: 'enum', values: ['hidden', 'visible'] },
  'child-radius': { doc: 'Corner radius of its children, over their own (`*:rounded-none`).', kind: 'number' },
  padding: { doc: '1–4 numbers, as in CSS: `16`, `8 16`, `8 16 12`, `8 16 12 4`. Bound: a number, or a text to pick, `:padding="small ? \'4 8\' : \'12 16\'"`.', kind: 'edges' },
  margin: { doc: '1–4 numbers, as in CSS.', kind: 'edges' },
  gap: { doc: 'Space between children. Bound: `:gap="small ? 4 : 12"`.', kind: 'number' },
  align: { doc: 'Cross axis: `start`, `center`, `end`.', values: values.align },
  justify: { doc: 'Main axis: `start`, `center`, `end`, `between`.', values: values.justify },
  wrap: { doc: 'On a `<row>`: move children to a new line when they no longer fit at their `min-width`.', values: values.bool },
};

const style = {
  bg: { doc: 'Background: `#hex`, `$color`, `$gradient`, `linear(#a, #b)` or `transparent`. Bound: `:bg="on ? $accent : transparent"`.', kind: 'fill' },
  border: { doc: '`width color`, like `1 #334155` or `1 $line`; or `none`.', kind: 'border' },
  radius: { doc: 'Corner radius.', kind: 'number' },
  shadow: { doc: '`x y blur color`, `$shadow` or `none`. Bound, it picks between those: `:shadow="on ? \'$lift\' : \'none\'"`.', values: values.shadow, kind: 'shadow' },
  opacity: { doc: 'How solid the box and all in it are, 0 to 1. Bound: `:opacity="on ? 1 : 0.5"`.', kind: 'number' },
  arc: { doc: 'Draws only this part of a ring as wide as the `border`: 0 to 1, clockwise from the top. Bound: `:arc="job.done"`.', kind: 'number' },
  'arc-from': { doc: 'Where the `arc` starts, in turns from the top: `0.25` is the right.', kind: 'number' },
  'arc-back': { doc: 'The `arc` goes counterclockwise.', bare: true },
  animate: { doc: '`pulse` fades it out and in, `spin` turns its `arc`. `beat`, `stretch` and `ping` make the box itself smaller and bigger. `timeout` makes it as wide as there is time left in an `<overlay timeout>`.', values: ['spin', 'pulse', 'beat', 'stretch', 'ping', 'timeout', 'none'] },
  'animate-delay': { doc: 'With `animate`: so many milliseconds behind the others.' },
  transition: { doc: 'Milliseconds. Bound colors ease instead of jumping.', kind: 'number' },
};

const interaction = {
  'hover-bg': { doc: 'Background while hovered. Same values as `bg`.', kind: 'fill' },
  'press-bg': { doc: 'Background while pressed.', kind: 'fill' },
  'hover-border': { doc: 'Border color while hovered.', kind: 'color' },
  'hover-shadow': { doc: 'Shadow while hovered.', values: values.shadow, kind: 'shadow' },
  'hover-scale': { doc: 'Scale while hovered, like `1.02`. Children scale too.', kind: 'number' },
  'press-scale': { doc: 'Scale while pressed, like `0.96`.', kind: 'number' },
  'hover-lift': { doc: 'Pixels the element rises while hovered.', kind: 'number' },
  ripple: { doc: 'Click ripple: a color, `true` or `none`.', values: values.ripple, kind: 'color' },
};

const textStyle = {
  size: { doc: 'Font size in pixels (default 16).', kind: 'number' },
  color: { doc: 'Text color: `#hex` or `$color`. Bound: `:color="..."`.', kind: 'color' },
  weight: { doc: '`normal`, `medium`, `semibold`, `bold` or 100–900.', values: values.weight },
};

/** Directives, as in Vue. Their values are expressions. */
const directives = {
  'v-if': { doc: 'Shows the element only while the expression is true, like `v-if="notes.all.len > 0"`. Hidden elements take no space.', kind: 'bool', expr: true },
  'v-else-if': { doc: 'Right after a `v-if` (or `v-else-if`): shows when the ones before are false and this is true.', kind: 'bool', expr: true },
  'v-else': { doc: 'Right after a `v-if` / `v-else-if`: shows when all of them are false. Takes no value.', bare: true },
  'v-show': { doc: 'Like `v-if`.', kind: 'bool', expr: true },
  'v-for': { doc: 'Repeats the element for each item of a store\'s list: `v-for="note in notes.all"` or `v-for="(note, i) in notes.all"`. Inside, `note.field` reads the item and `i` is its index. `v-for="n in 5"` counts from 1.', kind: 'for' },
  'v-by': { doc: 'With `v-for`: shows the rows in the order of another list, a `Vec<usize>` with their places: `v-for="p in page.people" v-by="v in page.order"`. Rows that aren\'t in it aren\'t shown.', kind: 'for' },
  'v-watch': { doc: 'An action that runs at the start and whenever something it reads has changed, before that is shown: `v-watch="own.arrange(rows, fields(rows), filter)"`. Its methods can take whole lists.', kind: 'action' },
  key: { doc: 'With `v-for`: what no other item has, `:key="note.id"`. A component\'s own state then follows its item when the list changes.', expr: true },
  virtual: { doc: 'With `v-for`: lays out only the rows on screen, so a list of any length costs the same. Rows with a fixed height (`h-10`) cost the least; without one, each is as tall as what is in it. Put the list in a `<scroll>`. Takes no value.', bare: true },
};

const ROLES = [
  'button', 'link', 'checkbox', 'switch', 'radio', 'radiogroup', 'tab', 'tablist', 'tabpanel',
  'menu', 'menuitem', 'combobox', 'listbox', 'option', 'slider', 'progressbar', 'dialog',
  'alertdialog', 'alert', 'status', 'tooltip', 'heading', 'img', 'list', 'listitem', 'tree',
  'treeitem', 'table', 'row', 'cell', 'columnheader', 'group', 'toolbar', 'navigation', 'search',
  'form',
];

/** For screen readers. What isn't said is worked out from the page. */
const aria = {
  role: { doc: 'What it is, for a screen reader, when it isn\'t what it looks like to ruvi: `role="switch"`.', values: ROLES },
  'aria-label': { doc: 'Its name for a screen reader, over the text in it: for a button with only an icon.' },
  'aria-checked': { doc: 'Whether it is on: `:aria-checked="on"`.', kind: 'bool' },
  'aria-selected': { doc: 'Whether it is the chosen one: `:aria-selected="tab == 1"`.', kind: 'bool' },
  'aria-expanded': { doc: 'Whether what it opens is open.', kind: 'bool' },
  'aria-hidden': { doc: 'Leaves it and what is in it out for a screen reader.', kind: 'bool' },
  'aria-description': { doc: 'More about it, read after its name: a hint, or what is wrong.' },
  'aria-invalid': { doc: 'Whether what is entered in it is wrong.', kind: 'bool' },
  'aria-readonly': { doc: 'It can\'t be changed. A `readonly` text box says so by itself.', kind: 'bool' },
  'aria-valuenow': { doc: 'The number a slider or progress bar is at.', kind: 'number' },
  'aria-valuemin': { doc: 'The least it can be.', kind: 'number' },
  'aria-valuemax': { doc: 'The most it can be.', kind: 'number' },
};

const common = {
  id: { doc: 'snake_case name. Clicks report it, Tab can focus it, and it generates a `BOX_<ID>` constant.', kind: 'id' },
  class: { doc: 'Named `<class>`es from a `<style>` and Tailwind-style utilities: `p-4 rounded-xl bg-surface hover:bg-surface-2 md:flex-row`. Bound: `:class="{ \'bg-accent\': on }"` (bg and text color).', kind: 'class' },
  ...directives,
  ...aria,
  'no-ripple': { doc: 'No click ripples on it and in it, components too. On the window, `:no-ripple` can follow state.', bare: true },
  'no-animation': { doc: 'Nothing on it and in it eases or moves, components too. On the window, `:no-animation` can follow state.', bare: true },
};

/** Events: `@name="store.action"`. */
const events = {
  '@click': { doc: 'Calls a store action when clicked: `@click="notes.save"`. Inside `v-for` an action may take the index: `@click="notes.open(i)"` for `pub fn open(&mut self, index: usize)`. An action may return a `Result`; errors go to the store\'s `on_error`.', kind: 'action' },
  '@submit': { doc: 'With `v-model`: the action to call on Enter.', kind: 'action' },
  '@change': { doc: 'With `v-model`: the action to call after each edit that changes the text.', kind: 'action' },
  to: { doc: 'A page of the app that a click opens, like `/orders`. Needs `import "ruvi:route";`.' },
  href: { doc: 'A link that a click opens in the user\'s browser or mail program: `http`, `https`, `mailto` or `tel`.' },
  disabled: { doc: 'While true, it takes no clicks, drags, keys or focus: `:disabled="saving"`.', bare: true },
  '@scroll': { doc: 'On a `<scroll>`, or in one: runs when it scrolls, at the start, and when its size changes. `$event.x` and `$event.y` are how far it is, `$event.max` how far it can go, `$event.size` how much of it shows, `$event.dx` and `$event.dy` what changed, `$event.down` whether it goes toward the end, `$event.turn` where it last turned round, `$event.at` how far the element is below the top of what shows.', kind: 'action' },
  '@resize': { doc: 'Runs when the element gets its size and when that changes: `$event.w` and `$event.h`.', kind: 'action' },
  '@visible': { doc: 'Runs when the element comes into view (`$event` is true) and when it leaves it: `@visible="$event && feed.more"`.', kind: 'action' },
  '@wheel': { doc: 'Runs when the wheel turns over the element: `$event.x` and `$event.y` in pixels, `$event.focus` while it has the keyboard. Nothing scrolls then. With conditions, `@wheel="$event.focus && page.turn($event.y)"`, the page scrolls while none holds.', kind: 'action' },
  ...Object.fromEntries(['', '.left', '.right', '.up', '.down', '.horizontal', '.vertical'].flatMap((way) => [
    [`@pan${way}`, { doc: 'Runs while the element is dragged by finger or mouse. `$event.x` and `$event.y` are the pixels from where it began, `$event.dx` and `$event.dy` since the last time, `$event.direction` is `left`, `right`, `up` or `down`, `$event.start` and `$event.end` are true at the first and the last. `@pan.horizontal` and the like take only that way, and leave the other to scrolling.', kind: 'action' }],
    [`@swipe${way}`, { doc: 'Runs when the element is flicked by finger or mouse. `$event.direction` is `left`, `right`, `up` or `down`, `$event.x` and `$event.y` how far it went. `@swipe.left` and the like take only that way.', kind: 'action' }],
  ])),
  ...Object.fromEntries(['left', 'right', 'up', 'down', 'horizontal', 'vertical'].map((way) => [
    `@pan.${way}.edge`, { doc: 'Like `@pan.' + way + '`, but only once what the element is in can\'t be scrolled further that way.', kind: 'action' },
  ])),
  '@hold': { doc: 'Runs when the element was pressed for 600 ms without moving; there is no click then. `@hold.800` says how long.', kind: 'action' },
  '@dblclick': { doc: 'Runs on the second of two quick clicks, not on a button inside. The keyboard has no such thing: offer another way too.', kind: 'action' },
  '@click.repeat': { doc: 'Like `@click`, and it runs again and again while the element stays pressed.', kind: 'action' },
  '@drop-files': { doc: 'Runs when files are dropped on the element. `$event` is their paths, one in each line: `@drop-files="album.add"` for `pub fn add(&mut self, files: String)`. `ruvi::Files::new().open_here()` in a `@click` in it hands over a chosen file the same way.', kind: 'action' },
  '@drag-files': { doc: 'Runs when files are held over the window (`$event` is true), and when they aren\'t any more: `@drag-files="album.over = $event"`.', kind: 'action' },
  '@mouseenter': { doc: 'Runs when the pointer comes onto the element, or something in it.', kind: 'action' },
  '@mouseleave': { doc: 'Runs when the pointer leaves the element.', kind: 'action' },
  '@timer': { doc: 'Runs after `timer` seconds, again and again, while the element can be seen: `@timer="page.next" timer="5"`. `$event.passed` is how long it was, `$event.still` is true for people who want less motion.', kind: 'action' },
  '@loading': { doc: 'Runs when code called something of `ruvi::loading` or `ruvi::loading_bar`.', kind: 'action' },
  timer: { doc: 'The seconds until `@timer` runs. 0 stops it. When it changes, it starts over: `:timer="page.playing ? 5 : 0"`.' },
  'timer-key': { doc: 'With `@timer`: when this text changes, the time starts over.' },
  '@contextmenu': { doc: 'Runs on a right click. Open a `<context-menu>` with it.', kind: 'action' },
  ...Object.fromEntries(['enter', 'esc', 'space', 'left', 'right', 'up', 'down', 'home', 'end', 'page-up', 'page-down', 'delete', 'tab', 'ctrl.s', 'enter.capture'].map((k) => [
    `@keydown.${k}`,
    { doc: 'Runs when the key is pressed while this element, or one in it, has the focus. Letters, digits and `ctrl.`, `alt.`, `shift.` work too: `@keydown.ctrl.s`. On the outermost element, also when nothing has the focus. With `.capture` it comes before a text box uses the key.', kind: 'action' },
  ])),
  '@drag.parent': { doc: 'Like `@drag`, but measured across the parent box: for a handle that moves in it.', kind: 'action' },
  '@drag': { doc: 'Runs while the pointer is pressed on the box and moves: `@drag="volume = $event.x * 100"`. `$event.x` and `$event.y` are 0 to 1 across the box; `$event.dx` and `$event.dy` are pixels since the last time; `$event.start` and `$event.end` say when it begins and ends; `$event.set`, that a screen reader sets it.', kind: 'action' },
};

const container = {
  ...common,
  ...layout,
  ...style,
  ...interaction,
  ...events,
  'v-model': {
    doc: 'Makes the box a text field that edits a `String` field of a store (`v-model="notes.title"`), or of a `v-for` item (`v-model="row.name"`): click to focus, type to edit, Tab to the next field, Esc to leave. `v-model.trim` drops the spaces around the text when it is left. Inside it, `focused` is true while it has the keyboard. `ruvi:kit` has a styled one: `<input v-model="..."/>`.',
    kind: 'model',
  },
  form: { doc: 'The element is a form: fields in it with `rules` are checked together before `@submit` runs. `<form>` of `ruvi:kit` is one. Takes no value.', bare: true },
  greedy: { doc: 'On a form: shows what is wrong with every field, not only the first.', bare: true },
  'no-error-focus': { doc: 'On a form: a field that is wrong doesn\'t get the keyboard.', bare: true },
  'no-reset-focus': { doc: 'On a form with `autofocus`: its first field doesn\'t get the keyboard after a reset.', bare: true },
  '@reset': { doc: 'On a form: runs when it is reset. Empty the fields here.', kind: 'action' },
  '@validation-success': { doc: 'On a form: all of it is right.', kind: 'action' },
  '@validation-error': { doc: 'On a form: something is wrong; `$event` is the first message.', kind: 'action' },
  type: { doc: 'In a form, what a click does after `@click`: `submit` or `reset`.', values: ['button', 'submit', 'reset'] },
  '@focus': { doc: 'Runs when the keyboard comes to it, or to something in it. A click doesn\'t count, unless it is a text field.', kind: 'action' },
  '@blur': { doc: 'Runs when the keyboard leaves it. On a text field, before what the click elsewhere does.', kind: 'action' },
  readonly: { doc: 'With `v-model`: its text can be selected and copied, not changed.', bare: true },
  accept: { doc: 'With `v-model`: `number` takes only digits, a sign and a decimal mark.', values: ['number'] },
  mask: { doc: 'With `v-model`: what is typed goes in this form: `#` a digit, `S` a letter, `N` either, `A`/`a` a capital or small letter, `X`/`x` the same or a digit. Or a name.', values: ['date', 'datetime', 'time', 'fulltime', 'phone', 'card'] },
  'fill-mask': { doc: 'With `mask`: the character shown where it is still empty; `_` without a value.' },
  'reverse-fill-mask': { doc: 'With `mask`: it fills from the right, for an amount.', bare: true },
  'unmasked-value': { doc: 'With `mask`: the store gets only what was typed, without what the mask adds.', bare: true },
  debounce: { doc: 'With `v-model`: `@change` waits this many milliseconds after the last edit.', kind: 'number' },
  maxlength: { doc: 'With `v-model`: the most characters it takes; 0 is no limit.', kind: 'number' },
  autofocus: { doc: 'With `v-model`: has the keyboard when the window opens. Takes no value.', bare: true },
  caret: { doc: 'With `v-model`: a store\'s `ruvi::Sel` field that follows the caret, and moves it when set: `caret="code.caret"`.' },
  multiline: { doc: 'With `v-model`: several lines that wrap. Enter adds a line, Ctrl+Enter runs `@submit`. Takes no value.', bare: true },
};

const LAYOUT = ['row', 'col', 'box', 'text', 'icon', 'img', 'line', 'scroll', 'overlay', 'route'];
const STYLES = ['color', 'gradient', 'shadow', 'class', 'theme', 'font', 'icons', 'defaults'];
const SECTIONS = ['import', 'rscript', 'style', 'component', 'template'];

const windowAttrs = {
  title: { doc: 'Window title.' },
  'app-id': { doc: 'What the desktop knows the app by: the name of its `.desktop` file, like `org.example.Notes`. Default: the crate\'s name.' },
  icon: { doc: 'A PNG, JPEG or WebP file next to this one: the window\'s icon on X11. Wayland takes the one in the `.desktop` file.' },
  width: { doc: 'Initial window width.', kind: 'number' },
  height: { doc: 'Initial window height.', kind: 'number' },
  'min-width': { doc: 'Smallest window width (default 320).', kind: 'number' },
  'min-height': { doc: 'Smallest window height (default 240).', kind: 'number' },
  bg: { doc: 'Window background color.', kind: 'color' },
  resizable: { doc: 'Default `true`.', values: values.bool },
  frameless: { doc: 'Without the system\'s title bar and frame. Put a `<window-bar>` at the top of the page.', bare: true },
  'no-ripple': { doc: 'No click ripples on it and in it, components too. On the window, `:no-ripple` can follow state.', bare: true },
  'no-animation': { doc: 'Nothing on it and in it eases or moves, components too. On the window, `:no-animation` can follow state.', bare: true },
  'focus-color': { doc: 'Color of the keyboard focus ring.', kind: 'color' },
  props: { doc: 'In an imported file: the file is a component named after it (`process-row.rui` → `<process-row>`) and these are its props: `label value tone=$accent`.' },
};

const elements = {
  template: {
    doc: 'The layout. In the app\'s main file it is the window (`title`, `width`, ...). In an imported file it is a component named after the file, with `props`.',
    attrs: windowAttrs,
    children: [...LAYOUT, 'slot'],
  },
  rscript: {
    doc: 'Rust: stores and their logic. Inline, or `<rscript src="store.rs"/>`.\n\n```rust\n#[derive(ruvi::Store)]\npub struct Notes {\n    pub query: String,\n    #[ruvi(max = 500)]\n    pub all: Vec<Row>,\n}\nimpl Notes {\n    pub fn searching(&self) -> bool { ... }   // getter\n    pub fn open(&mut self, index: usize) { ... }  // action\n}\n```\n\nThe store is named in snake_case (`notes`); `pub` fields and `&self` methods are readable in the template, `&mut self` methods are actions.',
    attrs: { src: { doc: 'A `.rs` file, relative to this one, instead of inline code.', kind: 'rsfile' } },
    children: [],
  },
  style: {
    doc: 'Design tokens (`<color>`, `<gradient>`, `<shadow>`, used as `$name`), reusable `<class>`es, and the app\'s `<theme>`, `<font>`s, `<icons>` and `<defaults>`.',
    attrs: {},
    children: STYLES,
  },
  import: {
    doc: 'Brings in another `.rui` file: its styles, stores and components. A file whose `<template>` has `props` is a component named after the file. `ruvi:kit` is the built-in kit.',
    attrs: { src: { doc: 'Path of a `.rui` file, relative to this one, or `ruvi:kit` / `ruvi:theme`.', kind: 'file' } },
    children: [],
  },
  component: {
    doc: 'A reusable piece of UI with one root element. Use it as `<name prop="..."/>` or `<name :prop="expr"/>`. Inside, props are used by name (`{{ label }}`, `:bg="tone"`), `<slot/>` takes the children, `<slot name="x"/>` those in `<template #x>`, and other attributes (`@click`, `id`, `v-if`, ...) go on the root.',
    attrs: {
      name: { doc: 'Lowercase, may use `-`: `stat-card`.' },
      props: { doc: 'Space-separated prop names, each optionally with a default: `label value tone=$accent`.' },
    },
    children: LAYOUT,
  },
  route: {
    doc: 'A page of the app: what is in it shows while `route.path` is like its `path`. Of the ones right after each other, the first that fits. Needs `import "ruvi:route";`.',
    attrs: {
      path: { doc: '`/orders`, `/orders/:id` (then `id` is in it), `/orders/*` (all below it too), or `*` for any other.' },
      'v-if': directives['v-if'],
    },
    children: [...LAYOUT, 'slot'],
  },
  slot: {
    doc: 'Where a component puts the children it was given. With a `name`, what the use puts in `<template #name>`. What is inside shows when nothing was given: `<slot name="empty"><text>Nothing</text></slot>`. Other attributes are values for the use: `<slot name="row" :item="it"/>`, taken with `<template #row="{ item }">`.',
    attrs: { name: { doc: 'Its name: `<template #name>` fills it. Test it with `$slots.name`.' } },
    children: LAYOUT,
  },
  color: { doc: 'A color token. Also generates `ui::colors::NAME` for Rust.', attrs: { name: { doc: 'Token name.' }, value: { doc: '`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa` or another `$token`. In dark mode, and without `light` in both.', kind: 'color' }, light: { doc: 'What it is in light mode.', kind: 'color' } }, children: [] },
  theme: { doc: 'Whether the app is dark or light. Without it: dark. A store changes it with `ruvi::theme::set(Mode::Light)`.', attrs: { mode: { doc: '`dark`, `light`, or `auto`: what the system has.', kind: 'enum', values: ['dark', 'light', 'auto'] } }, children: [] },
  font: { doc: 'A font of the app\'s own, put in the binary. One for each weight.', attrs: { name: { doc: '`sans` for all text, `mono` for `font-mono`, or a word of yours: `title` gives the class `font-title`.', values: ['sans', 'mono'] }, src: { doc: 'A `.ttf` or `.otf` file, relative to this one.' } }, children: [] },
  icons: { doc: 'Icons of the app\'s own: each `.svg` file in a folder is an `<icon>` with the file\'s name. Only those that are used go into the binary. One with the name of a built-in icon replaces it, in the kit too.', attrs: { src: { doc: 'The folder, relative to this file.' }, prefix: { doc: 'Goes before the names, for several sets side by side: `prefix="tb-"` makes `home.svg` the icon `tb-home`.' } }, children: [] },
  defaults: { doc: 'Props of every use of a component that doesn\'t give them: `<defaults for="notify" position="bottom"/>`.', attrs: { for: { doc: 'The component\'s name.' } }, children: [] },
  gradient: { doc: 'A gradient token, usable as a `bg`.', attrs: { name: { doc: 'Token name.' }, from: { doc: 'Start color.', kind: 'color' }, to: { doc: 'End color.', kind: 'color' } }, children: [] },
  shadow: {
    doc: 'A shadow token.',
    attrs: { name: { doc: 'Token name.' }, x: { doc: 'X offset.', kind: 'number' }, y: { doc: 'Y offset.', kind: 'number' }, blur: { doc: 'Blur radius.', kind: 'number' }, color: { doc: 'Shadow color.', kind: 'color' } },
    children: [],
  },
  class: { doc: 'A style class. Any layout, style, interaction or text attribute, and `apply` for utilities.', attrs: { name: { doc: 'Class name.' }, apply: { doc: 'Utility classes it is made of, Tailwind style: `p-5 rounded-2xl bg-surface border border-line`. Its own attributes win.', kind: 'class' }, ...layout, ...style, ...interaction, ...textStyle }, children: [] },
  row: { doc: 'Stacks children left to right.', attrs: container, children: [...LAYOUT, 'slot'] },
  col: { doc: 'Stacks children top to bottom.', attrs: container, children: [...LAYOUT, 'slot'] },
  box: { doc: 'A column that draws itself: background, border, radius, shadow.', attrs: container, children: [...LAYOUT, 'slot'] },
  scroll: { doc: 'A column whose content scrolls inside it, with its own scrollbar. Needs a height: `<scroll class="h-80">`. The wheel scrolls it until its end, then the page.', attrs: { ...container, sideways: { doc: 'Scrolls left and right instead. Takes no value.', bare: true } }, children: [...LAYOUT, 'slot'] },
  icon: {
    doc: 'An icon from the built-in set (Font Awesome 4.7, plus Material names), or one of the app\'s own from `<icons>`: `<icon name="search" class="text-lg text-muted"/>`. Unknown names are a build error with a suggestion.',
    attrs: { ...common, ...textStyle, name: { doc: 'Icon name, like `search`, `trash`, `check`, `close`, `settings`. Bound: `:name="on ? \'check\' : \'close\'"`.' } },
    children: [],
  },
  img: {
    doc: 'A PNG, JPEG or WebP picture, or the first frame of a GIF: `<img src="assets/logo.png" class="w-12 h-12 rounded-full"/>`.',
    attrs: {
      ...common,
      ...layout,
      ...style,
      src: { doc: 'A file relative to this one, embedded at build time. Bound: `:src="store.photo"` (a `ruvi::ImageSrc`, loaded once on screen; the img then needs a size).', kind: 'file' },
      fit: { doc: '`cover` (default) fills the box and crops; `contain` shows the whole picture.', values: ['cover', 'contain'] },
      preload: { doc: 'Read and decoded in the background when the window opens, not when it is first shown: for a picture in a dialog or on another page.', values: values.bool },
      alt: { doc: 'What the picture shows, for screen readers. `alt=""`: it is only there for its looks.' },
    },
    children: [],
  },
  line: {
    doc: 'A line between two points of what it is in: `<line x1="0%" y1="50%" x2="100%" y2="50%" stroke="1 $line"/>`. It takes no room.',
    attrs: {
      ...common,
      x1: { doc: 'Where it starts, across: pixels or `50%`.' },
      y1: { doc: 'Where it starts, down: pixels or `50%`.' },
      x2: { doc: 'Where it ends, across, in the same unit as `x1`.' },
      y2: { doc: 'Where it ends, down, in the same unit as `y1`.' },
      stroke: { doc: '`width color`, like `2 $accent`. Bound: `:stroke="\'2 \' + s.color"`.', kind: 'color' },
      curve: { doc: 'Leaves and arrives level, for joining boxes. Takes no value.', bare: true },
    },
    children: [],
  },
  overlay: {
    doc: 'Content drawn on top of the page: a dialog, drawer, menu or tooltip. `<overlay v-if="open" position="center" @close="open = false">`. Esc and a click on the backdrop run `@close`.',
    attrs: {
      'v-if': directives['v-if'],
      position: { doc: 'Where it goes.', values: ['center', 'top', 'bottom', 'left', 'right', 'top-left', 'top-right', 'bottom-left', 'bottom-right', 'anchor', 'anchor-top', 'anchor-left', 'anchor-right', 'pointer', 'caret'] },
      align: { doc: 'At an `anchor`: which side is in line with its parent\'s.', values: values.align },
      offset: { doc: 'At an `anchor`: pixels between it and its parent. Default 6, and 0 at the pointer.', kind: 'number' },
      fit: { doc: 'At an `anchor`: at least as wide as its parent. Takes no value.', bare: true },
      persistent: { doc: 'Esc and a click outside don\'t run `@close`. Can follow state: `:persistent="page.busy"`.', bare: true },
      'no-esc-dismiss': { doc: 'Esc doesn\'t run `@close`.', bare: true },
      'no-backdrop-dismiss': { doc: 'A click outside doesn\'t run `@close`.', bare: true },
      'backdrop-submits': { doc: 'A click outside submits the `<form>` in it and doesn\'t run `@close`. Can follow state.', bare: true },
      timeout: { doc: 'Runs `@close` after this many seconds, or never for 0. It starts again when the pointer leaves it, and when the number changes.', kind: 'number' },
      restart: { doc: 'The `timeout` starts again when this number changes.', kind: 'number' },
      swipe: { doc: 'A finger moves one at a side of the window out of it, and that runs `@close`. Can follow state.', bare: true },
      'swipe-open': { doc: 'A finger from the left or the right edge of the window pulls it in: sets to true what `@close` sets to false.', bare: true },
      pinned: { doc: 'A `hover` one shows while this holds, also without the pointer: `:pinned="page.help"`.', bare: true },
      '@open': { doc: 'Runs once it is open.', kind: 'action' },
      '@closed': { doc: 'Runs once it isn\'t open any more, whatever did that. `@close` is what closes it.', kind: 'action' },
      backdrop: { doc: 'Backdrop color, or `none`.', kind: 'color' },
      '@close': { doc: 'Runs on Esc or a click outside it.', kind: 'action' },
      'auto-close': { doc: 'Also closes after a click inside it (menus). Takes no value.', bare: true },
      submenu: { doc: 'The menu of an item in another menu: `<overlay submenu="open" position="anchor-right" auto-close>` in that item. `open` is a `bool` that is true while it is open; there is no `v-if` or `@close`.' },
      passive: { doc: 'A toast: only what it shows takes clicks, so the page under it stays usable. Takes no value.', bare: true },
      hover: { doc: 'A tooltip: shown while the pointer or the keyboard is on its parent, and after a long press. Takes no value.', bare: true },
      delay: { doc: 'With `hover`: how many milliseconds it waits before it shows.', kind: 'number' },
      'hide-delay': { doc: 'With `hover`: how many milliseconds it stays after the pointer has left.', kind: 'number' },
    },
    children: [...LAYOUT, 'slot'],
  },
  text: {
    doc: 'Text; it wraps when it doesn\'t fit (`whitespace-nowrap` keeps one line, `truncate` ends it in …). `{{ expr }}` inserts a value: `{{ notes.total }} notes`, `{{ fixed(cpu, 1) }}%`.',
    attrs: { ...common, ...textStyle, highlight: { doc: 'A Rust function that colors parts of the text: `highlight="crate::sql::colors"`.' } },
    children: [],
  },
};

/** Attributes any component use site takes besides its props (they go on its root). */
const fallthrough = { ...common, ...events, ...layout };

/** Expression keywords and what they do, for hover. */
const keywords = {
  and: 'Both are true. (`&&` also works.)',
  or: 'Either is true. (`||` also works.)',
  not: 'The opposite of a bool. (`!` also works.)',
  len: 'Number of items in a list: `store.list.len`.',
  true: 'A bool.',
  false: 'A bool.',
  transparent: 'The color #00000000.',
  match: "Picks a value by cases: `match x { 'a' | 'b': v, 1: w, _: other }`. The `_` arm comes last.",
  focused: 'Inside a box with `v-model`: true while it has the keyboard.',
};

/** Functions expressions can call: signature (with result type) and what they do. */
const functions = {
  bytes: { sig: 'bytes(n) -> string', doc: 'A byte count, readable: `1536` → `1.5 KB`.' },
  thousands: { sig: 'thousands(n) -> string', doc: 'Groups digits: `1234567` → `1,234,567`.' },
  duration: { sig: 'duration(secs) -> string', doc: 'A length of time: `3h 2m`.' },
  clock12: { sig: 'clock12(text) -> string', doc: 'A time of 24 hours with AM or PM: `14:30` → `2:30 PM`.' },
  format_date: { sig: 'format_date(text, mask) -> string', doc: 'A date as the mask says: `format_date(page.due, \'D MMM YYYY\')` → `9 Mar 2026`. What is no date stays as it is.' },
  letter: { sig: 'letter(text, n) -> string', doc: 'The character at place `n`, from 0; empty where there is none.' },
  hex: { sig: 'hex(color) -> string', doc: 'A color as `#rrggbb`.' },
  trim: { sig: 'trim(text) -> string', doc: 'Without the spaces around it.' },
  fixed: { sig: 'fixed(n, decimals) -> string', doc: 'A number with that many decimals (a literal 0–9).' },
  percent: { sig: 'percent(part, whole) -> f32', doc: '`part` as a percentage of `whole`; 0 when `whole` is 0.' },
  round: { sig: 'round(n) -> f32', doc: 'The nearest whole number.' },
  floor: { sig: 'floor(n) -> f32', doc: 'Rounds down.' },
  ceil: { sig: 'ceil(n) -> f32', doc: 'Rounds up.' },
  abs: { sig: 'abs(n) -> f32', doc: 'Without its sign.' },
  min: { sig: 'min(a, b) -> f32', doc: 'The smaller one.' },
  max: { sig: 'max(a, b) -> f32', doc: 'The larger one.' },
  clamp: { sig: 'clamp(x, low, high) -> f32', doc: '`x`, kept between `low` and `high`.' },
  alpha: { sig: 'alpha(color, a) -> color', doc: 'The color with opacity `a` (0–1).' },
  mix: { sig: 'mix(a, b, t) -> color', doc: 'Between colors `a` (t = 0) and `b` (t = 1).' },
  'light-dark': { sig: 'light-dark(light, dark) -> color', doc: 'The first color in light mode, the second in dark mode.' },
  is_dark: { sig: 'is_dark() -> bool', doc: 'Whether the app is dark now.' },
  on_route: { sig: "on_route('/orders') -> bool", doc: 'Whether that page of the app is open, or one below it.' },
  on_path: { sig: "on_path(path, '/orders/:id') -> bool", doc: 'Whether the path is such a one.' },
  path_part: { sig: 'path_part(path, n) -> text', doc: 'The part of the path with that place, from 0.' },
  cell: { sig: 'cell(row, name) -> string', doc: 'The field of a `v-for` row with that name, as text, empty if it has none: `cell(p, column.name)`.' },
  count: { sig: 'count(list, field) -> f32', doc: 'For how many items of a list a bool field is true: `count(page.todos, \'done\')`.' },
  find: { sig: 'find(list, field, value, shown) -> string', doc: 'A field of the first item where another one is that value: `find(page.people, \'id\', page.picked, \'name\')`.' },
  each: { sig: 'each(list, field) -> string', doc: 'A field of each item, a line for each: `each(page.people, \'name\')`. For `line(text, 0)` and `lines(text)`.' },
  join: { sig: 'join(list, field, shown) -> string', doc: 'A field of each item for which a bool field is true, with commas: `join(page.people, \'invited\', \'name\')`.' },
  word: { sig: 'word(name, ...values) -> string', doc: 'What the kit says by itself, in the app\'s language: `word(\'cancel\')`, `word(\'min_length\', 3)`.' },
  part: { sig: 'part(list, n) -> string', doc: 'The part at place `n`, from 0, of a text with `|` between its parts.' },
};

/** The element definition for `tag` inside `parent`. */
function element(tag, parent) {
  if (STYLES.includes(tag) && parent !== 'style') return undefined;
  return elements[tag];
}

/** Child element names allowed in `parent` (undefined parent: the file's top level). */
function children(parent, grandparent) {
  if (!parent) return SECTIONS;
  const el = element(parent, grandparent);
  return el ? el.children : [];
}

/** The definition of attribute `name` (maybe `:x` or `@x`) in `attrs`. */
function attr(attrs, name) {
  if (!attrs) return undefined;
  if (attrs[name]) return attrs[name];
  if (name.startsWith(':')) {
    const d = attrs[name.slice(1)];
    return d && { ...d, expr: true };
  }
  return undefined;
}

/** Whether an attribute's value is an expression. */
function isExpr(name) {
  return name.startsWith(':') || ['v-if', 'v-else-if', 'v-show'].includes(name);
}

module.exports = { elements, element, children, attr, isExpr, keywords, functions, directives, events, fallthrough, LAYOUT, SECTIONS };
