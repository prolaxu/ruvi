# Slide item

A row with something to do behind it. It comes out as the row is dragged to the side, by finger or mouse, and is done if the row is let go far enough.

<div class="demo" data-demo="slide-item-basic" data-title="Drag a row to the side" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/slide-item-basic.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub mails: Vec<Mail>,
    pub gone: Vec<Mail>,
    pub said: String,
}

#[derive(ruvi::Item)]
pub struct Mail {
    pub id: u32,
    pub from: String,
    pub about: String,
    pub read: bool,
}

impl Page {
    pub fn init(&mut self) {
        let mail = |(id, (from, about)): (usize, (&str, &str))| Mail { id: id as u32, from: from.into(), about: about.into(), read: false };
        let all = [("Ann", "Lunch on Friday?"), ("Bob", "The new drawings"), ("Library", "Two books are due"), ("Cleo", "Photos of the trip")];
        self.mails = all.into_iter().enumerate().map(mail).collect();
    }
    pub fn turn(&mut self, i: usize) {
        self.mails[i].read = !self.mails[i].read;
    }
    pub fn delete(&mut self, i: usize) {
        let mail = self.mails.remove(i);
        self.said = format!("Deleted the one from {}", mail.from);
        self.gone = vec![mail];
    }
    pub fn undo(&mut self) {
        self.mails.append(&mut self.gone);
        self.said.clear();
    }
}
</rscript>

<template title="Drag a row to the side" height="400">
    <col class="p-6 gap-3">
        <list bordered separator>
            <slide-item v-for="(m, i) in page.mails" :key="m.id" left-icon="check" :left-label="m.read ? 'Unread' : 'Read'" right-icon="delete" right-label="Delete"
                        @left="page.turn(i)" @right="page.delete(i)">
                <item>
                    <item-section avatar><avatar :label="m.from" /></item-section>
                    <item-section><item-label :label="m.from" /><item-label caption :label="m.about" /></item-section>
                    <item-section side><badge v-if="!m.read" label="New" /></item-section>
                </item>
            </slide-item>
        </list>
        <row v-if="page.said != ''" class="gap-3 items-center">
            <text class="text-sm text-muted">{{ page.said }}</text>
            <btn flat dense label="Undo" @click="page.undo" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Drag a row to the side" height="400">
    <col class="p-6 gap-3">
        <list bordered separator>
            <slide-item v-for="(m, i) in page.mails" :key="m.id" left-icon="check" :left-label="m.read ? 'Unread' : 'Read'" right-icon="delete" right-label="Delete"
                        @left="page.turn(i)" @right="page.delete(i)">
                <item>
                    <item-section avatar><avatar :label="m.from" /></item-section>
                    <item-section><item-label :label="m.from" /><item-label caption :label="m.about" /></item-section>
                    <item-section side><badge v-if="!m.read" label="New" /></item-section>
                </item>
            </slide-item>
        </list>
        <row v-if="page.said != ''" class="gap-3 items-center">
            <text class="text-sm text-muted">{{ page.said }}</text>
            <btn flat dense label="Undo" @click="page.undo" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub mails: Vec<Mail>,
    pub gone: Vec<Mail>,
    pub said: String,
}

#[derive(ruvi::Item)]
pub struct Mail {
    pub id: u32,
    pub from: String,
    pub about: String,
    pub read: bool,
}

