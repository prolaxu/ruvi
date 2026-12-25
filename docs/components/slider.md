# Slider

Picks a number by dragging. The arrow keys move it by a `step`, Page Up and Page Down by a tenth, and Home and End to the ends.

[Example: Sliders](../../site/live/demos/inputs/slider-basic.rui)

## Limits, direction and size

`inner-min` and `inner-max` keep the value within a part of the track. `@change` runs when the knob is let go or a key moved it, for what shouldn't be done at every step of a drag.

[Example: Limits, direction and size](../../site/live/demos/inputs/slider-more.rui)

## Upright

A `vertical` slider is as tall as its `length`.

[Example: Upright](../../site/live/demos/inputs/slider-vertical.rui)

## API

[API: slider](../../crates/ruvi-build/kit/sliders/slider.rui)
