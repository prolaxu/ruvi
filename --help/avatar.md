# Avatar

Stands for a person: the initials of a name, an icon, or a few letters of your own.

<div class="demo" data-demo="avatar-basic" data-title="Avatars" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/avatar-basic.rui">
<div class="demo-stage" style="height:110px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Avatars" height="110">
    <row class="p-6 gap-3 items-center flex-wrap">
        <avatar label="Ada Lovelace" size="lg" />
        <avatar label="Grace Hopper" color="positive" />
        <avatar icon="person" color="secondary" />
        <avatar text="+3" color="dark" text-color="text" size="sm" />
        <avatar label="Square One" color="warning" square />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Avatars" height="110">
    <row class="p-6 gap-3 items-center flex-wrap">
        <avatar label="Ada Lovelace" size="lg" />
        <avatar label="Grace Hopper" color="positive" />
        <avatar icon="person" color="secondary" />
        <avatar text="+3" color="dark" text-color="text" size="sm" />
        <avatar label="Square One" color="warning" square />
    </row>
</template>
```

</div>

</div>

## Sizes

`size` goes from `xs` to `xl`; `font-size` changes only the letters.

<div class="demo" data-demo="avatar-sizes" data-title="Sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/avatar-sizes.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Sizes" height="200">
    <row class="p-6 gap-3 items-center flex-wrap">
        <avatar label="Ada Lovelace" size="xs" />
        <avatar label="Ada Lovelace" size="sm" />
        <avatar label="Ada Lovelace" />
        <avatar label="Ada Lovelace" size="lg" />
        <avatar label="Ada Lovelace" size="xl" />
        <avatar label="Ada Lovelace" size="xl" font-size="18" color="secondary" />
    </row>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sizes" height="200">
    <row class="p-6 gap-3 items-center flex-wrap">
        <avatar label="Ada Lovelace" size="xs" />
        <avatar label="Ada Lovelace" size="sm" />
        <avatar label="Ada Lovelace" />
        <avatar label="Ada Lovelace" size="lg" />
        <avatar label="Ada Lovelace" size="xl" />
        <avatar label="Ada Lovelace" size="xl" font-size="18" color="secondary" />
    </row>
</template>
```

</div>

</div>

## A picture

What is inside replaces the initials, fills the avatar and is as round as it is. Keep the `label`: screen readers say it.

```html
<avatar label="Ada Lovelace"><img src="ada.png" class="w-full h-full" /></avatar>
```

## API

### `<avatar>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | A name: shows its initials. |
| `text` | text | none | Shown as it is, instead of initials. |
| `icon` | text | none | An icon instead of text. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `text-color` | color | `on-primary` | The color of what is on it. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `font-size` | number | none | The size of the letters or the icon, in pixels. |
| `square` | yes or no | no | Square, with round corners. |

What is inside it is its content.
