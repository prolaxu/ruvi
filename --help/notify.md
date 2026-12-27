# Notification

A message over the page that closes by itself. The page can be used meanwhile.

<div class="demo" data-demo="notify-basic" data-title="Messages that go away" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/notify-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub saved: bool,
    pub lost: bool,
}
</rscript>

<template title="Messages that go away" height="260">
    <col class="p-6">
        <row class="gap-3 flex-wrap">
            <btn label="Save" @click="page.saved = true" />
            <btn label="Lose the connection" color="negative" outline @click="page.lost = true" />
        </row>
        <notify v-model="page.saved" message="Saved" caption="Closes after 5 seconds" icon="check" color="positive" />
        <notify v-model="page.lost" message="Offline" caption="Stays until it is closed" icon="warning" color="negative" position="bottom" timeout="0" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Messages that go away" height="260">
    <col class="p-6">
        <row class="gap-3 flex-wrap">
            <btn label="Save" @click="page.saved = true" />
            <btn label="Lose the connection" color="negative" outline @click="page.lost = true" />
        </row>
        <notify v-model="page.saved" message="Saved" caption="Closes after 5 seconds" icon="check" color="positive" />
        <notify v-model="page.lost" message="Offline" caption="Stays until it is closed" icon="warning" color="negative" position="bottom" timeout="0" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub saved: bool,
    pub lost: bool,
}
```

</div>

</div>

Those that would be over each other go beside each other, also from different corners on a phone. It stays while the pointer or the keyboard is on it, and its time starts again after that. `action` is a button on it, which runs `@action` and closes it.

<div class="demo" data-demo="notify-action" data-title="Undo, and something going on" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/notify-action.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub gone: bool,
    pub busy: bool,
    #[ruvi(default = 3)]
    pub notes: i32,
}
</rscript>

<template title="Undo, and something going on" height="250">
    <col class="p-6 gap-3">
        <text class="text-sm text-muted">{{ page.notes }} notes</text>
        <row class="gap-3 flex-wrap">
            <btn label="Delete one" :disable="page.notes == 0" @click="page.notes -= 1; page.gone = true" />
            <btn :label="page.busy ? 'Stop' : 'Sync'" outline @click="page.busy = !page.busy" />
        </row>
        <notify v-model="page.gone" message="Note deleted" icon="delete" action="Undo" :close-btn="false" position="bottom" @action="page.notes += 1" />
        <notify v-model="page.busy" message="Syncing" spinner timeout="0" position="bottom" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Undo, and something going on" height="250">
    <col class="p-6 gap-3">
        <text class="text-sm text-muted">{{ page.notes }} notes</text>
        <row class="gap-3 flex-wrap">
            <btn label="Delete one" :disable="page.notes == 0" @click="page.notes -= 1; page.gone = true" />
            <btn :label="page.busy ? 'Stop' : 'Sync'" outline @click="page.busy = !page.busy" />
        </row>
        <notify v-model="page.gone" message="Note deleted" icon="delete" action="Undo" :close-btn="false" position="bottom" @action="page.notes += 1" />
        <notify v-model="page.busy" message="Syncing" spinner timeout="0" position="bottom" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub gone: bool,
    pub busy: bool,
    #[ruvi(default = 3)]
    pub notes: i32,
}
```

</div>

</div>

With `v-model:count` instead of `v-model`, the same message again is no second one: each `page.copies += 1` shows it, starts its time again, and from the second on it says how many there were. Closing it makes the number 0.

One about something that goes on has `type="ongoing"`: a spinner, and no time. Give it another `:type` and `:message` when that is done, and it closes after 5 seconds from then on. `:timeout` can follow state in the same way, and `progress` shows how much time is left.

<div class="demo" data-demo="notify-count" data-title="Counted, and one that changes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/notify-count.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub copies: u32,
    pub sync: bool,
    #[ruvi(default = "ongoing")]
    pub how: String,
}
</rscript>

<template title="Counted, and one that changes" height="260">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Copy" icon="copy" @click="page.copies += 1" />
            <btn label="Sync" outline :disable="page.sync" @click="page.how = 'ongoing'; page.sync = true" />
            <btn label="Finish" outline :disable="!page.sync || page.how != 'ongoing'" @click="page.how = 'positive'" />
        </row>
        <notify v-model:count="page.copies" message="Copied" position="bottom" progress />
        <notify v-model="page.sync" :type="page.how" :message="page.how == 'ongoing' ? 'Syncing' : 'All notes are synced'" position="bottom" progress />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Counted, and one that changes" height="260">
    <col class="p-6 gap-3">
        <row class="gap-3 flex-wrap">
            <btn label="Copy" icon="copy" @click="page.copies += 1" />
            <btn label="Sync" outline :disable="page.sync" @click="page.how = 'ongoing'; page.sync = true" />
            <btn label="Finish" outline :disable="!page.sync || page.how != 'ongoing'" @click="page.how = 'positive'" />
        </row>
        <notify v-model:count="page.copies" message="Copied" position="bottom" progress />
        <notify v-model="page.sync" :type="page.how" :message="page.how == 'ongoing' ? 'Syncing' : 'All notes are synced'" position="bottom" progress />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub copies: u32,
    pub sync: bool,
    #[ruvi(default = "ongoing")]
    pub how: String,
}
```

</div>

</div>

`@open` and `@close` run when it came and when it went, whatever did that: its time, the user, or your state.

## API

### `<notify>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | no | Whether it shows. |
| `count` | number | none | How many times it was told: `v-model:count`. It shows from 1 on, says the number from 2 on, and each new one starts its time again. Closing it makes it 0. |
| `message` | text | **needed** | What it says. |
| `caption` | text | none | A smaller second line. |
| `type` | text | none | What kind it is, which gives it an icon and a color: `positive`, `negative`, `warning` or `info`. An `ongoing` one has a spinner and stays until its type is another one, or it is closed. |
| `icon` | text | none | An icon in front; empty for none. If not given, that of its `type`. |
| `color` | color | none | The color of its icon. If not given, that of its `type`. |
| `spinner` | yes or no | no | Shows a spinner instead of the icon: something is going on. |
| `action` | text | none | The text of a button on it, like `Undo`. It closes the message too. |
| `close-btn` | yes or no | yes | A cross to close it. |
| `position` | text | `top-right` | Where in the window: `top-left`, `top`, `top-right`, `center`, `bottom-left`, `bottom` or `bottom-right`. |
| `timeout` | number | none | The seconds until it goes away; 0 for never. If not given, 5, and never for an `ongoing` one. When it changes, the time starts again. |
| `progress` | yes or no | no | A line at the bottom that shows how much of that time is left. |

| Event | When |
| --- | --- |
| `@action` | Its `action` button was pressed. |
| `@open` | It shows now. |
| `@close` | It went away, whatever did that. |
