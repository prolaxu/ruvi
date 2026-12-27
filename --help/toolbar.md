# Toolbar

A bar with a title and buttons. `<space>` pushes what follows to the end.

<div class="demo" data-demo="toolbar-basic" data-title="A toolbar" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/toolbar-basic.rui">
<div class="demo-stage" style="height:110px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="A toolbar" height="110">
    <col class="p-6">
        <toolbar>
            <toolbar-title title="Inbox" />
            <space />
            <btn icon="search" flat round aria-label="Search" />
            <btn label="New" dense />
        </toolbar>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A toolbar" height="110">
    <col class="p-6">
        <toolbar>
            <toolbar-title title="Inbox" />
            <space />
            <btn icon="search" flat round aria-label="Search" />
            <btn label="New" dense />
        </toolbar>
    </col>
</template>
```

</div>

</div>

## More than fits

A long title ends in `…`, so the buttons stay in sight. With `wrap`, what doesn't fit goes on in a second line. `inset` lines the title up with one after an icon in a toolbar above.

<div class="demo" data-demo="toolbar-wrap" data-title="More than fits" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/layout/toolbar-wrap.rui">
<div class="demo-stage" style="height:240px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="More than fits" height="240">
    <col class="p-6 gap-4">
        <toolbar>
            <btn icon="menu" flat round aria-label="Menu" />
            <toolbar-title title="A title that is too long for a phone ends in dots" />
            <btn icon="search" flat round aria-label="Search" />
        </toolbar>
        <toolbar wrap dense>
            <btn label="Bold" flat dense /><btn label="Italic" flat dense /><btn label="Underline" flat dense />
            <btn label="Link" flat dense /><btn label="Picture" flat dense /><btn label="Table" flat dense />
        </toolbar>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="More than fits" height="240">
    <col class="p-6 gap-4">
        <toolbar>
            <btn icon="menu" flat round aria-label="Menu" />
            <toolbar-title title="A title that is too long for a phone ends in dots" />
            <btn icon="search" flat round aria-label="Search" />
        </toolbar>
        <toolbar wrap dense>
            <btn label="Bold" flat dense /><btn label="Italic" flat dense /><btn label="Underline" flat dense />
            <btn label="Link" flat dense /><btn label="Picture" flat dense /><btn label="Table" flat dense />
        </toolbar>
    </col>
</template>
```

</div>

</div>

## API

### `<toolbar>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `color` | color | `surface` | What it is filled with. |
| `dense` | yes or no | no | Less space around it. |
| `inset` | yes or no | no | Starts further in, for a second bar under one that starts with a button. |
| `wrap` | yes or no | no | What doesn't fit goes on in a second line, for a bar with many buttons. |

What is inside it is its content.

### `<toolbar-title>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | **needed** | The title. |

### `<space>`

It has no props.
