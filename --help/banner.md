# Banner

A notice in the page that stays until the state changes. Buttons go in the `#action` slot. For one that goes away by itself, use a [notification](notify.md).

<div class="demo" data-demo="banner-basic" data-title="Notices" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/banner-basic.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub deleted: bool,
}
</rscript>

<template title="Notices" height="240">
    <col class="p-6 gap-3">
        <banner text="Everything is saved" icon="check" color="positive" />
        <banner text="You are offline" icon="warning" color="warning" dense />
        <banner :text="page.deleted ? 'Note deleted' : 'Note restored'">
            <template #action>
                <btn :label="page.deleted ? 'Undo' : 'Delete'" flat dense @click="page.deleted = !page.deleted" />
            </template>
        </banner>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Notices" height="240">
    <col class="p-6 gap-3">
        <banner text="Everything is saved" icon="check" color="positive" />
        <banner text="You are offline" icon="warning" color="warning" dense />
        <banner :text="page.deleted ? 'Note deleted' : 'Note restored'">
            <template #action>
                <btn :label="page.deleted ? 'Undo' : 'Delete'" flat dense @click="page.deleted = !page.deleted" />
            </template>
        </banner>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub deleted: bool,
}
```

</div>

</div>

The buttons go below the text when there is no room next to it. `inline-actions` keeps them beside it. `#avatar` replaces the icon.

<div class="demo" data-demo="banner-slots" data-title="Buttons and pictures" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/banner-slots.rui">
<div class="demo-stage" style="height:290px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Buttons and pictures" height="290">
    <col class="p-6 gap-3">
        <banner text="You have lost the connection. This app is offline." color="warning" icon="warning">
            <template #action><btn label="Dismiss" flat dense /><btn label="Try again" flat dense /></template>
        </banner>
        <banner text="Ada wants to join" :rounded="false" inline-actions>
            <template #avatar><avatar label="Ada" size="sm" /></template>
            <template #action><btn label="Let in" dense /></template>
        </banner>
        <banner color="positive" icon="check"><text class="text-sm text-positive">Your own content goes inside.</text></banner>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Buttons and pictures" height="290">
    <col class="p-6 gap-3">
        <banner text="You have lost the connection. This app is offline." color="warning" icon="warning">
            <template #action><btn label="Dismiss" flat dense /><btn label="Try again" flat dense /></template>
        </banner>
        <banner text="Ada wants to join" :rounded="false" inline-actions>
            <template #avatar><avatar label="Ada" size="sm" /></template>
            <template #action><btn label="Let in" dense /></template>
        </banner>
        <banner color="positive" icon="check"><text class="text-sm text-positive">Your own content goes inside.</text></banner>
    </col>
</template>
```

</div>

</div>

## API

### `<banner>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `text` | text | none | What it says. |
| `icon` | text | none | An icon in front of the text. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `dense` | yes or no | no | Less space around it. |
| `rounded` | yes or no | yes | Round corners. |
| `inline-actions` | yes or no | no | Keeps the buttons beside the text, however narrow the window is. |

What is inside it is its content; it also has the slots `#avatar`, `#action`.
