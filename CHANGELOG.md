# Changelog

## 0.3.0 (2026-12-27)

### What may need a change in your app

- Content given to a component that has no `<slot />` is an error. Before, it silently wasn't there.
- A wrong key in the `#[ruvi(...)]` of a prop is an error.
- `ruvi::Event::Hover` may come after a layout, when what is under the pointer moved.
- The items of a `v-for` in a grid flow on with the grid's other children.
- An attribute that can't differ between window widths is an error with `md:` and the like.
- `mx-auto` and `m-auto` are real automatic margins.
- `View::set_scrolled` takes both axes.
- A long press with a finger on something with a tooltip shows that, and is no click any more. A short tap doesn't show it, and a click hides it until the pointer has left.
- `<select error-message>` and `hint` keep the room for a line under the field also while they are empty, as the other fields do.
- A finger that moves sideways in an open `<drawer>`, towards its edge, pushes it out. `no-swipe-close` keeps it as it was.
- Whether a `<btn-dropdown>` is open isn't in a store of its own any more (`ui.btn_dropdown_1.open`): give it a `v-model`.
- In light mode, the default `thumb-color` of a slider is the brand color.
- `ruvi::WindowConfig` has a new field, `frameless`, for those who write one by hand.
- The `weight` of a `ruvi::TextLabel` is a `u32`, and so are `ruvi::MONO`, `ruvi::ITALIC` and the weight that `View::layout`'s `measure` takes.
- `ruvi::theme::Font` has a `name` and says what weight it `adds`, instead of `mono`.

### Runs in a browser

- **ruvi runs on web pages**, drawn with WebGL 2, several apps on a page if you like. See `docs/web.md`, also for what it can't do there.
- **The documentation shows every component live**, next to its source, with a page for each: its props, events, slots and keys. Each example opens over the whole window, as wide as a phone, a tablet or all of it.
- `ruvi::web::wheel_used` tells the page around an app whether the app scrolled. `Engine::wheel` and `wheel_sideways` return it. `ruvi::web::wake` has the apps show colors or words that the page changed.
- The guide is a page for each task, with a tutorial that builds an app in four steps, and a showcase of six whole screens.

### Components

The names are Quasar's. What 0.2.0 had looks and works as before.

