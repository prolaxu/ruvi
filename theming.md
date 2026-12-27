# Your look

One file says what an app looks like: `ui/theme.rui`, which its other files import. `ruvi new` makes one.

```html
<import src="ruvi:kit" />

<style>
    <theme mode="auto" />

    <color name="primary" value="#fb7185" light="#be123c" />
    <color name="on-primary" value="#1f0a10" light="#ffffff" />
    <color name="sidebar" value="#0f172a" light="#e2e8f0" />

    <font name="sans" src="fonts/Inter-Regular.ttf" />
    <font name="sans" src="fonts/Inter-Bold.ttf" />

    <defaults for="notify" position="bottom" timeout="3" />
    <defaults for="btn" rounded />
</style>
```

| Tag | What it sets |
| --- | --- |
| `<theme mode="...">` | `dark`, `light`, or `auto` for what the system has. Without it an app is dark. |
| `<color>` | A color of your own, or one of the kit's to replace it: [below](#the-kits-colors). |
| `<font>` | The app's own [font](#fonts). |
| `<defaults for="...">` | What a component's props are where you don't say, in the whole app. `for="words"` are [the kit's words](#the-kits-words). |
| `<class>` | A class of your own, or one of the kit's, like `card` or `pressable`. |

## Dark and light

<div class="demo" data-demo="theme-mode" data-title="Dark, light, or as the system is" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/theming/theme-mode.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
use ruvi::theme;

#[derive(ruvi::Store)]
pub struct Look {
    #[ruvi(default = "dark")]
    pub mode: String,
    #[ruvi(default = true)]
    pub on: bool,
}

impl Look {
    pub fn picked(&mut self) {
        theme::set(self.mode.parse().unwrap_or_default());
    }
}
</rscript>

<template title="Dark and light" height="260" bg="$bg">
    <col class="p-6 gap-4">
        <btn-toggle>
            <btn-option v-model="look.mode" value="dark" @update:model="look.picked" label="Dark" />
            <btn-option v-model="look.mode" value="light" @update:model="look.picked" label="Light" />
            <btn-option v-model="look.mode" value="auto" @update:model="look.picked" label="Auto" />
        </btn-toggle>
        <card>
            <card-section title="Tonight" :caption="is_dark() ? 'Shown dark' : 'Shown light'">
                <toggle v-model="look.on" label="Remind me" />
            </card-section>
        </card>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Dark and light" height="260" bg="$bg">
    <col class="p-6 gap-4">
        <btn-toggle>
            <btn-option v-model="look.mode" value="dark" @update:model="look.picked" label="Dark" />
            <btn-option v-model="look.mode" value="light" @update:model="look.picked" label="Light" />
            <btn-option v-model="look.mode" value="auto" @update:model="look.picked" label="Auto" />
        </btn-toggle>
        <card>
            <card-section title="Tonight" :caption="is_dark() ? 'Shown dark' : 'Shown light'">
                <toggle v-model="look.on" label="Remind me" />
            </card-section>
        </card>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
use ruvi::theme;

#[derive(ruvi::Store)]
pub struct Look {
    #[ruvi(default = "dark")]
    pub mode: String,
    #[ruvi(default = true)]
    pub on: bool,
}

impl Look {
    pub fn picked(&mut self) {
        theme::set(self.mode.parse().unwrap_or_default());
    }
}
```

</div>

</div>

A color has one value for both modes, or `value` for dark and `light` for light mode:

```html
<color name="bg" value="#0b1020" light="#f5f7fb" />
<color name="line-strong" value="$muted" />                 <!-- another token: follows it -->
<shadow name="card" x="0" y="8" blur="24" color="light-dark(#1f2a4417, #00000059)" />
```

Gradients and shadows follow the colors in them. `light-dark(for light, for dark)`, as in CSS, is a color for each mode where one goes: in an attribute, a prop or an expression.

For what isn't a token there are utilities, and `is_dark()`:

```html
<box class="bg-surface dark:border dark:border-line light:shadow-card" />
<img v-if="is_dark()" src="logo-light.png" />
<img v-else src="logo-dark.png" />
```

`dark:` and `light:` change colors: of the background, text, border, shadow and ripple, also with `hover:` and `press:`. For a size or a place, write `:class="{ 'p-6': is_dark() }"`.

A store changes the mode:

```rust
use ruvi::theme::{self, Mode};

impl Settings {
    pub fn toggle(&mut self) {
        theme::set(if theme::is_dark() { Mode::Light } else { Mode::Dark });
    }
}
```

All windows change at once, in a fifth of a second, or without a transition if the user has animations turned off. `theme::mode()` is what was set. ruvi doesn't remember it: [save it](helpers.md#dark-or-light), and `set` it again in the store's `init`. A `Mode` is written and read as `dark`, `light` or `auto`.

With `auto`, the app follows the system while it runs: on Linux the desktop's setting, on Windows, macOS and in a browser the system's. Where nobody says, as on phones for now, `auto` is dark.

## Brand colors at run time

<div class="demo" data-demo="theme-brand" data-title="A brand of the user&#x27;s" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/theming/theme-brand.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
use ruvi::{color, theme};

#[derive(ruvi::Store)]
pub struct Brand {
    pub done: f32,
}

impl Brand {
    pub fn init(&mut self) {
        self.done = 0.6;
    }

    /// `on-primary`, the text on it, turns black or white if it has to.
    pub fn pick(&mut self, hex: &str) {
        let _ = theme::set_color("primary", color::hex(hex));
    }

    pub fn back(&mut self) {
        let _ = theme::reset_color("primary");
    }
}
</rscript>

<template title="A brand of the user's" height="230" bg="$bg">
    <col class="p-6 gap-4">
        <row class="gap-2 flex-wrap items-center">
            <box class="pressable w-8 h-8 rounded-full" bg="#e11d48" aria-label="Red" @click="brand.pick('#e11d48')" />
            <box class="pressable w-8 h-8 rounded-full" bg="#facc15" aria-label="Yellow" @click="brand.pick('#facc15')" />
            <box class="pressable w-8 h-8 rounded-full" bg="#0d9488" aria-label="Teal" @click="brand.pick('#0d9488')" />
            <btn flat size="sm" label="As it was" @click="brand.back" />
        </row>
        <row class="gap-3 flex-wrap items-center">
            <btn label="Save" icon="check" />
            <btn outline label="Later" />
            <badge label="new" color="primary" />
        </row>
        <linear-progress :value="brand.done" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A brand of the user's" height="230" bg="$bg">
    <col class="p-6 gap-4">
        <row class="gap-2 flex-wrap items-center">
            <box class="pressable w-8 h-8 rounded-full" bg="#e11d48" aria-label="Red" @click="brand.pick('#e11d48')" />
            <box class="pressable w-8 h-8 rounded-full" bg="#facc15" aria-label="Yellow" @click="brand.pick('#facc15')" />
            <box class="pressable w-8 h-8 rounded-full" bg="#0d9488" aria-label="Teal" @click="brand.pick('#0d9488')" />
            <btn flat size="sm" label="As it was" @click="brand.back" />
        </row>
        <row class="gap-3 flex-wrap items-center">
            <btn label="Save" icon="check" />
            <btn outline label="Later" />
            <badge label="new" color="primary" />
        </row>
        <linear-progress :value="brand.done" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
use ruvi::{color, theme};

#[derive(ruvi::Store)]
pub struct Brand {
    pub done: f32,
}

impl Brand {
    pub fn init(&mut self) {
        self.done = 0.6;
    }

    /// `on-primary`, the text on it, turns black or white if it has to.
    pub fn pick(&mut self, hex: &str) {
        let _ = theme::set_color("primary", color::hex(hex));
    }

    pub fn back(&mut self) {
        let _ = theme::reset_color("primary");
    }
}
```

</div>

</div>

(The examples on this page are one app, so both change.)

```rust
use ruvi::{color, theme};

theme::set_color("primary", color::hex("#e11d48"))?; // in both modes
theme::color("primary");                             // what it is now
theme::reset_color("primary")?;                      // as in the <style>
theme::reset_colors();                               // all of them
```

- What is made of it changes too: `$primary/20`, `alpha($primary, 0.5)`, gradients, and tokens that name it.
- The color for text on it, `on-primary`, becomes black or white if it can't be read on the new one. Set it yourself and it stays.
- As text on the page, like on a flat button, the color is what you give: yellow can't be read on white. Offer colors that suit the mode, or test one with `ruvi::color::contrast` against `bg`: text needs 4.5.
- A name that the app doesn't have is an error, which names the closest.

A field that holds `ui::colors::PRIMARY` follows the theme as well: it is the token, not its numbers. To calculate with one in Rust, use the functions of `ruvi::color`, which take what it is now. What they give is a plain color: call them in a method, not once in `init`.

## The kit's colors

| Token | For |
| --- | --- |
| `primary`, `secondary`, `positive`, `negative`, `warning`, `info` | The brand, with Quasar's names: `color="primary"` on any component. They can be read as text on all backgrounds. |
| `on-primary` | Text on any of these. |
| `accent`, `on-accent`, `ok`, `warn`, `danger` | Other names for `primary`, `on-primary`, `positive`, `warning` and `negative`, until you declare them. |
| `bg`, `surface`, `surface-2` | The page, cards on it, and fields and menus. |
| `text`, `muted`, `faint` | Text, from strong to weak. |
| `line`, `line-field`, `line-hover` | Lines, the border of a field, and one under the pointer. |
| `wash`, `track` | What lies thinly over things under the pointer (`hover:bg-wash/8`), and the empty part of a slider. |
| `dark`, `on-dark` | Dark in both modes, and text on it. |
| `knob`, `on-knob`, `knob-on` | What slides in a toggle, an icon on it, and that of one that is on. |

A color you declare without `light` is the same in both modes, so an app with a light mode needs both values for `bg`, `surface` and `text`. The kit's own have a contrast of at least 4.5 for text; `ruvi::testing::Screen::issues` finds text of yours that is hard to read, and `ruvi dev` lists it under Problems.

## Fonts

Without a `<font>`, text has the system's font. `name="sans"` is for all text and `name="mono"` for `font-mono`. The file, a `.ttf` or `.otf` beside your `.rui` file, goes into the binary. Name one file for each weight you use, or a font that has all of them. Letters it doesn't have come from the system's fonts.

## Defaults for components

`<defaults for="notify" position="bottom" />` is the same as writing `position="bottom"` on each `<notify>` that doesn't say. It works for the kit's components and yours, and is settled when the app is built. It also changes the ones that other components are made of.

## The kit's words

<div class="demo" data-demo="form-words" data-title="Another language" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/form-words.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub email: String,
    pub german: bool,
}

