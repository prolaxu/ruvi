# Icon

`<icon>` is part of the language, not of the kit. It has 874 names, from Font Awesome 4.7 and the common Material ones; a name that doesn't exist fails the build with a suggestion. Size and color are those of text.

<div class="demo" data-demo="icon-basic" data-title="Icons" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/icon-basic.rui">
<div class="demo-stage" style="height:110px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub liked: bool,
}
</rscript>

<template title="Icons" height="110">
    <row class="p-6 gap-5 items-center flex-wrap">
        <icon name="search" class="text-xl text-text" />
        <icon name="settings" class="text-xl text-muted" />
        <icon name="check" class="text-3xl text-positive" />
        <icon name="warning" class="text-3xl text-warning" />
        <btn :icon="page.liked ? 'favorite' : 'favorite_border'" flat round color="negative" aria-label="Like" @click="page.liked = !page.liked" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons" height="110">
    <row class="p-6 gap-5 items-center flex-wrap">
        <icon name="search" class="text-xl text-text" />
        <icon name="settings" class="text-xl text-muted" />
        <icon name="check" class="text-3xl text-positive" />
        <icon name="warning" class="text-3xl text-warning" />
        <btn :icon="page.liked ? 'favorite' : 'favorite_border'" flat round color="negative" aria-label="Like" @click="page.liked = !page.liked" />
    </row>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub liked: bool,
}
```

</div>

</div>

| Attribute | What it does |
| --- | --- |
| `name` | Which icon. `:name="on ? 'check' : 'close'"` follows the state. |
| `class` | `text-xl` sets the size, `text-primary` the color. |
