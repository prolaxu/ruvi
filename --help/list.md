# List

Rows with an icon, one or two lines of text and something at the end.

## Basic

An `<item>` has sections side by side: `avatar` in front, the text, and `side` at the end. Icons in an `avatar` section all get the same room, so the texts line up.

<div class="demo" data-demo="list-basic" data-title="A list" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/list-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "inbox")]
    pub at: String,
}
</rscript>

<template title="A list" height="260">
    <col class="p-6">
        <list bordered padding>
            <item clickable :active="page.at == 'inbox'" @click="page.at = 'inbox'">
                <item-section avatar><icon name="inbox" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Inbox" /><item-label caption label="Three are new" /></item-section>
                <item-section side><badge label="3" /></item-section>
            </item>
            <item clickable :active="page.at == 'sent'" @click="page.at = 'sent'">
                <item-section avatar><icon name="send" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Sent" /><item-label caption label="All delivered" /></item-section>
            </item>
            <item clickable :active="page.at == 'trash'" @click="page.at = 'trash'">
                <item-section avatar><icon name="delete" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Trash" /><item-label caption label="Emptied every week" /></item-section>
            </item>
        </list>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A list" height="260">
    <col class="p-6">
        <list bordered padding>
            <item clickable :active="page.at == 'inbox'" @click="page.at = 'inbox'">
                <item-section avatar><icon name="inbox" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Inbox" /><item-label caption label="Three are new" /></item-section>
                <item-section side><badge label="3" /></item-section>
            </item>
            <item clickable :active="page.at == 'sent'" @click="page.at = 'sent'">
                <item-section avatar><icon name="send" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Sent" /><item-label caption label="All delivered" /></item-section>
            </item>
            <item clickable :active="page.at == 'trash'" @click="page.at = 'trash'">
                <item-section avatar><icon name="delete" class="text-lg text-primary" /></item-section>
                <item-section><item-label label="Trash" /><item-label caption label="Emptied every week" /></item-section>
            </item>
        </list>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "inbox")]
    pub at: String,
}
```

</div>

</div>

## Lines, and less space

`separator` draws lines between the items, `bordered` one around them. `dense` on the list counts for all its items. `lines` on a label says how many it may take; what doesn't fit ends in `…`.

<div class="demo" data-demo="list-separator" data-title="Lines, and less space" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/list-separator.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Lines, and less space" height="300">
    <col class="p-6">
        <list bordered separator dense>
            <item><item-section><item-label label="Version" /></item-section><item-section side><item-label caption label="0.2.0" /></item-section></item>
            <item><item-section><item-label label="License" /></item-section><item-section side><item-label caption label="MIT" /></item-section></item>
            <item>
                <item-section><item-label label="About" /><item-label caption lines="1" label="A long line ends in dots where there is no more room for it, so a row never gets higher than its neighbors." /></item-section>
            </item>
            <item disable><item-section><item-label label="Updates" /></item-section><item-section side><item-label caption label="Off" /></item-section></item>
        </list>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Lines, and less space" height="300">
    <col class="p-6">
        <list bordered separator dense>
            <item><item-section><item-label label="Version" /></item-section><item-section side><item-label caption label="0.2.0" /></item-section></item>
            <item><item-section><item-label label="License" /></item-section><item-section side><item-label caption label="MIT" /></item-section></item>
            <item>
                <item-section><item-label label="About" /><item-label caption lines="1" label="A long line ends in dots where there is no more room for it, so a row never gets higher than its neighbors." /></item-section>
            </item>
            <item disable><item-section><item-label label="Updates" /></item-section><item-section side><item-label caption label="Off" /></item-section></item>
        </list>
    </col>
</template>
```

</div>

</div>

## Settings

`inset-level="1"` lines an item up with the text of those that have an icon. `disable` grays one out.

<div class="demo" data-demo="list-settings" data-title="Settings" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/list-settings.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mail: bool,
    pub sound: bool,
}
</rscript>

