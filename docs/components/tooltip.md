# Tooltip

A few words about the element it is in, shown while the pointer or the keyboard is on it, and after a long press with a finger. Nothing on the page says that it is there, so don't put anything in it that one has to know.

[Example: Point at a button](../../site/live/demos/feedback/tooltip-basic.rui)

It is above its box, or on another `side`, and goes to the other one when there is no room. More than a line of text goes inside it; that has colors of its own, so give it one that fits, like `text-bg`.

[Example: On every side](../../site/live/demos/feedback/tooltip-sides.rui)

`anchor` says the same in Quasar's words: `top`, `bottom` or `center`, and then `left`, `middle` or `right`.

## When it shows

With a `delay`, in milliseconds, it waits until the pointer has rested on its box, unless another one shows already. With a `hide-delay` it stays a little longer. A click, Escape, typing and scrolling take it away. A long press that shows it is no click.

[Example: When it shows](../../site/live/demos/feedback/tooltip-delay.rui)

With `v-model`, or `:model`, it shows as long as that is true, also without the pointer: for a first look around the app. `@open` and `@close` run when it came and when it went.

## API

[API: tooltip](../../crates/ruvi-build/kit/overlays/tooltip.rui)
