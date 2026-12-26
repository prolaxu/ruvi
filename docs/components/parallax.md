# Parallax

A picture behind its content that scrolls slower than the page.

[Example: Scroll it](../../site/live/demos/layout/parallax-basic.rui)

It goes by the `<scroll>` it is in, or by the page. `speed` is how much slower the picture goes: with 0 it goes with the page. The picture fills a place half as high again as the parallax at most, so one that is wide and not very high loses something at its sides.

What is inside is in the middle, on top of the picture. Give text a background of its own, so that it can be read on any part of it.

For an effect of your own, use `@scroll`: `$event.at` is how far an element is below the top of what shows.

## API

[API: parallax](../../crates/ruvi-build/kit/layout/parallax.rui)