const GERMAN: [(&str, &str); 3] = [
    ("required", "Bitte ausfüllen"),
    ("min_length", "Mindestens {} Zeichen"),
    ("email", "Das ist keine E-Mail-Adresse"),
];

impl Page {
    pub fn speak(&mut self) {
        if self.german {
            ruvi::words::set(GERMAN).expect("words of the kit");
        } else {
            ruvi::words::reset();
        }
        ruvi::validate("greeting");
    }
}
</rscript>

<template title="Another language" height="300">
    <col class="p-6 gap-4">
        <toggle v-model="page.german" label="Deutsch" @update:model="page.speak" />
        <form id="greeting" greedy no-error-focus>
            <input v-model="page.name" label="Name" :rules="[required, min_length(3)]" />
            <input v-model="page.email" label="Email" :rules="[required, email]" />
        </form>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Another language" height="300">
    <col class="p-6 gap-4">
        <toggle v-model="page.german" label="Deutsch" @update:model="page.speak" />
        <form id="greeting" greedy no-error-focus>
            <input v-model="page.name" label="Name" :rules="[required, min_length(3)]" />
            <input v-model="page.email" label="Email" :rules="[required, email]" />
        </form>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub email: String,
    pub german: bool,
}

const GERMAN: [(&str, &str); 3] = [
    ("required", "Bitte ausfüllen"),
    ("min_length", "Mindestens {} Zeichen"),
    ("email", "Das ist keine E-Mail-Adresse"),
];

