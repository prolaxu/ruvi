# Carousel

Several slides in one place, one of them shown at a time. Each `<carousel-slide>` has a `name`, and the `v-model` of the `<carousel>` is the name of the one that is shown. Without a `v-model` it begins with the first.

[Example: Slides](../../site/live/demos/display/carousel-basic.rui)

`arrows` and `navigation` are the buttons at its sides and a dot for each slide; `padding` keeps what is on the slides clear of them. With `infinite` it goes round, `swipeable` lets a finger or the mouse push a slide away, and `vertical` goes up and down. `transition` is `slide`, `fade` or `none`.

## Pictures

`img-src` fills a slide with a picture, and `thumbnails` shows a small one for each instead of a dot. `autoplay="5"` goes on every five seconds, or back with a number below 0. It waits while the pointer or the keyboard is in the carousel and while nobody can see it, and it stays where it is for people who ask their system for less motion.

[Example: Pictures](../../site/live/demos/display/carousel-pictures.rui)

## Controls of your own

What is in `#control` is on top of the slides. It gets `index`, from 0 on, and `count`. With an `id`, here `said`, a click anywhere on the page can run `said.next`, `said.previous` and `said.go(0)`.

[Example: Controls of your own](../../site/live/demos/display/carousel-control.rui)

The slides are right in the `<carousel>`: written out, with `v-if`, or by a `v-for` over a list, where `name` and `img-src` are fields of the item. That is how it knows which there are, so a component of yours that has a `<carousel-slide>` inside doesn't count as one. There can be 40.

Only the slide that is shown is laid out and drawn. What doesn't fit on it is cut off: put a `<scroll class="h-full">` in it if there can be more.

## Keys

| Key | |
| --- | --- |
| Left, Right | The slide before or after, while something in the carousel has the focus. |
| Up, Down | The same in a `vertical` one. |

To a screen reader it is a group with the name from `aria-label`, each slide is "Slide 2 of 5", and that is also said when it changes, unless it goes by itself.

## API

[API: carousel](../../crates/ruvi-build/kit/display/carousel.rui)

[API: carousel-slide](../../crates/ruvi-build/kit/display/carousel-slide.rui)
