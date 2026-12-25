# Chip

A small piece of information that can be picked or removed: tags, filters, people.

## Basic

[Example: Chips](../../site/live/demos/display/chip-basic.rui)

## Sizes

[Example: Sizes](../../site/live/demos/display/chip-sizes.rui)

## Filters

A click sends `click`; `selected` shows whether it is on, and `icon-selected` is its icon while it is.

[Example: Filters](../../site/live/demos/display/chip-filter.rui)

## Remove

`removable` adds a button that sends `remove`. The chip doesn't go away by itself: your store takes it off the list. With `v-model`, bound to a `bool`, it does.

[Example: Remove and bring back](../../site/live/demos/display/chip-remove.rui)

## API

[API: chip](../../crates/ruvi-build/kit/display/chip.rui)