impl Page {
    pub fn speak(&mut self) {
        if self.german {
            ruvi::words::set(GERMAN).expect("words of the kit");
        } else {
            ruvi::words::reset();
        }
        ruvi::validate("greeting");
    }
}
```

</div>

</div>

What the kit says by itself, "Cancel", "Previous month" or "This is needed", are words that can be replaced. For an app in one language, in its `<style>`:

```html
<defaults for="words" cancel="Abbrechen" min_length="Mindestens {} Zeichen" weekdays="Mo|Di|Mi|Do|Fr|Sa|So" />
```

For more languages, or one that the user picks, in a store:

```rust
ruvi::words::set([("cancel", "Annuler"), ("min_length", "Au moins {} caractères")])?;
ruvi::words::reset(); // as in the <style>
```

All windows change at once. `set` replaces what an earlier `set` said, so give it all words of a language; the ones it lacks are as in the `<style>`, or English. A name that isn't a word is an error, which names the closest. `{}` is where a number or a name goes; `months` and `weekdays` are lists, with a `|` between their parts and Monday first.

`ruvi::words::ENGLISH` has them all:

- **Buttons**: `ok`, `cancel`, `close`, `minimize`, `maximize`, `restore`, `clear`, `set`, `more`, `remove`, `search`, `loading`, `refresh`.
- **Fields**: `required`, `min_length`, `max_length`, `min`, `max`, `between`, `number`, `integer`, `email`, `url`, `date`, `time`, `hex_color`, `pattern`, `same`; these are the messages of the [rules](components/form.md#rules).
- **Date and time**: `months`, `months_short`, `days`, `days_short`, `weekdays` (all from Monday), `ordinals` (after 1, 2, 3 and the others: `st|nd|rd|th`), `am`, `pm`, `date_format`, `previous_year`, `previous_month`, `next_month`, `next_year`, `hour`, `minute`, `second`.
- **Tables**: `rows_per_page`, `all_rows`, `rows_of`, `rows`, `no_data`, `no_results`, `rows_picked`, `sort_by`, `columns`.
- **Only for screen readers**: `sorted_up`, `sorted_down`, `select_row`, `select_all`, `expand_row`, `resize`, `expand`, `collapse`, `navigation`, `breadcrumbs`, `to_top`, `to_end`, `pages`, `page`, `page_number`, `first_page`, `previous_page`, `next_page`, `last_page`, `rating`, `star`, `stars`, `increase`, `decrease`, `partly_checked`, and the names of the colors in a color picker.

In a component of your own, `word('cancel')` is such a word in an expression, `word('min_length', 3)` one with a value, and `part(word('weekdays'), 0)` a part of a list. In Rust they are `ruvi::words::word`, `with` and `part`. The props of a component that say something, like `ok` of `<confirm>`, come before them.

## Look at it

- `ruvi dev` shows the app in the other mode, under "How the app is shown", and names the token of a color.
- `RUVI_SNAPSHOT=out.png RUVI_SNAPSHOT_THEME=light` draws one frame in that mode.
- In a test: `ruvi::theme::set(Mode::Light); screen.update(); screen.check();`. The next test starts with the app's own theme.
