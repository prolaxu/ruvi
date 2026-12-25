# Expansion item

A row that opens to show more. Each one keeps its own state, also in a `v-for`. `default-opened` opens it at the start.

[Example: Open for more](../../site/live/demos/lists/expansion-item-basic.rui)

## One at a time

With a `v-model`, the page has the state. Written in its two halves, one value says which of them is open.

[Example: One at a time](../../site/live/demos/lists/expansion-item-model.rui)

## A header of your own

`<template #header>` takes the place of the icon and the texts; `expand-icon` and `expanded-icon` change the arrow.

[Example: A header of your own](../../site/live/demos/lists/expansion-item-header.rui)

## API

[API: expansion-item](../../crates/ruvi-build/kit/lists/expansion-item.rui)
