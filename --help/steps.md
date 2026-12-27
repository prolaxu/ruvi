# Steps

The steps of a task, and which one the user is at.

<div class="demo" data-demo="steps-basic" data-title="Steps of a task" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/steps-basic.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub at: i32,
}
</rscript>

<template title="Steps of a task" height="190">
    <col class="p-6 gap-5">
        <steps>
            <step v-model="page.at" index="1" title="Cart" />
            <step v-model="page.at" index="2" title="Address" />
            <step v-model="page.at" index="3" title="Pay" last />
        </steps>
        <row class="gap-3">
            <btn label="Back" flat :disable="page.at == 1" @click="page.at -= 1" />
            <btn label="Next" :disable="page.at == 3" @click="page.at += 1" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Steps of a task" height="190">
    <col class="p-6 gap-5">
        <steps>
            <step v-model="page.at" index="1" title="Cart" />
            <step v-model="page.at" index="2" title="Address" />
            <step v-model="page.at" index="3" title="Pay" last />
        </steps>
        <row class="gap-3">
            <btn label="Back" flat :disable="page.at == 1" @click="page.at -= 1" />
            <btn label="Next" :disable="page.at == 3" @click="page.at += 1" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 2)]
    pub at: i32,
}
```

</div>

</div>

In a `vertical` one, a step can have something in it, which shows while the user is at that step. The steps before it are done, unless `done` says otherwise.

<div class="demo" data-demo="steps-vertical" data-title="What to do in each step" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/navigation/steps-vertical.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 1)]
    pub at: i32,
}
</rscript>

<template title="What to do in each step" height="300">
    <col class="p-6">
        <steps vertical>
            <step v-model="page.at" index="1" title="Cart" caption="Two things">
                <btn label="Next" dense @click="page.at = 2" />
            </step>
            <step v-model="page.at" index="2" title="Address" icon="home">
                <btn label="Next" dense @click="page.at = 3" />
            </step>
            <step v-model="page.at" index="3" title="Pay" error caption="The card was refused" last>
                <btn label="Try again" dense @click="page.at = 1" />
            </step>
        </steps>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="What to do in each step" height="300">
    <col class="p-6">
        <steps vertical>
            <step v-model="page.at" index="1" title="Cart" caption="Two things">
                <btn label="Next" dense @click="page.at = 2" />
            </step>
            <step v-model="page.at" index="2" title="Address" icon="home">
                <btn label="Next" dense @click="page.at = 3" />
            </step>
            <step v-model="page.at" index="3" title="Pay" error caption="The card was refused" last>
                <btn label="Try again" dense @click="page.at = 1" />
            </step>
        </steps>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = 1)]
    pub at: i32,
}
```

</div>

</div>

In a narrow window, `contracted` leaves only the numbers.

## API

### `<steps>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `vertical` | yes or no | no | Above each other. What is in a `<step>` shows while one is at it. |
| `contracted` | yes or no | no | No titles in windows narrower than 640 pixels. |
| `header-nav` | yes or no | yes | A click on a step goes there. |

What is inside it is its content.

### `<step>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | number | **needed** | The step one is at, from 1. |
| `index` | number | **needed** | Which one this is, from 1. |
| `title` | text | **needed** | What is done in it. |
| `caption` | text | none | A smaller line under the title. |
| `prefix` | text | none | Shown in place of the number. |
| `icon` | text | none | An icon in place of the number. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `done` | yes or no | none | It is finished. Without this, those before the one at hand are. |
| `done-icon` | text | `check` | The icon of a finished one. |
| `error` | yes or no | no | Something in it is wrong. |
| `error-icon` | text | `warning` | The icon of one with an error. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |
| `last` | yes or no | no | No line after it. |
| `vertical` | yes or no | no | Comes from the `<steps>`. If not given, that of the `<steps>` around it. |
| `contracted` | yes or no | no | Comes from the `<steps>`. If not given, that of the `<steps>` around it. |
| `header-nav` | yes or no | yes | A click on it goes there. Usually given to the `<steps>`. If not given, that of the `<steps>` around it. |

What is inside it is its content.
