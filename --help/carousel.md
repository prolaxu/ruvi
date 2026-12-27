# Carousel

Several slides in one place, one of them shown at a time. Each `<carousel-slide>` has a `name`, and the `v-model` of the `<carousel>` is the name of the one that is shown. Without a `v-model` it begins with the first.

<div class="demo" data-demo="carousel-basic" data-title="Slides" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/carousel-basic.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "plan")]
    pub slide: String,
}
</rscript>

<template title="Slides" height="320">
    <col class="p-6 gap-4">
        <carousel v-model="page.slide" arrows navigation infinite swipeable padding :height="220" class="bg-surface">
            <carousel-slide name="plan">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="edit" class="text-4xl text-primary" />
                    <text class="text-lg font-semibold">Plan</text>
                    <text class="text-sm text-muted text-center">Write down what you want to do.</text>
                </col>
            </carousel-slide>
            <carousel-slide name="build">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="build" class="text-4xl text-warning" />
                    <text class="text-lg font-semibold">Build</text>
                    <text class="text-sm text-muted text-center">One small piece after the other.</text>
                </col>
            </carousel-slide>
            <carousel-slide name="share">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="share" class="text-4xl text-positive" />
                    <text class="text-lg font-semibold">Share</text>
                    <text class="text-sm text-muted text-center">Show it to somebody.</text>
                </col>
            </carousel-slide>
        </carousel>
        <text class="text-sm text-muted">{{ 'Now at: ' + page.slide }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Slides" height="320">
    <col class="p-6 gap-4">
        <carousel v-model="page.slide" arrows navigation infinite swipeable padding :height="220" class="bg-surface">
            <carousel-slide name="plan">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="edit" class="text-4xl text-primary" />
                    <text class="text-lg font-semibold">Plan</text>
                    <text class="text-sm text-muted text-center">Write down what you want to do.</text>
                </col>
            </carousel-slide>
            <carousel-slide name="build">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="build" class="text-4xl text-warning" />
                    <text class="text-lg font-semibold">Build</text>
                    <text class="text-sm text-muted text-center">One small piece after the other.</text>
                </col>
            </carousel-slide>
            <carousel-slide name="share">
                <col class="h-full gap-2 justify-center items-center">
                    <icon name="share" class="text-4xl text-positive" />
                    <text class="text-lg font-semibold">Share</text>
                    <text class="text-sm text-muted text-center">Show it to somebody.</text>
                </col>
            </carousel-slide>
        </carousel>
        <text class="text-sm text-muted">{{ 'Now at: ' + page.slide }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "plan")]
    pub slide: String,
}
```

</div>

</div>

`arrows` and `navigation` are the buttons at its sides and a dot for each slide; `padding` keeps what is on the slides clear of them. With `infinite` it goes round, `swipeable` lets a finger or the mouse push a slide away, and `vertical` goes up and down. `transition` is `slide`, `fade` or `none`.

## Pictures

`img-src` fills a slide with a picture, and `thumbnails` shows a small one for each instead of a dot. `autoplay="5"` goes on every five seconds, or back with a number below 0. It waits while the pointer or the keyboard is in the carousel and while nobody can see it, and it stays where it is for people who ask their system for less motion.

<div class="demo" data-demo="carousel-pictures" data-title="Pictures" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/carousel-pictures.rui">
<div class="demo-stage" style="height:370px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Pictures" height="370">
    <col class="p-6">
        <carousel thumbnails arrows infinite swipeable autoplay="5" transition="fade" :height="320" aria-label="Holidays">
            <carousel-slide name="hills" img-src="../../pictures/hills.jpg" img-alt="Hills in the evening" />
            <carousel-slide name="lake" img-src="../../pictures/lake.jpg" img-alt="A lake below mountains" />
            <carousel-slide name="night" img-src="../../pictures/night.jpg" img-alt="The moon over the hills" />
        </carousel>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pictures" height="370">
    <col class="p-6">
        <carousel thumbnails arrows infinite swipeable autoplay="5" transition="fade" :height="320" aria-label="Holidays">
            <carousel-slide name="hills" img-src="../../pictures/hills.jpg" img-alt="Hills in the evening" />
            <carousel-slide name="lake" img-src="../../pictures/lake.jpg" img-alt="A lake below mountains" />
            <carousel-slide name="night" img-src="../../pictures/night.jpg" img-alt="The moon over the hills" />
        </carousel>
    </col>
</template>
```

</div>

</div>

## Controls of your own

What is in `#control` is on top of the slides. It gets `index`, from 0 on, and `count`. With an `id`, here `said`, a click anywhere on the page can run `said.next`, `said.previous` and `said.go(0)`.

<div class="demo" data-demo="carousel-control" data-title="Controls of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/carousel-control.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Quote {
    pub by: String,
    pub text: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 5)]
    pub quotes: Vec<Quote>,
}

impl Page {
    pub fn init(&mut self) {
        let all = [
            ("Ada", "It does what I expect, the first time."),
            ("Bo", "I moved three apps over in a week."),
            ("Cleo", "My laptop's fan is quiet again."),
        ];
        self.quotes = all.map(|(by, text)| Quote { by: by.into(), text: text.into() }).into();
    }
}
</rscript>

