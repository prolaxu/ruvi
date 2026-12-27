# Components

`ruvi:kit` has a component for most of what an app needs. If you know [Quasar](https://quasar.dev), you know their names and props, without the `q-` in front.

Each has a page with examples. On [the website](https://prolaxu.github.io/ruvi/docs/components.html) they run while you read: the same Rust as in a native app, compiled to WebAssembly.

```html
<import src="ruvi:kit" />

<template>
    <btn label="Save" color="positive" @click="form.save" />
    <btn flat dense label="Cancel" />
    <input v-model="form.name" label="Name" />
    <toggle v-model="prefs.dark" label="Dark mode" />
</template>
```

## Buttons

<div class="catalog">

- [Button](components/button.md) Runs an action.
- [Button group](components/button-group.md) Buttons joined, or one of several.
- [Button dropdown](components/button-dropdown.md) A button with a menu.
- [Floating button](components/fab.md) Floats over a corner.

</div>

## Inputs

<div class="catalog">

- [Form](components/form.md) Fields that are checked together.
- [Input](components/input.md) A line of text.
- [Textarea](components/textarea.md) Several lines of text.
- [Number input](components/number-input.md) A number, with − and +.
- [Search](components/search.md) With a button to clear it.
- [Autocomplete](components/autocomplete.md) Suggests while typing.
- [Select](components/select.md) One from a list that opens.
- [Checkbox](components/checkbox.md) On or off, in a form.
- [Radio](components/radio.md) One of a few, all in sight.
- [Option group](components/option-group.md) Radio buttons or checkboxes from a list.
- [Toggle](components/toggle.md) A switch that works at once.
- [Rating](components/rating.md) Up to five stars.
- [Slider](components/slider.md) A number, by dragging.
- [Range](components/range.md) From and to.
- [Knob](components/knob.md) A number, by turning it.
- [Date](components/date.md) A day, from a calendar.
- [Time](components/time.md) A time of day.
- [Color picker](components/color-picker.md) By hue, or typed.
- [File](components/file.md) Files, chosen or dropped.
- [Uploader](components/uploader.md) Files, and how far each is sent.

</div>

## Display

<div class="catalog">

- [Avatar](components/avatar.md) Initials or an icon.
- [Badge](components/badge.md) A word or a number.
- [Chip](components/chip.md) Tags and filters.
- [Icon](components/icon.md) 874 of them.
- [Keyboard key](components/kbd.md) A key to press.
- [Stat](components/stat.md) A number and its name.
- [Empty state](components/empty-state.md) Nothing there yet.
- [Carousel](components/carousel.md) Slides, one at a time.
- [Chat message](components/chat-message.md) What people say to each other.

</div>

## Lists and data

<div class="catalog">

- [List](components/list.md) Rows, ten thousand if need be.
- [Infinite scroll](components/infinite-scroll.md) Gets more as you scroll to the end.
- [Slide item](components/slide-item.md) Drag a row aside to do something with it.
- [Pull to refresh](components/pull-to-refresh.md) Pull a list down for what is new.
- [Expansion item](components/expansion-item.md) Opens to show more.
- [Tree](components/tree.md) Folders and files.
- [Table](components/table.md) Lines, picking rows, thousands of them.
- [Data table](components/data-table.md) Rows from the store or a server, sorted, filtered and in pages.
- [Popup edit](components/popup-edit.md) Click a value to change it, as in a table's cell.
- [Timeline](components/timeline.md) What happened, in order.

</div>

## Feedback

<div class="catalog">

- [Banner](components/banner.md) A notice in the page.
- [Progress](components/progress.md) A bar or a ring.
- [Spinner](components/spinner.md) Something is going on.
- [Skeleton](components/skeleton.md) Stands in while it loads.
- [Inner loading](components/inner-loading.md) Covers a part of the page while it loads.
- [Loading](components/loading.md) Covers the whole window.
- [Loading bar](components/loading-bar.md) A thin line at the top.
- [Notification](components/notify.md) Closes by itself.
- [Tooltip](components/tooltip.md) A few words on hover.

</div>

## Overlays

<div class="catalog">

- [Dialog](components/dialog.md) Something to do first.
- [Confirm](components/confirm.md) Are you sure?
- [Bottom sheet](components/bottom-sheet.md) Actions where a thumb reaches them.
- [Drawer](components/drawer.md) Slides in from the side.
- [Menu](components/menu.md) Opens under its parent.
- [Context menu](components/context-menu.md) On a right click.
- [Popover](components/popover.md) Stays open on a click.

</div>

## Navigation

<div class="catalog">

- [Tabs](components/tabs.md) One of several panels.
- [Breadcrumbs](components/breadcrumbs.md) Where you are.
- [Pagination](components/pagination.md) Page by page.
- [Steps](components/steps.md) The steps of a task.

</div>

## Layout

<div class="catalog">

- [Card](components/card.md) Things that belong together.
- [Toolbar](components/toolbar.md) A title and buttons.
- [Layout and page](components/layout.md) Header, footer and two drawers.
- [Page sticky](components/page-sticky.md) Stays while the page scrolls.
- [Page scroller](components/page-scroller.md) Back to the top.
- [Bar](components/bar.md) The thin bar of a window.
- [Window bar](components/window-bar.md) A title bar of your own.
- [Slide transition](components/slide-transition.md) Opens and closes in its height.
- [Intersection](components/intersection.md) There only while it can be seen.
- [Parallax](components/parallax.md) A picture that scrolls slower.
- [Separator](components/separator.md) A line, or space.
- [Splitter](components/splitter.md) Two panes, beside or above each other.

</div>

## What they have in common

- **Flags** are written bare: `flat`, `outline`, `dense`, `rounded`.
- **Colors** are the names of tokens: `color="primary"`, `secondary`, `positive`, `negative`, `warning`, `info`, `dark`, or one of your own. Declare a token again in a `<style>` to change it everywhere: `<color name="primary" value="#f472b6" />`. All of them, and dark and light mode: [Your look](theming.md).
- **Values** use `v-model`, also on a field of an item in a `v-for`.
- **Events** are `@name`, as in Vue. Attributes that aren't props, like `@click`, `class`, `v-if` and `id`, go to the component's outermost element.
- **Parts** are named slots: `<template #action>`.
- **Props that change the shape**, like `size`, `dense` and `flat`, are settled when the app is built and can't be bound to state. The error says so.
- **Screen readers** hear what each one is, its name and its state. A button with only an icon needs an `aria-label`.

## Import only some

`<import src="ruvi:kit" />` brings all of them. What a page doesn't use isn't in the binary, so there is no need to pick; to do it anyway:

```rust
import { btn, input } from "ruvi:kit";
import "ruvi:kit/buttons";
```

## Change one, or make your own

Each is a file like one of yours, in [`crates/ruvi-build/kit`](../crates/ruvi-build/kit/kit.rui). Copy it to `ui/components/`, change it and import it: a component of yours with the same name takes the kit's place. [Components](guide.md#files-and-components) in the guide says how to write one.

## Not there yet

What you may miss if you come from Quasar:

- **Date and time**: a calendar without a field around it, and other calendars than the Gregorian one.
- **Larger parts**: an editor, and a video player ([why](guide.md#scroll-areas-and-images)).
- A `<scroll>` inside a `v-for`.