<template title="Settings" height="300">
    <col class="p-6">
        <list bordered padding>
            <col class="px-4 pb-1"><item-label header label="NOTIFICATIONS" /></col>
            <item>
                <item-section avatar><icon name="mail" class="text-lg text-muted" /></item-section>
                <item-section><item-label label="Mail" /><item-label caption label="When someone writes to you" /></item-section>
                <item-section side><toggle v-model="page.mail" aria-label="Mail" /></item-section>
            </item>
            <item inset-level="1" :disable="!page.mail">
                <item-section><item-label label="With a sound" /></item-section>
                <item-section side><toggle v-model="page.sound" :disable="!page.mail" aria-label="With a sound" /></item-section>
            </item>
        </list>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Settings" height="300">
    <col class="p-6">
        <list bordered padding>
            <col class="px-4 pb-1"><item-label header label="NOTIFICATIONS" /></col>
            <item>
                <item-section avatar><icon name="mail" class="text-lg text-muted" /></item-section>
                <item-section><item-label label="Mail" /><item-label caption label="When someone writes to you" /></item-section>
                <item-section side><toggle v-model="page.mail" aria-label="Mail" /></item-section>
            </item>
            <item inset-level="1" :disable="!page.mail">
                <item-section><item-label label="With a sound" /></item-section>
                <item-section side><toggle v-model="page.sound" :disable="!page.mail" aria-label="With a sound" /></item-section>
            </item>
        </list>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub mail: bool,
    pub sound: bool,
}
```

</div>

</div>

## Links

`href` on an item [opens a link](../helpers.md#links): `<item href="https://www.rust-lang.org">`.

## Thousands of rows

`virtual` on the `v-for` lays out only the rows on screen. The rows need a fixed height and a `<scroll>` around them. This one has 10,000.

<div class="demo" data-demo="list-virtual" data-title="Ten thousand rows" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/list-virtual.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10000)]
    pub lines: Vec<Line>,
}

#[derive(ruvi::Item)]
pub struct Line {
    pub n: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.lines = (1..=10_000).map(|n| Line { n }).collect();
    }
}
</rscript>

<template title="Ten thousand rows" height="300">
    <col class="p-6">
        <scroll class="h-60 rounded-xl border border-line">
            <row v-for="l in page.lines" virtual class="h-9 px-4 items-center">
                <text class="text-sm text-text">Row {{ thousands(l.n) }}</text>
            </row>
        </scroll>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Ten thousand rows" height="300">
    <col class="p-6">
        <scroll class="h-60 rounded-xl border border-line">
            <row v-for="l in page.lines" virtual class="h-9 px-4 items-center">
                <text class="text-sm text-text">Row {{ thousands(l.n) }}</text>
            </row>
        </scroll>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10000)]
    pub lines: Vec<Line>,
}

#[derive(ruvi::Item)]
pub struct Line {
    pub n: u32,
}

impl Page {
    pub fn init(&mut self) {
        self.lines = (1..=10_000).map(|n| Line { n }).collect();
    }
}
```

</div>

</div>

## API

### `<list>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `bordered` | yes or no | no | A line around it. |
| `separator` | yes or no | no | A line between the items. |
| `padding` | yes or no | no | Space above and below the items. |
| `dense` | yes or no | no | Less space in its items. |

What is inside it is its content.

### `<item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `active` | yes or no | no | Highlighted, like the one that is open. |
| `clickable` | yes or no | no | Answers to the pointer: hover and press. |
| `href` | text | none | A link that a click opens in the browser, after `@click`: `https:`, `http:`, `mailto:` or `tel:`. It is `clickable` then. |
| `dense` | yes or no | no | Less space around it. The list's, if it isn't given. If not given, that of the `<list>` around it. |
| `color` | color | `primary` | The color of the highlight. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `inset-level` | number | `0` | Starts further in: 1 lines it up with the text of items that have an icon. |

What is inside it is its content.

### `<item-section>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `side` | yes or no | no | As narrow as what is in it. |
| `avatar` | yes or no | no | For a picture or an icon in front. Icons all get the same room, so the text after them lines up. |
| `top` | yes or no | no | At the top of the item, not in the middle, for one with several lines. |

What is inside it is its content.

### `<item-label>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The text. |
| `caption` | yes or no | no | Smaller and paler, for a second line. |
| `header` | yes or no | no | The heading of a list. |
| `overline` | yes or no | no | Small capitals, for a line over the text. |
| `lines` | number | none | The most lines it takes; what doesn't fit ends in `…`. |
