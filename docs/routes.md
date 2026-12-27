# Pages and routes

An app with several pages gives each one a path, like `/orders`. A menu goes to a path, `<route>` shows the page for it, and there is a way back. You know this from Vue Router; here it is one import.

[Example: Pages with a menu](../site/live/demos/navigation/route-basic.rui)

## Give each page a path

```html
<rscript>
import "ruvi:kit";
import "ruvi:route";
import { home-page, orders-page, order-page } from "pages";
</rscript>

<template title="My shop" bg="$bg">
    <layout>
        <template #left>
            <item to="/"><text>Home</text></item>
            <item to="/orders"><text>Orders</text></item>
        </template>
        <route path="/"><home-page /></route>
        <route path="/orders"><orders-page /></route>
        <route path="/orders/:id"><order-page :id="id" /></route>
        <route path="*"><text>There is no such page.</text></route>
    </layout>
</template>
```

- The app starts at `/`.
- A `<route>` adds no element of its own: what is in it takes its place.
- Of the `<route>`s right after each other, the first that fits shows. Put `/orders/new` before `/orders/:id`.

| `path` | Shows at |
| --- | --- |
| `/orders` | `/orders` |
| `/orders/:id` | `/orders/7`, and `id` is `'7'` in it. It is text. |
| `/orders/*` | `/orders` and everything below it |
| `*` | Everything that no `<route>` before it took |

A page that has pages of its own is a `<route path="/settings/*">` with more `<route>`s in it, each with its whole path.

## Go to a page

| Write | For |
| --- | --- |
| `<item to="/orders">` | A menu. The item is highlighted while that page is open, or one below it. |
| `<btn label="Orders" to="/orders" />` | A button. |
| `<row :to="'/orders/' + o.id">` | Any element that takes `@click`. That runs first. |
| `<tab v-model="route.path" name="/orders" label="Orders" />` | [Tabs](components/tabs.md). |
| `@click="shop.save; route.go('/orders')"` | After something else. |

A `to` that no `<route>` is for is an error when you build the app, if the path is written out.

## The way back

| | |
| --- | --- |
| `route.path` | Where the app is. You can set it. |
| `route.go('/orders')` | Goes there. |
| `route.replace('/orders')` | Goes there and leaves this page out of the way back, like after a login. |
| `route.back`, `route.forward` | One page back, and forth again. |
| `route.can_back`, `route.can_forward` | Whether there is one: `:disable="!route.can_back"`. |
| `on_route('/orders')` | Whether that page is open, or one below it. |

It remembers 100 pages. For the usual keys, write them on the outermost element:

```html
<col @keydown.alt.left="route.back" @keydown.alt.right="route.forward">
```

Not there yet: the back button of a mouse, of Android and of a browser don't go back by themselves, and on a web page the address doesn't change with the path.

## In Rust

`route` is a [store](state.md) like your own ones, so it is a field of `UiState`:

```rust
let mut ui = ui::UiState::new();
ui.route.replace("/orders/7"); // where the app starts
```

A store can't reach another one. To go somewhere from an action, call both in the template, `@click="shop.save; route.go('/orders')"`, or do it where you [handle events](app-events.md).

In a [test](testing.md), look at `screen.ui().route.path` after a click.
