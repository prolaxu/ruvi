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
    <font name="title" src="fonts/Playfair-Bold.ttf" />

    <icons src="icons" />

    <defaults for="notify" position="bottom" timeout="3" />
    <defaults for="btn" rounded />
</style>
```

| Tag | What it sets |
| --- | --- |
| `<theme mode="...">` | `dark`, `light`, or `auto` for what the system has. Without it an app is dark. |
| `<color>` | A color of your own, or one of the kit's to replace it: [below](#the-kits-colors). |
| `<font>` | The app's own [fonts](#fonts). |
| `<icons>` | [Icons of your own](#icons-of-your-own), from `.svg` files. |
| `<defaults for="...">` | What a component's props are where you don't say, in the whole app. `for="words"` are [the kit's words](#the-kits-words). |
| `<class>` | A class of your own, or one of the kit's, like `card` or `pressable`. |

## Dark and light

[Example: Dark, light, or as the system is](../site/live/demos/theming/theme-mode.rui)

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

[Example: A brand of the user's](../site/live/demos/theming/theme-brand.rui)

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

Any other name is a font beside those two, with a class of that name:

```html
<style>
    <font name="title" src="fonts/Playfair-Regular.ttf" />
    <font name="title" src="fonts/Playfair-Bold.ttf" />      <!-- its bold -->
    <class name="heading" apply="text-3xl font-title font-bold" />
</style>

<text class="font-title text-xl">Chapter one</text>
```

The name can't be a weight, like `bold`, which `font-bold` already is. A font with a name of your own goes into the binary only if a text has it. A name that isn't there is an error, which lists those that are.

## Icons of your own

[Example: Icons of your own](../site/live/demos/theming/theme-icons.rui)

`<icons src="icons" />` makes each `.svg` file of a folder an [icon](components/icon.md): `icons/rocket-2.svg` is `<icon name="rocket-2" />`, and `icon="rocket-2"` on a `<btn>`. The folder is beside the file that says so, which is best your `theme.rui`.

```html
<style>
    <icons src="icons" />                      <!-- your own drawings -->
    <icons src="tabler" prefix="tb-" />        <!-- and a set: tb-home, tb-user -->
</style>
```

- **Only the icons you use** are in the binary, a few hundred bytes each. A folder can hold a whole set.
- **One with the name of a built-in icon replaces it**, in the kit too: with a `close.svg`, chips, messages and fields have yours. The kit shows `add`, `angle-double-left`, `angle-double-right`, `arrow_downward`, `arrow_upward`, `attach_file`, `calendar`, `check`, `check_circle`, `chevron-down`, `chevron-right`, `chevron_left`, `chevron_right`, `close`, `cloud-upload`, `columns`, `error`, `expand_less`, `expand_more`, `file`, `inbox`, `info`, `minus`, `refresh`, `schedule`, `search`, `sort`, `square-o`, `star`, `warning` and `window-restore`. Other names of the same icon, like `times` for `close`, stay as they are.
- **Two of your own with one name** are an error: give one of the sets a `prefix`. A component that others use should bring its icons with one.
- **Size**: an icon is as high as the text, whatever the numbers in its file are, and as wide as its `viewBox` makes it. Draw on a square like `0 0 24 24` and leave a little room at the edges, as the sets below do.
- **Color**: an icon has one color, the text's. The colors in the file are ignored, white too, so cut a hole into a shape instead of painting over it. For a picture in color use [`<img>`](lists.md#pictures) with a PNG.

Lines and filled shapes both work: `<path>`, `<circle>`, `<ellipse>`, `<rect>`, `<line>`, `<polyline>`, `<polygon>` and groups, with `transform`, `fill-rule`, and the width, ends and corners of lines. What an icon can't show is an error at the place in the file: text, gradients, pictures, `<use>`, masks, dashes, and parts that are half see-through. Your drawing program can turn text and such into paths.

Free sets to take files from, each a folder of `.svg`s in its repository:

| Set | How it looks | Licence |
| --- | --- | --- |
| [Lucide](https://lucide.dev), [Feather](https://feathericons.com) | Lines with round ends. | ISC, MIT |
| [Tabler](https://tabler.io/icons) | Lines, and many filled. | MIT |
| [Heroicons](https://heroicons.com) | Thin lines, or filled. | MIT |
| [Phosphor](https://phosphoricons.com) | Six weights; not its `duotone`, which is half see-through. | MIT |
| [Material Symbols](https://fonts.google.com/icons) | Filled shapes, three styles. | Apache 2.0 |
| [Bootstrap Icons](https://icons.getbootstrap.com) | Filled shapes. | MIT |

**The licence goes with your app**: the icons are in it, so put the set's licence text where yours shows such things. The same goes for a font.

## Defaults for components

`<defaults for="notify" position="bottom" />` is the same as writing `position="bottom"` on each `<notify>` that doesn't say. It works for the kit's components and yours, and is settled when the app is built. It also changes the ones that other components are made of.

## The kit's words

[Example: Another language](../site/live/demos/inputs/form-words.rui)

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
