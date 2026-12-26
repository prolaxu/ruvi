# Knob

A number on a ring, picked by turning it.

## Basic

Drag round it, or click a place on it. `show-value` writes the number in the middle, and `label` under it says what it is for.

[Example: Knobs](../../site/live/demos/inputs/knob-basic.rui)

It stops at both ends: a drag past the top doesn't jump from the largest number to the smallest. `@change` runs when it is let go or a key moved it; `@drag-value` at each step of a drag, with the number.

## Limits, start and content

The ring goes from `min` to `max`. `inner-min` and `inner-max` keep the number within a part of it. `angle` turns the start, in degrees from the top, and `reverse` fills it the other way.

What it holds is shown in the middle, instead of the number.

[Example: Limits, start and content](../../site/live/demos/inputs/knob-more.rui)

`size`, `thickness` and `font-size` are in pixels.

## Keyboard and wheel

| Key | |
| --- | --- |
| Right, Up | A `step` more. |
| Left, Down | A `step` less. |
| Page Up, Page Down | A tenth of the way. |
| Home, End | The smallest and the largest. |

The wheel turns it by steps too, but only once it was clicked or reached with Tab. Else a page that scrolls under the pointer would change it.

For how far something is, without a way to change it, there is [circular-progress](progress.md).

## API

[API: knob](../../crates/ruvi-build/kit/sliders/knob.rui)