- New: **inner-loading**, which covers a part of the page while it loads; **fab-action**, for a floating button that opens; **field-frame**, what the fields are made of.
- **Forms**: `<form @submit>` runs only when every field keeps its `rules`, and else the first that doesn't says what is wrong and gets the keyboard. `:rules="[required, min_length(3), page.is_free]"` works on every field, with ready rules and your own, and `lazy-rules`. `ruvi::submit`, `validate`, `reset` and `reset_validation` do it from a store. [Form](docs/components/form.md) has all of it.
- New: **option-group**, radio buttons, checkboxes or toggles for a list of the store: `:options="page.sizes"`, with `option-value`, `option-label`, `option-disable` and `option-picked` to name the fields. `<select>`, `<autocomplete>` and `<btn-toggle>` take `options` too, and a `<select multiple>` then shows what is picked.
- New: **file**, a field for files, with `accept`, `max-files`, `max-file-size`, `max-total-size`, `use-chips` and `@rejected`; and **uploader**, a box to drop files on with a list of how far each is. The app sends them; the list says how it goes. Both take `rules`.
- `error` and `error-message` on checkbox, radio, toggle and number-input, which has a `hint` too; `type="submit"` on buttons.
- **What the kit says by itself can be in any language**: `<defaults for="words" cancel="Abbrechen"/>`, `ruvi::words::set([...])`, and `word('cancel')` in your own components. See [Your look](docs/theming.md#the-kits-words).
- **Buttons**: `xs` and `xl`, `square`, `align`, `stack`, `percentage`, content of your own. A `<btn-group>` or `<btn-toggle>` hands its color, size and look down to the buttons in it.
- **Fields**: `hint`, `error`, `counter`, `prefix`, `suffix`, `clearable`, `loading`, `readonly`, `debounce`, slots before and after, and five looks. `<number-input>` can be typed in.
- **Input masks**: `mask="##/##/####"` on `<input>` and on any box with `v-model`, with `fill-mask`, `reverse-fill-mask` for amounts and `unmasked-value`; `masked(text, 'phone')` in expressions.
- **Checkbox, radio, toggle, rating**: sizes, icons, `left-label`; half checked boxes and half stars.
- New: **knob**, a number on a ring: by dragging round it, the keys, or the wheel once it has the keyboard. With `angle`, `reverse`, `inner-min`, `inner-max` and content of your own.
- **Slider, range**: `vertical` ones, `reverse` sliders, `drag-range`, `min-range`, `max-range`; marks (`markers`, `marker-labels`, `marks`), `label-always`, and `:snap="false"` for a knob that follows the pointer.
- **Date, time**: `min`, `max`, the first day of the week, arrow keys, seconds. Dates with `range`, `multiple`, `today-btn`, marked days (`events`), and months and years to choose from; times with AM and PM (`:format24h="false"`) and `now-btn`.
- **Overlays**: `persistent`, sides and alignment, `maximized` and `seamless` dialogs; menus with Home, End and typed letters; messages with an `action` that wait while you point at them.
- **Menus in menus**: `<menu-item label="Share"><template #menu>...</template></menu-item>`, by mouse, finger and keyboard; `submenu` on an `<overlay>` of your own. `persistent` on `<context-menu>`, and the arrow keys in menus with `:auto-close="false"`.
- New: **bottom-sheet**, a list or a grid of actions at the bottom of the window: `<bottom-sheet v-model="page.share" :actions="page.ways" @pick="page.send" />`, or with `<bottom-sheet-item>`s in it. It is dragged down to close it, by finger or mouse, and its handle is a button.
- **Drawers go with a finger**: out of the window, and in from the edge with `swipe-open`. Those of a `<layout>` do both by themselves; `no-swipe-open` and `no-swipe-close` turn it off.
- `@open` and `@close` on dialog, drawer, confirm, menu, context-menu, popover, tooltip, btn-dropdown, select, autocomplete, popup-edit and fab. `v-model` on btn-dropdown, and on tooltip to show one without the pointer.
- **Tooltips** show for the keyboard too, and after a long press with a finger; `delay`, `hide-delay` and `anchor`. A click, Escape, typing and scrolling take them away.
- **Messages** (`<notify>`): `type`, with an icon and a color for each and `ongoing` for something that goes on; `v-model:count` for the same one again, with a number on it; a `progress` line; a `timeout` that follows state; `@open` and `@close`. They never lie over each other, also from different corners on a phone.
- **Tabs, steps, breadcrumbs, pagination**: vertical, dense and scrolling tabs; page numbers; steps with content, captions and errors.
- **Tables**: `dense`, `separator`, `wrap-cells`, `loading`, and `min-width`, from which they scroll sideways.
- New: **data-table**, rows and columns from the store: sorted by a click or a key, filtered, and in pages, or all of 10,000 rows with `virtual-scroll`. The columns are `ruvi::Column`s. Its rows are cards on a phone (`grid-below`), and its head and first column can stay (`sticky-header`, `sticky-column`). Rows open (`#expand`), the user chooses the columns (`column-chooser`), and a server can have the rows (`rows-number`, `@request`). Your list is neither copied nor reordered. Rows can be picked, one or many, all of a page, and with Shift a range. With slots for cells, heads, rows, the top, the bottom, no rows and loading.
- New: **infinite-scroll**, which asks for more as the end of its content comes near: `<infinite-scroll @load="feed.more" :loading="feed.loading" :disable="feed.all">`, in a `<scroll>` or in the page. With `reverse` more comes at the top and what you read stays in place, as in a chat.
- New: **slide-item**, a row that is dragged aside for something to do with it: `<slide-item right-icon="delete" right-label="Delete" @right="mail.delete(i)">`. Tab gets to these actions too, and screen readers have them as buttons.
- New: **pull-to-refresh**: `<pull-to-refresh :loading="mail.loading" @refresh="mail.fetch">` in a `<scroll>` or in the page. It has a button for the keyboard and screen readers.
- New: **popup-edit**, a value that a click opens a small form for, as in a table's cell: `<popup-edit v-model="row.name" title="Name" :rules="[required]" />`. Enter saves, Esc doesn't; `auto-save`, `buttons`, and a slot for a field of your own.
- **Lists, trees, timelines, splitters, cards**: icons, `dense`, `disable`, more slots; panes above each other; cards whose parts go below each other on a phone.
- All of them are tested down to 320 pixels, and with the keyboard and a screen reader's actions.
- New: **carousel**, slides one at a time: `<carousel v-model="page.slide" arrows navigation infinite>` with a `<carousel-slide name="lake" img-src="lake.jpg">` for each. By arrows, dots, `thumbnails`, finger, keyboard, or by itself (`autoplay`), sideways, `vertical` or as a `fade`.
- New: **chat-message**, a bubble in a chat: `sent` or theirs, with a name, a picture or initials, the time (`stamp`), a day above it (`label`), and several bubbles for the lines of one text (`split`). [Its page](docs/components/chat-message.md) has a whole chat.
- New: **loading-bar**, a thin line at the edge of the window, and **loading**, a cover over all of it. Any store shows them: `ruvi::loading_bar::start()`, `set(0.4)` and `stop()`, `ruvi::loading::show("Saving")` and `hide()`.
- New: six more **spinners**: `spinner-dots`, `-bars`, `-grid`, `-ios`, `-puff` and `-orbit`.
- New: **slide-transition**, which opens and closes in its height; **intersection**, whose content is only there while it can be seen; and **parallax**, a picture that scrolls slower than the page.
- `<linear-progress indeterminate>` and `<circular-progress indeterminate>` tell a screen reader no number. Before, it said 0.

- New: **window-bar**, a title bar of the app's own with minimize, maximize and close, for `<template frameless>`.
- **`href`** on `<btn>`, `<item>` and any box: a link for the browser or the mail program.

### Helpers

[Helpers](docs/helpers.md) explains them.

- **`ruvi::Saved`** keeps settings: a file on the disk that is never half written, `localStorage` in a browser.
- **`ruvi::open_url`** opens `http`, `https`, `mailto` and `tel` links, and nothing else.
- **`ruvi::date`**: `Date` with `format`, `parse`, `add`, `start_of`, `diff` and more, in the app's language, and `format_date(page.due, 'D MMM YYYY')` in templates.
- **`Background::after`** does something once the user stops, and **`ruvi::Throttle`** only once in a while.
- **`Files::write`** saves text or bytes where the user says, in a browser as a download, and **`ruvi::Csv`** makes tables that are safe to open in a spreadsheet.
- `ruvi::fullscreen`, `toggle_fullscreen`, `minimize`, `toggle_maximized`, `drag_window` and `try_close` for the window; `ruvi::platform()`, `ruvi::uid()` and `ruvi::web::online()`.
- **`@dblclick`** on any box.

### Layout and grid

- **`<layout>` as in Quasar**: a left and a right drawer at once, `mini` drawers with icons only, a `breakpoint` of your own, a header and a footer that hide while you scroll (`reveal`), and `view="hHh LpR fFf"`. A `<layout>` with only what 0.2.0 had looks as before.
- New: **page-sticky**, **page-scroller** (back to the top) and **bar**.
- **Grid**: `col-start-*`, `order-*`, `row-span-*`, `grid-cols-[200px_1fr]`, rows and columns in reverse.
- **Classes**: single corners, dashed and dotted borders, `divide-*`, `ring-*`, `tracking-*`, `z-*`, `sticky`, `fixed`, `translate-*`, `scale-*`, `cursor-*`, `max-md:`, `min-[900px]:`, `landscape:` and `portrait:`.
- **Gestures** on any box, by finger and by mouse: `@swipe`, `@pan` (`.horizontal`, `.down` and the like for one way only), `@hold` and `@click.repeat`. The first few pixels decide between them and scrolling. `@pan.down.edge` waits until the list around it is at its top. [More](docs/input.md#gestures)
- `@focus` and `@blur` on any element, for when the keyboard comes to it or to something in it.
- **`<overlay>`**: `swipe` and `swipe-open`, `pinned`, `@open` and `@closed`, a `:timeout` from state with `:restart`, and `animate-timeout` for a line that shows how much time is left.
- **Events**: `@scroll`, `@resize`, `@visible`, `@mouseenter` and `@mouseleave`; `ruvi::scroll_to(id, y)` and `ruvi::scroll_around(y)` for stores.
- [Layout and grid](docs/layout-grid.md) explains all of it, with live examples.

### Language

- **Routes**: `import "ruvi:route";` gives an app pages with paths. `<route path="/orders/:id">` shows one, with `id` in it, `to="/orders"` on any element opens one, and an `<item to>` is highlighted while it is open. `route.back` and `route.forward` know the way. See `docs/routes.md`.
- **Named slots, as in Vue**: `<slot name="header">`, `<template #header>`, `v-if="$slots.header"`, and slots that hand values over, `<template #row="{ item }">`.
- **Props that come from the component around**: `#[ruvi(default = "md", from = "btn-group")]`.
- **`v-for="n in 5"`** counts from 1.
- **`v-by`** shows the rows of a list in the order of another, `v-for="p in page.people" v-by="v in page.order"`, and **`cell(row, column.name)`** a field by its name.
- **`v-watch`** runs an action whenever something it reads has changed, for components that work something out from their props.
- **`#[ruvi(start)]`** on a prop that the component changes: a fixed value is where it begins.
- **`ruvi::modifiers()`**: the keys held down while an action runs, like Shift for a click. In tests, `Screen::hold_keys`.
- **`sticky left-0`** in a `<scroll sideways>`, and `sticky top-0` stays through a `<scroll sideways>` in between. How far from the edge may follow state. The keyboard's focus is scrolled out from under what is sticky.
- **`justify` and `align` can follow state**, also in `:class`, and so can a width that is `fill` for some: `:width="column.width || fill"`.
- **`rules="$rules"`** hands the `rules` that a component is given to a field inside it. A `<form>` may be in a dialog or popup of another one.
- **`backdrop-submits`** on an `<overlay>`: a click outside submits the form in it. Its `align` can follow state, and `autofocus` works in one that is in the rows of a `v-for`.
- **`replace(text, '/', ' to ')`** and **`clock12('14:30')`** in expressions.
- **Lists in expressions**: `count(page.todos, 'done')`, `find(page.people, 'id', page.picked, 'name')`, `join(page.people, 'invited', 'name')`.
- **Props that take any list**: `pub options: Vec<_>`. The component reads a field that a prop names with `o[option_label]`, and `o.caption ?? ''` is for items without one. `Option<Vec<_>>` works too.
- `:class` on a component adds to its own classes; before, a second one was ignored.
- A `ruvi::Color` prop takes the names of tokens: `color="primary"`.
- `$emit('change')` works on the root of a component with `v-model`.
- Misspelled props, events and components: the error names the closest one.
- `ruvi::reveal(id, top, bottom)` scrolls a `<scroll>` just enough to show a part of it.

- **`@wheel`**: the wheel over a box, for zooming and turning, and **`arc-from`** and **`arc-back`** for rings that start elsewhere than at the top.
- **`@drop-files`** and **`@drag-files`** on any box, for files from outside the window: on Windows, macOS and X11. `ruvi::Files::open_here()` hands what is chosen to the same place, and `ruvi::paths(&text)` takes the text apart.
- **`@timer`** with `timer="5"` runs an action every so many seconds while the element can be seen.
- `$event.at` in `@scroll`: how far the element is below the top of what shows.
- **`animate-beat`**, **`animate-stretch`** and **`animate-ping`**, and `animate-delay-200` for one after the other.
- **`#[ruvi(each = "my-tab.name")]`** on a prop: what each `<my-tab>` in the component has there. `from` also takes a pub field of the store of the component around, and `each(page.people, 'name')` is a line for each item.
- A picture given to a component of the kit, `img-src="lake.jpg"`, goes into the app as that of an `<img src>` does.
- In tests, `Screen::with_motion` lets things move and run by themselves, and `keeps_drawing` tells whether the app would draw without end.
- `sum(page.items, 'price')`, `join(page.items, 'name')`, `lines(text)`, `line(text, 0)` and `file_name(path)` in expressions.

### Dark, light, and your own look

- **Dark and light mode**: `<theme mode="auto">` in a `<style>` follows the system, `ruvi::theme::set(Mode::Light)` changes it while the app runs, and a color has a value for each mode: `<color name="bg" value="#0b1020" light="#f5f7fb"/>`. Without a `<theme>` an app is dark, as before. New apps are `auto`.
- **For one mode**: `dark:bg-line` and `light:shadow-card`, `light-dark(#fff, #000)`, and `is_dark()`.
- **Brand colors at run time**: `ruvi::theme::set_color("primary", color)`. All that is made of it follows, and the text on it stays readable.
- **The kit has a light palette**: text has a contrast of at least 4.5 on its backgrounds. The colors its components had as numbers are tokens now: `line-field`, `line-hover`, `wash`, `on-dark` and `knob-on`.
- **`<font name="sans" src="Inter.ttf"/>`**: the app's own font, in the binary. With any other name it is one more: `<font name="title" src="Playfair.ttf"/>` gives the class `font-title`.
- **`<icons src="icons"/>`**: every `.svg` in a folder is an `<icon>` with the file's name, from Lucide, Tabler, Heroicons, Phosphor, Material Symbols or your own hand. Only those you use are in the binary, and one called like a built-in icon replaces it, in the kit too. [Icons of your own](docs/theming.md#icons-of-your-own)
- **`<defaults for="notify" position="bottom"/>`**: props for every use of a component that doesn't say.
- A token can name another one, `value="$primary"`, and an opacity goes in expressions and attributes too: `$primary/20`.
- The kit's `accent`, `on-accent`, `ok`, `warn` and `danger` follow `primary`, `on-primary`, `positive`, `warning` and `negative`. **If you redeclared one of these five and not the other name, the other name now follows it**; declare it to keep its color.
- [Your look](docs/theming.md) explains all of it.

### `ruvi dev`

- **It leaves the computer usable while it builds**: the lowest priority, at most half the cores, and one job for every 2 GB of free memory. `-j`, `CARGO_BUILD_JOBS` and `RUVI_DEV_NICE` change that. Quick saves are one build, and a new save stops the build of an old one.
- **The tools window is new**, and usable from 480 pixels: elements as a tree that folds, with their props, events and box model; state that is edited in place, also as JSON; events with the values before and after, and a way back to each; errors with their source; why each frame was drawn; outlines, slow motion, dark and light mode, and window widths. A color shows the token it is.
- First support for Windows. It compiles there, but nobody has tried it yet.
- An app that waits in a debugger no longer blocks it, and an app no longer stays frozen when `ruvi dev` quits.
- `ruvi new`: the app's release builds are smaller, as below.

### Pictures

- **`<img preload>`** and **`ruvi::preload(path)`** load a picture before it is on the screen. What is on the screen goes first.
- Pictures read at run time are kept within 128 MB of GPU memory. Before, it was 64 pictures of any size.
- Pictures scrolled past before they were read aren't read any more.

### Fixed

- `v-show` on an element with `v-for` hides rows. It did nothing before, without an error.
- `RUVI_BENCH` and screenshots waited forever if the graphics driver had a fault. After a minute, that is an error.
- The focus ring of a field with a hint, a counter or rules went around the line below it too. It follows the field's frame now.
- The chosen button of a `<btn-toggle>` and the current page of a `<pagination>` could hardly be read with the pointer on them.
- What is in an `overflow-hidden` box inside a rounded one is cut off at the round corners too, where the inner box has none.
- What opens beside its parent opens below it where neither side has room, and not over it.
- A menu in a row of a list whose items have roles failed to compile when nothing else in the rows had one.
- `<scroll class="flex-1">` in a column works, as the docs said, and a `<scroll sideways>` needs no height.
- The bar of a `<scroll sideways>` as tall as its content lay over the last line. It has 10 pixels of its own below now, while there is something to scroll.
- The items of a `v-for` side by side share the row by their widths when only some of them have one.
- A `<form>` on a page without any `rules` didn't compile.
- A field, or a component with its own state, in a slot that shows in two places: in the rows of two lists it didn't compile, and a field was an error.
- Two windows of an app that used the same component, each with a fixed value for a prop that it changes, both began with the value of one of them.
- An `id` with the name of a method of the component's own store is a clear error.
- What fills an element with a `min-height` goes by that height.
- A `v-for` with a `v-if` that is never true costs nothing.
- What spins or pulses in a `<scroll>`, out of sight, no longer keeps the app drawing.
- Rows, cells and heads that take no clicks aren't "disabled" for screen readers.
- `<date>` opens at the month it is where the computer is, not at that of UTC.
- Text in a `<scroll>` inside an `overflow-hidden` box vanished after scrolling.
- A long `<toolbar>` title shared its room with a `<space/>` next to it.
- A crash with text that has a paragraph separator (U+2029).
- The caret in right-to-left text, in emoji of several parts and after a carriage return.
- Computers that only have OpenGL 3.3: a shader needed 4.2.
- With more than 64 pictures, broken ones were read again and again.
- What the pointer was over stayed lit when the page moved under it.
- `<defaults>` for an optional prop, like `ok` of a `<confirm>`, were taken for not given in `.is_some()`.
- A `<slider>` or `<range>` with a `min` below 0 didn't compile, and with `step="0"` the arrow keys didn't move it.
- Clearing a `<search>` didn't run `@change`; the keyboard moved only one end of a `<range>`; `<pagination>` could hide the current page.

### Smaller and lighter

- Release builds of the examples are about 11% smaller, although ruvi does more, and a typical frame takes as long as before: the libraries that hardly matter for speed are built for size. New apps have this; for yours, copy the `[profile.release]` parts from the `Cargo.toml` of a new one.
- The dev tools' code is no longer in release builds.
- An app has only the icons it uses, not the whole icon font of 160 KB.
- File dialogs and screen readers are the features `dialogs` and `screen-readers`, on by default, for apps that want to be without them.
- With NVIDIA's driver, the biggest example, `mission-control`, uses 9 MB less memory of its own. With drivers that need less, it is the same as before.
- Memory used to send a big frame to the GPU is given back.
- A hidden window isn't drawn.

### Tests

- The check for text that is cut off leaves out what is only scrolled away.
- `Screen::leave()` moves the pointer out of the window.

## 0.2.0 (2026-12-24)

rui is called **ruvi** now, everywhere, and has one command for everything.

### Coming from 0.1

In an app's folder, this renames what it uses (GNU sed; commit first):

```sh
grep -rlE 'rui' --include='*.rs' --include='*.rui' --include='*.toml' . --exclude-dir=target |
  xargs sed -i -E 's/\brui(::|:kit|:theme|_build|_net|-build|-net)/ruvi\1/g; s/#\[rui\(/#[ruvi(/g; s/^rui( *=)/ruvi\1/'
```

Then set the versions of `ruvi` and `ruvi-build` in `Cargo.toml` to `"0.2"`. Files still end in `.rui`.

| Before | Now |
| --- | --- |
| `rui::`, `rui-build`, `rui-net` | `ruvi::`, `ruvi-build`, `ruvi-net` |
| `#[rui(max = 500)]` | `#[ruvi(max = 500)]` |
| `rui:kit`, `rui:theme` | `ruvi:kit`, `ruvi:theme` |
| `rui-new my-app` | `ruvi new my-app` |
| `rui-dev` | `ruvi dev` |
| `rui-dev check -p my-app` | `ruvi check -p my-app` |
| `rui-check FILE...` | `ruvi check FILE...` |
| `rui-pack android`, `rui-pack ios` | `ruvi android`, `ruvi ios` |
| `RUI_SNAPSHOT` and the other variables | `RUVI_SNAPSHOT` |
| the editor's `rui.checkPath` setting | `ruvi.path`, the path of the `ruvi` command |

### New

- **`ruvi`, one command**: `cargo install ruvi-cli`. It says what you likely meant when a command is misspelled, and uses colors only in a terminal (`NO_COLOR` turns them off).
- `ruvi new` makes the app a git repository, says what to do next, and refuses names that Rust would refuse later.
- `ruvi dev` and `ruvi check` say so when there is no app in the folder.
- Importing `rui:kit` is an error that gives the new name.
- The crates are on crates.io, each with a README of its own.

## 0.1.0 (2026-12-23)

First version, a beta for Linux and Windows.

### Platforms

- Windows, macOS, Android and iOS beside Linux. See `docs/platforms.md` for what each can't do yet.
- `rui-pack` makes an `.apk` for Android, without Gradle or Java code, and an `.app` for the iOS simulator. `rui::mobile!(run)` in `src/lib.rs` lets Android start the app.
- Fingers: a tap clicks, a swipe scrolls and glides on, a long press is `@contextmenu`, and `@drag` follows. `Screen::tap`, `swipe` and `long_press` do it in tests.
- Apps stay clear of a phone's bars, notch and keyboard, keep their state in the background, and close what is open with Android's Back.
- `rui::data_dir("my-app")`: where an app keeps its files, on every system.
- Cmd does on a Mac what Ctrl does elsewhere.

### Language

- Vue-style `.rui` files: `<template>`, `<rscript>` (Rust, inline or `src=`), `<style>`, imports and components with props, slots, events and their own state.
- Component files like Vue SFCs: `#[derive(rui::Props)]` and `#[derive(rui::Emits)]` in `<rscript>`, like `defineProps` / `defineEmits`, checked at build time (types, required props, unknown events).
- Events with a value, `Picked(i32)`: `$emit('picked', id)`, read as `$event` or passed to a method. `v-model:title="..."` binds the prop `title`, for components with several models.
- A store in its own file, `<rscript src="stores/todos.rs" />`, is shared by every page and component that names it; one written in a component is its own state.
- Pinia-style stores in Rust: `#[derive(rui::Store)]` fields, getters and actions; `#[derive(rui::Item)]` list items.
- `v-if` / `v-else-if` / `v-else`, `v-for` (nested, `virtual` for long lists), `v-model`, `@click`, `@drag`, inline handlers.
- `:border`, `:radius`, and `:class` entries with `border-…` and `rounded-…` can follow state. Binding a prop that is settled at build time is an error that names the prop.
- Tailwind-style utility classes with `hover:`, `press:`, `focus:` and `md:` variants.
- `overflow-hidden`, `*:rounded-none` for a box's children, `text-center`, and `max-h-80` / `max-h-screen` on a `<scroll>`, which can now hold other `<scroll>`s. `$event.start` in `@drag`.
- Elements: `row`, `col`, `box`, `text`, `icon` (874 names), `img` (PNG, JPEG, WebP, and GIFs, which stay still), `scroll`, `overlay`.

- `@keydown.<key>` with modifiers, `@contextmenu`, `opacity`, `arc`, `animate-spin` and `animate-pulse`; `<overlay timeout>` and `position="pointer"`.
- `h-screen`, `@drag.parent`, and `hex(color)`; `rui::color` converts to and from HSV and hex.
- `:disabled` also stops keys, focus and hover. A handler given to a component runs after the component's own instead of replacing it, as in Vue.
- An overlay closes with the `v-if` around it; before, a dialog stayed on screen when its page was hidden.
- Effects are optional. A plain element with `@click` no longer ripples, shrinks or eases unless its classes say so; kit components do, through the theme's `pressable` class. `no-ripple` and `no-animation` turn effects off for a component, a part of the page or the window, where they can follow state.

- `left` and `top` place an element freely, in pixels or percent, and `<line>` draws a straight or curved line between two points. What comes later covers what comes before it, labels too; before, all labels were drawn over all boxes, so one could show through an overlay opened over another.
- Actions take any values, not only a `v-for` index: `@click="board.move(i, 'done', 2)"`, checked against the Rust method.
- `$event.dx`, `$event.dy` and `$event.end` in `@drag`.
- A `v-for` in the rows of a `virtual` list, for the cells of a table, and `<scroll sideways>`.
- `truncate`, `font-mono`, and `<text highlight="path::to::fn">` for colored code.
- For editors: `caret="store.caret"`, `@keydown.<key>.capture` with methods that can let the key through, and `<overlay position="caret">`.
- `focus:border-…` works; before, only the background could follow the focus.

- Imports in `<rscript>`, as in Vue: `import { btn, checkbox } from "rui:kit";` loads only those components, and `import todo-item from "components/todo-item.rui";` one of yours. `import "stores/todos.rs";` links a store. `@/components/card.rui` is a path from the project's `ui/` folder, the same in every file.
- `v-model` on the fields of a `v-for` item, for text fields and components: `<checkbox v-for="t in page.todos" v-model="t.done" />`. Each row has its own caret and undo.
- Bound props are checked at build time: `:size="user.name"` for a number, a `v-model` on the wrong type or on a getter, a list of other items, and a prop type that doesn't exist are errors.
- A component can change a prop only through `v-model` or `@update:prop`; with `:prop` it is an error. `<range>` therefore takes `v-model:lo` and `v-model:hi` instead of `:lo` and `:hi`.
- A prop with a default that isn't given is the component's own state when the component changes it.
- Events with several values, `Moved(i32, i32)`, or a list's item, `Opened(Todo)`. Optional props, `Option<String>`, with `is_some()`. `v-model.trim`, and `trim(text)` in expressions.
- `padding`, `gap` and `shadow` can follow state: `:padding="small ? '4 8' : '16'"`, `:gap="n"`, `:shadow="on ? '$lift' : 'none'"`, and `p-…`, `gap-…` and `shadow-…` in `:class`.
- `:key="t.id"` on a `v-for`: a component's own state goes where its item goes when the list changes. Before, `:key` was taken and did nothing; now a wrong one, or one without a `v-for`, is an error.
- A `<scroll>` can be in the rows of a `v-for`, and each scrolls on its own.
- `role` and `aria-…` attributes, and `alt` on an `<img>`, for screen readers.
- `app-id` and `icon` on the window's `<template>`, for its `.desktop` file and its title bar.

- Lists can be 8 deep, not two, and any store's list can be repeated in another's rows. A component whose own state has a list can be in a `v-for`.
- `<overlay>` in the rows of a `v-for`, and so `<menu>`, `<select>`, `<tooltip>` and `<date>`.
- The rows of a `virtual` list can differ in height: without a fixed one, each is as tall as what is in it.
- Stores in stores, `app.player.volume`, and structs in list items, `note.author.name`.
- An inner row that shows a field of the item around it follows changes to that field; before, it kept the old value until the row itself changed.

### Runtime

- More than one window: `rui::open_window` opens another, `rui::close` and `Control::close` close the one they are called in, and `rui::Opened` tells whether it is open, brings it to the front or closes it. The app ends with its last window. `Screen::opened` has it in a test.
- Screen readers: rui tells the desktop what is on screen, through AccessKit, and does what a reader asks. Buttons, text fields, lists, dialogs and toasts need nothing for it, and the kit's components say what they are. Nothing is worked out while no reader runs.
- `rui::Files`: the desktop's dialogs to open and save files and to choose a folder. `Screen::choose_files` answers them in a test.
- `Screen::read_out`, `reader_press`, `reader_set` and `reader_step`: a test sees and uses the app as a screen reader does.
- Pictures from `:src` are read and decoded on threads of their own, so a big photo no longer holds up the window.
- `wgpu` 30 and `glyphon` 0.12, without the `lru` version that had two memory-safety warnings.
- Tests that take screenshots at the same time no longer crash in the Vulkan loader, now and then: they take turns.
- The library and the apps made with it build for Windows and macOS, where they are not tested. `rui-dev` needs Unix.
- `list.len` in a template is the number of items; before, it stopped at the list's `max`, so a page could show a wrong count.
- A list with more items than it has rows for says so in release builds too, once on stderr; before, only `rui-dev` and `Screen::check` did. Notes and the app `rui-new` makes show lists of any length.
- A `v-for` row hidden by its `v-if` takes no gap, and no share of a row; before, hidden rows left empty space.
- An app can keep its window open or save first when the user closes it: `App::close`, `Event::Close` and `Control::stay_open`. `rui::exit()` closes it from an action, and `Screen::close` in a test.
- OpenGL is really used when Vulkan can't draw to the window; before, the app ended with an error or a panic.
- A GPU that is lost, after a driver reset or a suspend, is opened again; before, the app crashed.
- Pictures of more than 268 million pixels are not shown, instead of taking all memory.
- Needs Rust 1.90; the 1.80 it asked for before never was enough.
- Input methods (IME), for Chinese, Japanese and other languages.
- Page Up, Page Down, Home and End scroll the area the focus is in, or the main one when the page itself doesn't scroll.
- Up and down move in open menus, and a menu or dialog that closes gives the focus back.
- GPU drawing with `wgpu`: rounded boxes, gradients, shadows, text, images.
- Text editing with a caret, selection, the clipboard and multi-line fields.
- Keyboard focus, eased transitions, ripples, page and area scrolling.
- Redraws only what changed; idle apps sleep.
- Drawing takes much less of the GPU: a frame of the gallery went from 2.7 to 0.5 ms on an Intel UHD 770, and from 36 to 17 ms on a Galaxy A13. It looks the same.
- A change of colors, borders or corners repaints without a layout. Updates write labels in place, and a layout allocates a couple of times instead of once or more per container.
- Text off screen stays shaped through animations and scrolling, so the next change after one doesn't shape the page again.
- A list shown only by one virtual list is compared by the rows in view, so its length costs nothing.
- `RUI_BENCH=300` draws that many frames without a window and prints how long each part takes.
- Undo and redo in text fields, and the caret stays in view in a field that is in a `<scroll>`.
- `rui::copy`, `rui::focus` and `rui::focus_all`, from any action.
- A text field that gets hidden, like one in a dialog that closes, gives up the keyboard; before, it still took what was typed.
- Snapshots and `RUI_BENCH` wait for background work begun at the start.
- `rui::Background`: work off the UI thread, with its result in the store's `on_background`.
- `rui-net`, an optional crate for HTTP requests, which `rui-dev` lists and tests can fake.

### Kit

- 75 Quasar-style components in `rui:kit`: buttons, inputs, lists, cards, tabs, dialogs, drawers, menus, selects, sliders and more.

- One file per component, each with its own `Props` and `<template>`; import one alone with `<import src="rui:kit/buttons/btn" />`. Props are checked: `rows="many"` or a missing `v-model` is a build error.

- New: `spinner`, `circular-progress`, `fab`, `popover`, `context-menu`, `autocomplete`, `date` and `time`. `notify` closes by itself, `skeleton` pulses, `btn loading` shows a spinner.
- New: `splitter`, `color-picker`, `tree-item`, and `th`, a table header that sorts.
- `<layout>` is as tall as the window: its header, drawer and footer stay in place while the page scrolls.
- `disable` on every button and input; arrow keys for `slider`, `range`, `number-input` and `rating`.

### Testing

- `rui-dev` runs an app again after every change you save, and it goes on where it was: stores, scroll positions, focus and window size.
- Its tools window: an element tree with a picker (Ctrl+Shift+C) and class editing, live state, an event log, problems, network requests and output. See [docs/devkit.md](docs/devkit.md).
- `rui-dev check` looks an app over without a window, for CI.
- `rui-dev` can go back to an earlier moment, stop the app's timers, save what you did as a test, and graph how long frames take.
- `Screen::check` finds text that is cut off or hard to read, controls out of reach, overlaps, missing rows and pictures; `Screen::monkey` uses the UI at random. Every kit component passes both.
- `RUI_SNAPSHOT=out.png` draws without opening a window, and writes a PNG. `Screen::screenshot` does the same from a test, after its clicks.
- `Screen::right_click`, `wait`, `ime_preedit` and `ime_commit`.
- `rui::testing::Screen`: drive a UI without a window by what it shows (`click("Save")`, `type_text`, `drag`, `shows`), like Vue Test Utils.
- `place_of`, `drawn` and `drag_from` show and test what is on screen after scrolling.
- `Screen` runs the same engine as a real window. New: `with_app`, `tick`, `hover`, `point_at`, `wheel`, `press_with`, `clipboard`.
- `rui_build::compile_dir("tests/ui")`: a test page per component, to test each one on its own.

### Tools

- `rui-new`, installed with `cargo install --git`, makes apps that use this version's tag.
- `rui-check` and `rui-new` (a new app comes with folders for pages, components, stores and tests), and a VS Code / Cursor extension.

### Fixed

- `rui-dev` runs the program `cargo run` would when a package has several, not the one that was compiled last.
- The theme's `muted` and `faint` are lighter, to be readable on every surface. Rating stars, chip remove buttons, breadcrumbs and table headers are at least 24 px to click.
- A `v-for` inside a `dialog`, `drawer`, `menu`, `select` or any `<overlay>` no longer crashes the app.
- Long labels wrap instead of vanishing or running out of the window: `checkbox`, `toggle`, `radio`, `btn`, `chip`, `badge` and anything else `w-fit`. In a row that is too narrow, labels wrap first, down to their longest word; then `w-fit` boxes shrink. `tabs`, `breadcrumbs` and `card-actions` go on to a new line.
- Menus and tooltips open on the other side when there is no room, and stay in the window. Dialogs, drawers and menus taller than the window scroll, and none is wider than it.
- The page no longer scrolls under a dialog.
- Dragging a `range` moves the knob it started on. `slider` and `range` keep a value out of bounds on the track.
- `btn-group` and `<list separator>` are round at the ends only.
- `rating` goes back to 0: click its last lit star. `pagination` copes with 0 pages, or fewer than the page it is on.
- `input`, `select` and `search` keep long text inside their padding, and `empty-state` centers text that wraps.
- `<list>` without `bordered` or `separator` compiles.
- `notify` no longer blocks (or, at the bottom, dims) the page while it shows. For your own toasts: `<overlay passive>`.
- A `loading` button ignores clicks. For your own elements: `:disabled="..."`.
- `<btn :color>`, `<badge :color :outline>`, `<radio :color>`, `<step :color>`, `<confirm :color>`, `<card :bordered>` and `<input>` / `<select>` with a bound `:label` work with state.
- Sliders, ranges and number inputs with fractional steps show `0.7`, not `0.70000005`, and count from `min`.
- `<card-section caption>` without a title shows the caption; a `<field error>` without a message keeps its hint. `<item-label lines>`, which did nothing, is gone.
- `<card-actions>` keeps clear of a separator above it, and an active `<item>` in a list with separators has the right tint.
- A checked `<checkbox>` is its color to the edge. `<timeline-entry>`'s line reaches the next entry, and `last` leaves it out.
- `items-center` in a row of fixed height centers what is taller than it, so slider and range knobs sit on their track.
- `skeleton kind="circle"` is a circle, a `textarea`'s placeholder is on the first line, and a `banner`'s action is at its end.
- A label hidden by `v-if` or `v-for` shows again when it isn't inside a box with a background or border.
- A `select` or `menu` inside a `dialog` opens in the right place, above it, and Esc closes it first.
- Clicks in a dialog on a scrolled page reach the dialog, not the page.
- A click on a dialog's empty space no longer closes it.
- Enter no longer presses a button again after its dialog closed, and Tab skips the backdrop.
- A click's ripple no longer disturbs scroll areas, overlays and pictures while it plays; the focus ring shows in dialogs and follows scroll areas.
- A component file can have an `<rscript src="..." />` and an `<rscript>` of its own.
- `rui-check` and the editor check a page with its own state on its own.
- Rows in the process manager can be selected, so processes can be ended.
- `rui-check` reports a missing file as `file:line:col`.
