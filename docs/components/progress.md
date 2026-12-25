# Progress

How much of something is done, as a bar or a ring. `value` goes from 0 to 1; what is outside of that is cut off.

[Example: How far it is](../../site/live/demos/feedback/progress-basic.rui)

## Bars

`buffer` is a second, lighter value, for what is loaded but not played yet. Use `indeterminate` while nobody knows how much there is.

[Example: Bars](../../site/live/demos/feedback/progress-linear.rui)

## Rings

`min` and `max` change what a full ring is. `show-value` writes the percent in the middle; what is inside the ring goes there too.

[Example: Rings](../../site/live/demos/feedback/progress-circular.rui)

## API

[API: linear-progress](../../crates/ruvi-build/kit/feedback/linear-progress.rui)

[API: circular-progress](../../crates/ruvi-build/kit/feedback/circular-progress.rui)
