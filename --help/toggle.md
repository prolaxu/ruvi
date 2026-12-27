# Toggle

A switch for a setting that works at once.

<div class="demo" data-demo="toggle-basic" data-title="Switches" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/toggle-basic.rui">
<div class="demo-stage" style="height:170px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub wifi: bool,
    pub alarm: bool,
    pub off: bool,
}
</rscript>

<template title="Switches" height="170">
    <col class="p-6 gap-2">
        <toggle v-model="page.wifi" label="Wi-Fi" />
        <toggle v-model="page.alarm" label="Alarm" color="negative" />
        <toggle v-model="page.off" label="Not available" disable />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Switches" height="170">
    <col class="p-6 gap-2">
        <toggle v-model="page.wifi" label="Wi-Fi" />
        <toggle v-model="page.alarm" label="Alarm" color="negative" />
        <toggle v-model="page.off" label="Not available" disable />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub wifi: bool,
    pub alarm: bool,
    pub off: bool,
}
```

</div>

</div>

## Icons and sizes

The icon sits in the knob, and can differ for on and off.

<div class="demo" data-demo="toggle-more" data-title="Icons and sizes" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/toggle-more.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub night: bool,
    pub small: bool,
    pub kept: bool,
}
</rscript>

<template title="Icons and sizes" height="210">
    <col class="p-6 gap-3">
        <toggle v-model="page.night" label="Night" size="lg" checked-icon="dark_mode" unchecked-icon="light_mode" />
        <toggle v-model="page.small" label="Small, with the text in front" size="sm" left-label />
        <toggle v-model="page.kept" label="Always in its color" color="positive" keep-color />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons and sizes" height="210">
    <col class="p-6 gap-3">
        <toggle v-model="page.night" label="Night" size="lg" checked-icon="dark_mode" unchecked-icon="light_mode" />
        <toggle v-model="page.small" label="Small, with the text in front" size="sm" left-label />
        <toggle v-model="page.kept" label="Always in its color" color="positive" keep-color />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = true)]
    pub night: bool,
    pub small: bool,
    pub kept: bool,
}
```

</div>

</div>

## API

### `<toggle>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | yes or no | **needed** | Whether it is on. |
| `label` | text | none | The text next to it. |
| `left-label` | yes or no | no | Puts the text in front of it. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `keep-color` | yes or no | no | Keeps the color, faintly, while it is off. |
| `icon` | text | none | An icon in the knob. |
| `checked-icon` | text | none | The icon while it is on; the same as `icon` if not given. |
| `unchecked-icon` | text | none | The icon while it is off; the same as `icon` if not given. |
| `icon-color` | color | `on-knob` | The color of the icon. |
| `size` | text | `md` | `xs`, `sm`, `md`, `lg` or `xl`. |
| `error` | yes or no | no | Something is wrong: a red edge, and `error-message` under the text. |
| `error-message` | text | none | What is wrong. |
| `dense` | yes or no | no | Less space around it. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

What is inside it is its content.
