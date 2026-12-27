# Pull to refresh

Gets what is new when it is pulled down at its top, by finger or mouse.

<div class="demo" data-demo="pull-to-refresh-basic" data-title="Pull it down at its top" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/pull-to-refresh-basic.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub loading: bool,
    pub round: u32,
    pub news: Vec<News>,
}

#[derive(ruvi::Item)]
pub struct News {
    pub name: String,
    pub when: String,
}

impl Page {
    pub fn init(&mut self) {
        self.news = (1..=12).map(|n| News { name: format!("Message {n}"), when: format!("{n} hours ago") }).collect();
    }
    /// An app asks its server here, and sets `loading` back once it answered.
    pub fn fetch(&mut self) {
        self.loading = true;
    }
    pub fn came(&mut self) {
        self.loading = false;
        self.round += 1;
        self.news.insert(0, News { name: format!("New message {}", self.round), when: "Now".into() });
    }
}
</rscript>

<template title="Pull it down at its top" height="420">
    <col class="p-6 gap-3">
        <scroll class="h-[300] rounded-xl border border-line bg-surface">
            <pull-to-refresh :loading="page.loading" @refresh="page.fetch">
                <list separator>
                    <item v-for="n in page.news"><item-section><item-label :label="n.name" /><item-label caption :label="n.when" /></item-section></item>
                </list>
            </pull-to-refresh>
        </scroll>
        <row class="gap-3 items-center">
            <btn label="Refresh" icon="refresh" outline :loading="page.loading" @click="page.fetch" />
            <btn v-if="page.loading" flat label="Let it arrive" @click="page.came" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Pull it down at its top" height="420">
    <col class="p-6 gap-3">
        <scroll class="h-[300] rounded-xl border border-line bg-surface">
            <pull-to-refresh :loading="page.loading" @refresh="page.fetch">
                <list separator>
                    <item v-for="n in page.news"><item-section><item-label :label="n.name" /><item-label caption :label="n.when" /></item-section></item>
                </list>
            </pull-to-refresh>
        </scroll>
        <row class="gap-3 items-center">
            <btn label="Refresh" icon="refresh" outline :loading="page.loading" @click="page.fetch" />
            <btn v-if="page.loading" flat label="Let it arrive" @click="page.came" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub loading: bool,
    pub round: u32,
    pub news: Vec<News>,
}

#[derive(ruvi::Item)]
pub struct News {
    pub name: String,
    pub when: String,
}

impl Page {
    pub fn init(&mut self) {
        self.news = (1..=12).map(|n| News { name: format!("Message {n}"), when: format!("{n} hours ago") }).collect();
    }
    /// An app asks its server here, and sets `loading` back once it answered.
    pub fn fetch(&mut self) {
        self.loading = true;
    }
    pub fn came(&mut self) {
        self.loading = false;
        self.round += 1;
        self.news.insert(0, News { name: format!("New message {}", self.round), when: "Now".into() });
    }
}
```

</div>

</div>

- `@refresh` runs when it was pulled far enough and let go. Set what `:loading` is bound to there, and set it back when the answer is in. Until then a spinner shows, and it can't be pulled again.
- It goes by what it is in, a `<scroll>` or the page: only when that is at its top does it move. It can also be around a `<scroll>`.
- `disable` turns it off, with its button.

## Without pulling

For the keyboard and for screen readers there is a button "Refresh" before the content. It shows once Tab gets to it. With a mouse nobody expects to pull a list, so put a button of your own near it as well, as in the example.

The name of the button is the word `refresh`; see [words](../theming.md#the-kits-words).

## API

### `<pull-to-refresh>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `loading` | yes or no | no | It is on its way: a spinner shows, and nothing is asked for again. |
| `disable` | yes or no | no | It can't be pulled, and has no button. |
| `color` | color | `primary` | The color of the icon. |
| `bg-color` | color | `surface` | And of the circle around it. |
| `icon` | text | `refresh` | The icon that shows while it is pulled. |

| Event | When |
| --- | --- |
| `@refresh` | Get what is new. Set what `loading` is bound to, until it is there. |

What is inside it is its content.
