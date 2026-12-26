# Slider

Picks a number by dragging. The arrow keys move it by a `step`, Page Up and Page Down by a tenth, and Home and End to the ends.

[Example: Sliders](../../site/live/demos/inputs/slider-basic.rui)

## Marks

`markers="20"` puts a mark at every 20 from `min` on, and `marker-labels` their numbers. For marks of your own, `:marks` takes a list whose items have a `value` and a `label`. `label-always` shows the number, or `label-value`, in a bubble at the knob.

A drag goes from step to step. With `:snap="false"` the knob follows the pointer, and goes to the nearest step when it is let go; the value is always at a step.

[Example: Marks](../../site/live/demos/inputs/slider-marks.rui)

## Limits, direction and size

`inner-min` and `inner-max` keep the value within a part of the track. `@change` runs when the knob is let go or a key moved it, for what shouldn't be done at every step of a drag.

[Example: Limits, direction and size](../../site/live/demos/inputs/slider-more.rui)

## Upright

A `vertical` slider is as tall as its `length`.

[Example: Upright](../../site/live/demos/inputs/slider-vertical.rui)

## API

[API: slider](../../crates/ruvi-build/kit/sliders/slider.rui)
