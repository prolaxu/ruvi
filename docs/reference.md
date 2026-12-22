# Reference

Every element, attribute, event and key. The [guide](guide.md) explains how they fit together.


## Elements

| Element | Meaning |
| --- | --- |
| `<col>` | Stacks children top to bottom. |
| `<row>` | Stacks children left to right. Children without a width share the space left over. With `wrap="true"`, children move to a new line when they no longer fit at their `min-width`. |
| `<box>` | A column that draws itself: background, border, corner radius, shadow. A `row` or `col` also draws itself if it has `bg`, `shadow`, `border` or `id`. |
| `<text>` | Text, with `{{ expr }}` for values. It wraps when it doesn't fit, unless `whitespace-nowrap`; `text-center` centers the lines then. |
| `<icon name="search">` | An icon from the built-in set (Font Awesome 4.7, plus Material names). |
| `<img src="...">` | A PNG or JPEG picture. |
| `<scroll>` | A column with a `height`, or a `max-height`, whose content scrolls. It can hold other `<scroll>`s. |
| `<overlay>` | Content on top of the page: dialogs, drawers, menus, tooltips. Never wider than the window; `position="anchor"` opens above its parent when there is no room below. |
| `<slot/>` | In a component: the children it was given. |
| `<my-component>` | A component, with its props as attributes and its events as `@event`. |

Every element also takes `v-if`, `v-else-if`, `v-else` and `v-for`.

## Components

| In a component's `<rscript>` | Means |
| --- | --- |
| `#[derive(rui::Props)] struct Props { ... }` | Its props, one per field. `String` is text, `f32` and other numbers a number, `bool` a flag (default `false`), `rui::Color` a color or token. |
| `#[rui(default = "...")]` on a prop | Its default; without one (and not a `bool`), the prop must be given. |
| `#[derive(rui::Emits)] enum Emits { ... }` | Its events, one per variant: `ValueChanged` is `@value-changed`, sent with `$emit('value-changed')`. `Picked(i32)` carries a value: `$emit('picked', id)`, read as `$event` in the handler. |
| `#[derive(rui::Store)] struct ...` | Its own state, used by bare name; a copy per use, and per `v-for` row. |

The short forms, `props="label tone=$accent"` and `emits="confirmed"` on the `<template>` or `<component>`, mean the same; a component uses one form or the other.

## Layout attributes

These go on `row`, `col` and `box`, or in a `<class>`. Attributes on the element override its class.

| Attribute | Values |
| --- | --- |
| `width` | `fill` (default: the available width; flexible in a row), `fit` (as wide as the content, but no wider than there is room for if it can wrap), a number, `50%`, or bound: `:width="x"`, `:width="x + '%'"`. |
| `min-width`, `max-width` | Numbers. In a wrapping row, `min-width` is where the element wraps; it never pushes content past the window edge. |
| `height` | Default: the content height. Also a number, `:height="x"`, or `fill`: a share of the parent's leftover height, and at least the content. |
| `min-height` | Number. Content shorter than it is lined up in it by `justify` / `align`. |
| `max-height` | On a `<scroll>`: a number, or `screen`. |
| `overflow` | `hidden` cuts everything inside off at the rounded edge. |
| `child-radius` | The corner radius of its children, over their own: `*:rounded-none`. |
| `padding`, `margin` | 1–4 numbers, as in CSS. |
| `gap` | Space between children. |
| `justify` | Main axis: `start`, `center`, `end`, `between`. |
| `align` | Cross axis: `start`, `center`, `end`. |
| `wrap` | `true` on a `<row>`. |

## Style attributes

| Attribute | Values |
| --- | --- |
| `bg` | `#hex`, `$color`, `$gradient`, `linear(#a, #b)`, `transparent`, or bound: `:bg="on ? $accent : transparent"`. |
| `border` | `width color`, like `1 #334155` or `1 $line`, or bound: `:border="on ? '2 ' + color : 'none'"`. |
| `radius` | Corner radius. |
| `shadow` | `x y blur color`, `$shadow`, or `none`. |
| `transition` | Milliseconds. State changes ease instead of jumping. |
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
| `ripple` | A color, `true`, or `none`. |
| `@click` | An action: `store.name`, or `store.name(i)` inside `v-for`. See [Stores](guide.md#stores-are-rust). |
| `:disabled` | A condition: while it is true, `@click` and `@drag` do nothing. |

An interactive box with an `id` or `@click` is clickable. By default it presses to 0.97 scale, ripples, shows a pointer cursor, and is reachable with Tab. Hover changes take 160 ms unless `transition` says otherwise.

## Text

`<text>` takes:

- `size`
- `color`: `#hex`, `$color`, or bound: `:color="..."`
- `weight`: `normal`, `medium`, `semibold`, `bold`, or 100–900
- `id` and `class`

A weight the font doesn't have falls back to the nearest one it does, as in CSS. Colors are sRGB: `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.

## Generated API

| From | You get |
| --- | --- |
| the main `<template>` | `ui::WINDOW` and `ui::UiState::new()` |
| a store `Notes` | a `pub notes: Notes` field on `UiState` |
| a `Vec` field `all` | `Notes::ALL_MAX` |
| `<color>` tokens | `ui::colors::NAME`, as `[f32; 4]` |
| an `id` | `ui::BOX_ID` / `ui::TEXT_ID` (outside lists) |
| `v-model` fields | `ui.focus(Some("notes.title"))`, `ui.focused_input()` |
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

With `rui::launch`, each of these calls the `App` method of the same name. `view` is called after `start`, `tick`, `click` and `key`; `@click` actions run before `click`.

## Keyboard

| Key | Action |
| --- | --- |
| Tab / Shift+Tab | Move focus. The focus ring appears only when you use the keyboard. |
| Enter / Space | Activate the focused element. |
| Esc | Hide the focus ring. Once it is hidden, Esc goes to your app. |
| Arrows, Home / End, Ctrl+A/C/X/V | Move the caret and edit, in a text field. |
| Page Up / Page Down / Home / End | Scroll. |
