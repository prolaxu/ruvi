# Date

Picks a day from a calendar. The value is text like `2026-03-09`, which sorts by itself and is easy to save. What is no date counts as none.

A click on the month's name shows the months of the year, and another one the years. In the calendar, the arrow keys go from day to day, Page Up and Page Down from month to month and, with Shift, from year to year. Enter picks.

<div class="demo" data-demo="date-basic" data-title="A day" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/date-basic.rui">
<div class="demo-stage" style="height:440px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09")]
    pub leaves: String,
}
</rscript>

<template title="A day" height="440">
    <col class="p-6 gap-3">
        <date v-model="page.leaves" label="Leaving" />
        <text class="text-sm text-muted">The store has "{{ page.leaves }}"</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A day" height="440">
    <col class="p-6 gap-3">
        <date v-model="page.leaves" label="Leaving" />
        <text class="text-sm text-muted">The store has "{{ page.leaves }}"</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09")]
    pub leaves: String,
}
```

</div>

</div>

## Only some days

`min` and `max` are the first and the last day that can be picked. Weeks start on Monday, unless `first-day-of-week` says otherwise: 0 is Sunday.

<div class="demo" data-demo="date-limits" data-title="Only some days" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/date-limits.rui">
<div class="demo-stage" style="height:500px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09")]
    pub leaves: String,
}
</rscript>

<template title="Only some days" height="500">
    <col class="p-6 gap-3">
        <date v-model="page.leaves" label="Leaving" min="2026-02-20" max="2026-04-10" first-day-of-week="0"
              clearable hint="From 20 February to 10 April" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Only some days" height="500">
    <col class="p-6 gap-3">
        <date v-model="page.leaves" label="Leaving" min="2026-02-20" max="2026-04-10" first-day-of-week="0"
              clearable hint="From 20 February to 10 April" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09")]
    pub leaves: String,
}
```

</div>

</div>

## A range, or several days

With `range`, two clicks pick all days from one to another. The value is then `2026-03-09/2026-03-12`, and one day alone if both are the same. It changes with the second click.

With `multiple`, a click adds a day and another one takes it away: `2026-03-04,2026-03-18`. The days are always in order. Both together pick several ranges, `2026-03-01/2026-03-05,2026-03-20`; those that touch become one.

`split('/')` and `split(',')` take it apart in Rust.

<div class="demo" data-demo="date-range" data-title="A range, or several days" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/date-range.rui">
<div class="demo-stage" style="height:560px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09/2026-03-12")]
    pub stay: String,
    #[ruvi(default = "2026-03-04,2026-03-18")]
    pub lessons: String,
    #[ruvi(default = "2026-03-06,2026-03-20/2026-03-22")]
    pub holidays: String,
}

impl Page {
    /// `2026-03-09/2026-03-12` is text: the two days are on both sides of `/`.
    pub fn arrival(&self) -> &str {
        self.stay.split('/').next().unwrap_or_default()
    }

    pub fn how_many(&self) -> usize {
        self.lessons.split(',').filter(|d| !d.is_empty()).count()
    }
}
</rscript>

<template title="A range, or several days" height="560">
    <col class="p-6 gap-3">
        <date v-model="page.stay" label="Stay" range />
        <text class="text-sm text-muted">Arriving on {{ page.arrival }}</text>
        <date v-model="page.lessons" label="Lessons" multiple today-btn :events="page.holidays" />
        <text class="text-sm text-muted">{{ page.how_many }} lessons</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A range, or several days" height="560">
    <col class="p-6 gap-3">
        <date v-model="page.stay" label="Stay" range />
        <text class="text-sm text-muted">Arriving on {{ page.arrival }}</text>
        <date v-model="page.lessons" label="Lessons" multiple today-btn :events="page.holidays" />
        <text class="text-sm text-muted">{{ page.how_many }} lessons</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "2026-03-09/2026-03-12")]
    pub stay: String,
    #[ruvi(default = "2026-03-04,2026-03-18")]
    pub lessons: String,
    #[ruvi(default = "2026-03-06,2026-03-20/2026-03-22")]
    pub holidays: String,
}

impl Page {
    /// `2026-03-09/2026-03-12` is text: the two days are on both sides of `/`.
    pub fn arrival(&self) -> &str {
        self.stay.split('/').next().unwrap_or_default()
    }

    pub fn how_many(&self) -> usize {
        self.lessons.split(',').filter(|d| !d.is_empty()).count()
    }
}
```

</div>

</div>

## Today and marked days

`today-btn` adds a button that picks today, and a ring around that day. With `range`, it only goes there. Today is what the clock of the computer says, in its time zone.

`events` puts a dot below days, in `event-color`. It is written like the value of `multiple`, so a getter can put it together: `:events="page.holidays"`. The calendar reads it when it opens.

## A year first

`default-view` opens it with the `months` or the `years` instead of a month's days. For a birthday, that is quicker.

<div class="demo" data-demo="date-birthday" data-title="A year first" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/date-birthday.rui">
<div class="demo-stage" style="height:460px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub born: String,
}
</rscript>

<template title="A year first" height="460">
    <col class="p-6 gap-3">
        <date v-model="page.born" label="Born" default-view="years" min="1900-01-01" max="2026-12-31" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A year first" height="460">
    <col class="p-6 gap-3">
        <date v-model="page.born" label="Born" default-view="years" min="1900-01-01" max="2026-12-31" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub born: String,
}
```

</div>

</div>

The names of the months and days, and the word on the button, are [words of the kit](../theming.md#the-kits-words): `months`, `months_short`, `weekdays`, `today`. To show a date elsewhere or reckon with it, see [Dates](../helpers.md#dates).

## API

### `<date>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The day, like `2026-03-09`; empty for none. With `range`, the first and the last day, `2026-03-09/2026-03-12`; with `multiple`, all of them: `2026-03-09,2026-03-12`. |
| `label` | text | none | What it is for, inside the field. |
| `min` | text | none | The first day that can be picked, like `2026-01-01`; any if empty. |
| `max` | text | none | The last day that can be picked; any if empty. |
| `first-day-of-week` | number | `1` | The day a week starts with: 0 is Sunday, 1 Monday. |
| `range` | yes or no | no | Picks all days from one to another. |
| `multiple` | yes or no | no | Picks several days, or several ranges. A click on one that is picked takes it away. |
| `today-btn` | yes or no | no | Has a button that picks today. |
| `events` | text | none | Days with a dot below them, written as the model of `range` and `multiple` is: `2026-03-09,2026-04-01/2026-04-05`. |
| `event-color` | color | `warning` | The color of the dots. |
| `default-view` | text | `calendar` | What it opens with: `calendar`, `months` or `years`, which is quicker for a birthday. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it is open. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `clearable` | yes or no | no | Has a button that empties it, while there is something in it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `label-color` | color | `muted` | The color of the label while it isn't open. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it is open. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `readonly` | yes or no | no | Only shows it: it can't be opened. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |
