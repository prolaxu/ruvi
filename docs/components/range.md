# Range

A slider with two ends, for "from" and "to". The keys of a [slider](slider.md) move the end that was dragged last, and Space goes to the other. It has two models, `v-model:lo` and `v-model:hi`.

[Example: From and to](../../site/live/demos/inputs/range-basic.rui)

## Moved as a whole

With `drag-range`, a drag between the knobs moves both. `min-range` and `max-range` limit how far they are apart.

[Example: Moved as a whole](../../site/live/demos/inputs/range-more.rui)

## Marks, and upright

`markers`, `marker-labels`, `marks`, `label-always` and `snap` are those of a [slider](slider.md#marks). A `vertical` one is as tall as its `length`, with the higher number at the top.

[Example: Marks, and upright](../../site/live/demos/inputs/range-marks.rui)

## API

[API: range](../../crates/ruvi-build/kit/sliders/range.rui)