<template title="Controls of your own" height="280">
    <col class="p-6 gap-3">
        <carousel id="said" vertical swipeable :height="180" class="bg-surface">
            <carousel-slide v-for="q in page.quotes" :name="q.by">
                <col class="h-full gap-2 justify-center">
                    <text class="text-lg">{{ q.text }}</text>
                    <text class="text-sm text-muted">{{ q.by }}</text>
                </col>
            </carousel-slide>
            <template #control="{ index, count }">
                <row class="absolute right-3 bottom-3 w-fit gap-2 items-center">
                    <text class="text-sm text-muted">{{ (index + 1) + ' of ' + count }}</text>
                    <btn icon="expand_less" round dense flat :disable="index == 0" aria-label="Before" @click="said.previous" />
                    <btn icon="expand_more" round dense flat :disable="index == count - 1" aria-label="After" @click="said.next" />
                </row>
            </template>
        </carousel>
        <btn label="Start over" flat dense @click="said.go(0)" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Controls of your own" height="280">
    <col class="p-6 gap-3">
        <carousel id="said" vertical swipeable :height="180" class="bg-surface">
            <carousel-slide v-for="q in page.quotes" :name="q.by">
                <col class="h-full gap-2 justify-center">
                    <text class="text-lg">{{ q.text }}</text>
                    <text class="text-sm text-muted">{{ q.by }}</text>
                </col>
            </carousel-slide>
            <template #control="{ index, count }">
                <row class="absolute right-3 bottom-3 w-fit gap-2 items-center">
                    <text class="text-sm text-muted">{{ (index + 1) + ' of ' + count }}</text>
                    <btn icon="expand_less" round dense flat :disable="index == 0" aria-label="Before" @click="said.previous" />
                    <btn icon="expand_more" round dense flat :disable="index == count - 1" aria-label="After" @click="said.next" />
                </row>
            </template>
        </carousel>
        <btn label="Start over" flat dense @click="said.go(0)" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Quote {
    pub by: String,
    pub text: String,
}

#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 5)]
    pub quotes: Vec<Quote>,
}

impl Page {
    pub fn init(&mut self) {
        let all = [
            ("Ada", "It does what I expect, the first time."),
            ("Bo", "I moved three apps over in a week."),
            ("Cleo", "My laptop's fan is quiet again."),
        ];
        self.quotes = all.map(|(by, text)| Quote { by: by.into(), text: text.into() }).into();
    }
}
```

</div>

</div>

The slides are right in the `<carousel>`: written out, with `v-if`, or by a `v-for` over a list, where `name` and `img-src` are fields of the item. That is how it knows which there are, so a component of yours that has a `<carousel-slide>` inside doesn't count as one. There can be 40.

Only the slide that is shown is laid out and drawn. What doesn't fit on it is cut off: put a `<scroll class="h-full">` in it if there can be more.

## Keys

| Key | |
| --- | --- |
| Left, Right | The slide before or after, while something in the carousel has the focus. |
| Up, Down | The same in a `vertical` one. |

To a screen reader it is a group with the name from `aria-label`, each slide is "Slide 2 of 5", and that is also said when it changes, unless it goes by itself.

## API

### `<carousel>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | none | The `name` of the slide that is shown. The first one without it. |
| `height` | number | `400` | How high it is, in pixels. |
| `transition` | text | `slide` | How one slide makes room for the next: `slide`, `fade` or `none`. |
| `vertical` | yes or no | no | The slides go up and down, not left and right. |
| `infinite` | yes or no | no | After the last slide comes the first, and before the first the last. |
| `swipeable` | yes or no | no | A finger or the mouse can push a slide away. |
| `autoplay` | number | `0` | The seconds each slide stays before the next comes by itself; less than 0 goes backwards. It waits while the pointer or the keyboard is in it, and for people who want less motion it never does. |
| `arrows` | yes or no | no | Buttons to the slides before and after. |
| `navigation` | yes or no | no | A dot for each slide, to go to it. |
| `navigation-position` | text | none | Where the dots or the thumbnails are: `top`, `bottom`, `left` or `right`. Else at the bottom, or at the right of a `vertical` one. |
| `thumbnails` | yes or no | no | A small picture for each slide, its `img-src`, instead of a dot. |
| `padding` | yes or no | no | What is on the slides stays clear of the arrows and the dots. |
| `control-color` | color | `#ffffff` | The color of the arrows and the dots. |
| `control-background` | color | `#00000080` | What is behind them. |
| `prev-icon` | text | none | The icon of the button to the slide before. |
| `next-icon` | text | none | The icon of the button to the next slide. |
| `aria-label` | text | none | What a screen reader calls it. |

| Event | When |
| --- | --- |
| `@transition` | Another slide has come all the way. |

What is inside it is its content; it also has the slots `#control`.

### `<carousel-slide>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `name` | text | **needed** | What the `v-model` of the `<carousel>` is while this one is shown. |
| `img-src` | text | none | A picture that fills it. |
| `img-alt` | text | none | What a screen reader says of that picture. |
| `transition` | text | `slide` | How it comes, if not as the others: `slide`, `fade` or `none`. If not given, that of the `<carousel>` around it. |
| `vertical` | yes or no | no | It moves up and down, not to the side. If not given, that of the `<carousel>` around it. |
| `padding` | yes or no | no | Keeps its content away from the controls. If not given, that of the `<carousel>` around it. |
| `arrows` | yes or no | no | There are arrows to keep away from. If not given, that of the `<carousel>` around it. |
| `navigation` | yes or no | no | There are dots to keep away from. If not given, that of the `<carousel>` around it. |
| `thumbnails` | yes or no | no | There are small pictures to keep away from. If not given, that of the `<carousel>` around it. |
| `navigation-position` | text | none | The side the dots are at. If not given, that of the `<carousel>` around it. |

What is inside it is its content.
