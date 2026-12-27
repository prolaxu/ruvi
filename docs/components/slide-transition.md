# Slide transition

Content that opens and closes in its height, while what is below it makes room.

[Example: Open and close](../../site/live/demos/layout/slide-transition-basic.rui)

`:show` opens and closes it. While it is closed, what is in it isn't there and costs nothing; `@hidden` runs when it is gone, `@shown` when it is all the way open. If its content gets higher later, it does too, at once. A page that begins with it open shows it so, unless it has `appear`. For people who want less motion it opens and closes at once. It cuts off what is outside of it, so a shadow in it needs some padding around.

For a line to click that opens something there is [expansion item](expansion-item.md).

## API

[API: slide-transition](../../crates/ruvi-build/kit/layout/slide-transition.rui)