impl Page {
    pub fn init(&mut self) {
        let mail = |(id, (from, about)): (usize, (&str, &str))| Mail { id: id as u32, from: from.into(), about: about.into(), read: false };
        let all = [("Ann", "Lunch on Friday?"), ("Bob", "The new drawings"), ("Library", "Two books are due"), ("Cleo", "Photos of the trip")];
        self.mails = all.into_iter().enumerate().map(mail).collect();
    }
    pub fn turn(&mut self, i: usize) {
        self.mails[i].read = !self.mails[i].read;
    }
    pub fn delete(&mut self, i: usize) {
        let mail = self.mails.remove(i);
        self.said = format!("Deleted the one from {}", mail.from);
        self.gone = vec![mail];
    }
    pub fn undo(&mut self) {
        self.mails.append(&mut self.gone);
        self.said.clear();
    }
}
```

</div>

</div>

What is at the left side comes out by a drag to the right, and runs `@left`; what is at the right side by a drag to the left, and runs `@right`. A side with neither an icon, a label nor a slot doesn't move. `@action` runs for both and gets `'left'` or `'right'`.

The row then goes back to its place. If the action takes it out of the list, give the `v-for` a `:key`, so that the next one doesn't slide in its stead. Something that can't be undone should ask first, or offer to undo it: a drag is easily made by mistake.

<div class="demo" data-demo="slide-item-slots" data-title="Colors, and content of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/slide-item-slots.rui">
<div class="demo-stage" style="height:320px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub said: String,
    pub locked: bool,
}
</rscript>

<template title="Colors, and content of your own" height="320">
    <col class="p-6 gap-3">
        <slide-item left-color="$primary" left-icon="star" left-label="Keep" @left="page.said = 'Kept'">
            <item><item-section><item-label label="Only to the right" /><item-label caption label="In the color you give it" /></item-section></item>
        </slide-item>
        <slide-item right-color="#b45309" right-label="Later" :disable="page.locked" @right="page.said = 'Tomorrow at nine'">
            <item><item-section><item-label label="Only to the left" /><item-label caption label="With what you put there" /></item-section></item>
            <template #right><col class="items-end"><text class="text-white font-medium">Later</text><text class="text-xs text-white">Tomorrow, 9:00</text></col></template>
        </slide-item>
        <checkbox v-model="page.locked" label="Not that one" />
        <text class="text-sm text-muted">{{ page.said == '' ? 'Nothing done yet' : page.said }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Colors, and content of your own" height="320">
    <col class="p-6 gap-3">
        <slide-item left-color="$primary" left-icon="star" left-label="Keep" @left="page.said = 'Kept'">
            <item><item-section><item-label label="Only to the right" /><item-label caption label="In the color you give it" /></item-section></item>
        </slide-item>
        <slide-item right-color="#b45309" right-label="Later" :disable="page.locked" @right="page.said = 'Tomorrow at nine'">
            <item><item-section><item-label label="Only to the left" /><item-label caption label="With what you put there" /></item-section></item>
            <template #right><col class="items-end"><text class="text-white font-medium">Later</text><text class="text-xs text-white">Tomorrow, 9:00</text></col></template>
        </slide-item>
        <checkbox v-model="page.locked" label="Not that one" />
        <text class="text-sm text-muted">{{ page.said == '' ? 'Nothing done yet' : page.said }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub said: String,
    pub locked: bool,
}
```

</div>

</div>

## Without dragging

Nobody has to drag. For the keyboard and for screen readers, each side is a button after the row: Tab goes to it, the row then moves aside to show it, and Enter does it. So give each a label. With a slot that has no text in it, `left-label` and `right-label` say what it is.

As that is easy to miss with the mouse, important actions belong in a menu of the row too.

## In long lists

Each keeps how far it was dragged, so it can't be in the rows of a `virtual` list. A plain `v-for` shows as many as its list's `max`; [infinite scroll](infinite-scroll.md) adds to them.

A finger that goes up or down scrolls the list, as always.

## API

### `<slide-item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `left-color` | color | `positive` | The color behind it at its left side. |
| `right-color` | color | `negative` | And at its right side. |
| `left-label` | text | none | What is there at its left side, for a drag to the right. With the slot `left` instead, this is its name for screen readers. |
| `left-icon` | text | none | The icon in front of that. |
| `right-label` | text | none | And at its right side, for a drag to the left. |
| `right-icon` | text | none | The icon in front of that. |
| `disable` | yes or no | no | It stays where it is, and its actions can't be reached. |

| Event | When |
| --- | --- |
| `@left` | What is at its left side was done: it was dragged to the right, or that was pressed. |
| `@right` | What is at its right side was done: it was dragged to the left, or that was pressed. |
| `@action` | One of the two was done: `left` or `right`. |

What is inside it is its content; it also has the slots `#left`, `#right`.
