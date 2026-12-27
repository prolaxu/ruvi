# Breadcrumbs

Where the user is, and the way back.

<div class="demo" data-demo="breadcrumbs-basic" data-title="Where you are" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/breadcrumbs-basic.rui">
<div class="demo-stage" style="height:80px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Where you are" height="80">
    <row class="p-6">
        <breadcrumbs>
            <breadcrumb label="Home" />
            <breadcrumb label="Projects" />
            <breadcrumb label="ruvi" last />
        </breadcrumbs>
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Where you are" height="80">
    <row class="p-6">
        <breadcrumbs>
            <breadcrumb label="Home" />
            <breadcrumb label="Projects" />
            <breadcrumb label="ruvi" last />
        </breadcrumbs>
    </row>
</template>
```

</div>

</div>

<div class="demo" data-demo="breadcrumbs-icons" data-title="Icons and a separator" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/breadcrumbs-icons.rui">
<div class="demo-stage" style="height:110px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub went: String,
}
</rscript>

<template title="Icons and a separator" height="110">
    <col class="p-6 gap-3">
        <breadcrumbs separator="›" separator-color="primary" active-color="primary">
            <breadcrumb label="Home" icon="home" @click="page.went = 'Home'" />
            <breadcrumb label="Files" icon="folder" @click="page.went = 'Files'" />
            <breadcrumb label="Photos" last />
        </breadcrumbs>
        <text v-if="page.went != ''" class="text-sm text-muted">To {{ page.went }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons and a separator" height="110">
    <col class="p-6 gap-3">
        <breadcrumbs separator="›" separator-color="primary" active-color="primary">
            <breadcrumb label="Home" icon="home" @click="page.went = 'Home'" />
            <breadcrumb label="Files" icon="folder" @click="page.went = 'Files'" />
            <breadcrumb label="Photos" last />
        </breadcrumbs>
        <text v-if="page.went != ''" class="text-sm text-muted">To {{ page.went }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub went: String,
}
```

</div>

</div>

## API

### `<breadcrumbs>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `separator` | text | `/` | What is between two of them. |
| `separator-color` | color | `faint` | Its color. |
| `active-color` | color | `text` | The color of the last one: where you are. |
| `gutter` | text | `sm` | The space between them: `none`, `xs`, `sm`, `md`, `lg` or `xl`. |
| `align` | text | `left` | `left`, `center` or `right`. |

What is inside it is its content.

### `<breadcrumb>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | The name of the place. |
| `icon` | text | none | An icon in front of it. |
| `last` | yes or no | no | Where you are: nothing after it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `separator` | text | `/` | What comes after it. Usually given to the `<breadcrumbs>`, for all. If not given, that of the `<breadcrumbs>` around it. |
| `separator-color` | color | `faint` | The color of that. Usually given to the `<breadcrumbs>`. If not given, that of the `<breadcrumbs>` around it. |
| `active-color` | color | `text` | Its color if it is the `last`. Usually given to the `<breadcrumbs>`. If not given, that of the `<breadcrumbs>` around it. |
| `gutter` | text | `sm` | The space before the separator. Comes from the `<breadcrumbs>`. If not given, that of the `<breadcrumbs>` around it. |
