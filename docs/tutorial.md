# Build your first app

You will build a small app that answers one question: where did the money go? It takes four steps, and what you have after each runs right here on the page.

[Preview: What you will have at the end](../site/live/demos/tutorial/tutorial-4-app.rui)

You need to know a little HTML. Knowing Vue helps, and the Rust in here is short.

## Before you start

Install [Rust](https://rustup.rs) 1.90 or newer, then make an app:

```sh
cargo install ruvi-cli
ruvi new money
cd money
ruvi dev
```

A window opens with a to-do list. Leave it open: whenever you save a file, `ruvi dev` shows the change. On Windows, use `cargo run` for now, and start it again after a change.

The app is in the folder `ui`. In this tutorial you only need `ui/app.rui`. Delete all that is in it.

## Step 1: Show something

Put this in `ui/app.rui` and save.

[File: Step 1](../site/live/demos/tutorial/tutorial-1-page.rui)

- **`<import src="ruvi:kit" />`** brings in the [components](components.md), like `<btn>`.
- **`<template>`** is what the window shows.
- **`<col>`** puts things below each other, and **`<row>`** beside each other. Most pages are rows in columns.
- **`class`** says how it looks, in Tailwind's words: `p-6` is space inside, `gap-3` space between, `text-2xl` a large text.

> **Try it:** add a second `<btn label="Train, €8" />` in the row.

## Step 2: Make it react

The button does nothing yet. An app needs to remember something and change it. That is a **store**: a Rust struct in `<rscript>`.

[File: Step 2](../site/live/demos/tutorial/tutorial-2-state.rui)

- **The store** is called `Page`, so the template calls it `page`. `#[derive(ruvi::Store)]` makes it one.
- **A method with `&mut self` is an action.** `@click="page.coffee"` runs it. You change the field, and ruvi draws what shows it again. There is nothing else to call.
- **`{{ ... }}`** shows a value. `fixed(page.total, 2)` writes it with two decimals.
- **`v-if`** shows something only while it is true: there is no "Start over" before the first coffee.

> **Try it:** write an action `train` that adds 8, for your second button.

## Step 3: A list, and a field to fill it

One number isn't much of an answer. Now the app remembers every expense, and you can type your own.

[File: Step 3](../site/live/demos/tutorial/tutorial-3-list.rui)

- **`Vec<Expense>`** is the list. What is in a list is a struct with `#[derive(ruvi::Item)]`, and `max` is how many rows the page has room for.
- **`v-for="(e, i) in page.spent"`** makes a row for each one. `i` is its number, for `remove(i)`.
- **`v-model="page.what"`** ties the input to a field, both ways: typing changes it, and when `add` empties it, the input is empty.
- **`@submit`** runs on Enter.
- **`total` takes `&self`**, so it is not an action but a value. It is shown like a field and is always right, as it is worked out from the list.
- **`init`** runs once, when the app starts.

> **Try it:** remove all rows. The text with `v-if` tells what an empty list means, which is kinder than an empty window.

## Step 4: Make it nice to use

The app works. Now it gets a budget, kinds, and a layout that fits a phone and a desktop.

[File: Step 4](../site/live/demos/tutorial/tutorial-4-app.rui)

- **`<card>`**, **`<linear-progress>`**, **`<btn-toggle>`** and **`<slider>`** are [components](components.md). They bring their look, the keyboard and dark mode along.
- **`grid grid-cols-1 md:grid-cols-2`** is one column, or two where the window is at least 768 pixels wide. Use the arrows in the corner of the example and pick **Phone** to see it change.
- **`:color="page.left < 0 ? $negative : $muted"`**: with a `:` in front, a value is worked out. `$negative` is a [color of the theme](theming.md), so it is right in light and in dark mode.
- **`aria-label`** names what has no text on it, for people who use a screen reader.

> **Try it:** spend more than 100 euros.

## Check that it works

ruvi can use your app without a window. Put this in `tests/app.rs`, and delete `tests/components.rs`, which tests the to-do list:

```rust
use money::ui;
use ruvi::testing::Screen;

#[test]
fn what_i_type_is_in_the_list() {
    let mut s = Screen::new(ui::UiState::new());
    s.click("What was it?");
    s.type_text("Museum");
    s.click("Add");
    assert!(s.shows("Museum"));
    // Nothing cut off, unreadable or out of reach.
    s.check();
}
```

```sh
cargo test
```

## Give it to someone

```sh
cargo build --release
```

The app is one file, `target/release/money`. It needs nothing else, not even Rust. [Shipping](shipping.md) tells how to give it an icon and a name in the menu.

## Where to go now

| You want to | Read |
| --- | --- |
| see what else can be made | [Showcase](showcase.md) |
| split the app into files | [Your project](projects.md) and [your own components](own-components.md) |
| keep the data when the app closes | [Saved settings](helpers.md) |
| pick a component | [All components](components.md) |
| use your own colors and font | [Your look](theming.md) |
| find out why something isn't right | [Dev tools](devkit.md) |
