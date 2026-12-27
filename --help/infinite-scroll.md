# Infinite scroll

Gets more as you scroll: `@load` runs when the end of what is in it comes near.

<div class="demo" data-demo="infinite-scroll-basic" data-title="More at the end" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/infinite-scroll-basic.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 1000)]
    pub news: Vec<News>,
    pub loading: bool,
    /// The last page was there.
    pub all: bool,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<News>>,
}

#[derive(ruvi::Item)]
pub struct News {
    pub n: u32,
}

impl Page {
    pub fn more(&mut self) {
        self.loading = true;
        let from = self.news.len() as u32;
        self.load.run(move || ask_server(from));
    }

    pub fn on_background(&mut self) {
        while let Some(more) = self.load.take() {
            self.all = more.is_empty();
            self.news.extend(more);
            self.loading = false;
        }
    }
}

/// Stands in for a request over the network.
fn ask_server(from: u32) -> Vec<News> {
    (from + 1..=(from + 20).min(100)).map(|n| News { n }).collect()
}
</rscript>

<template title="More at the end" height="330">
    <col class="p-6">
        <scroll class="h-72 p-px rounded-xl border border-line bg-surface">
            <infinite-scroll offset="100" :loading="page.loading" :disable="page.all" @load="page.more">
                <list separator>
                    <item v-for="n in page.news" virtual><text class="text-sm text-text">News {{ n.n }}</text></item>
                </list>
                <box v-if="page.all" class="p-4"><text class="text-sm text-muted">That was all.</text></box>
            </infinite-scroll>
        </scroll>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="More at the end" height="330">
    <col class="p-6">
        <scroll class="h-72 p-px rounded-xl border border-line bg-surface">
            <infinite-scroll offset="100" :loading="page.loading" :disable="page.all" @load="page.more">
                <list separator>
                    <item v-for="n in page.news" virtual><text class="text-sm text-text">News {{ n.n }}</text></item>
                </list>
                <box v-if="page.all" class="p-4"><text class="text-sm text-muted">That was all.</text></box>
            </infinite-scroll>
        </scroll>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 1000)]
    pub news: Vec<News>,
    pub loading: bool,
    /// The last page was there.
    pub all: bool,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<News>>,
}

#[derive(ruvi::Item)]
pub struct News {
    pub n: u32,
}

impl Page {
    pub fn more(&mut self) {
        self.loading = true;
        let from = self.news.len() as u32;
        self.load.run(move || ask_server(from));
    }

    pub fn on_background(&mut self) {
        while let Some(more) = self.load.take() {
            self.all = more.is_empty();
            self.news.extend(more);
            self.loading = false;
        }
    }
}

/// Stands in for a request over the network.
fn ask_server(from: u32) -> Vec<News> {
    (from + 1..=(from + 20).min(100)).map(|n| News { n }).collect()
}
```

</div>

</div>

It goes by what it is in, a `<scroll>` or the page. If what is there doesn't fill that yet, it asks again until it does.

- Bind `loading` to what says that a request is on its way. It never asks a second time before that ends, and shows a spinner, or what you put in the slot `loading`.
- Bind `disable` to what says that there is no more. An empty answer alone doesn't make it ask again and again, and neither does a request that failed: it waits until you scroll away and back, or until there is more in it.
- `offset` is how many pixels ahead of the end it asks: more for a slow server, `0` for only when the end shows.

A `v-for` shows 100 rows at most. For more, give the list a greater `max`, and `virtual` to the rows, so that only those in view cost anything:

```rust
#[ruvi(max = 10000)]
pub posts: Vec<Post>,
```

To start over, after another search for example, empty the list and set `disable` back to false in the same action.

## More at the top

With `reverse` it starts at the end and asks when the beginning comes near, for chats and logs. What you read stays in place while more comes above it. Something added at the end shows if you were at the end, and else doesn't move what you read.

<div class="demo" data-demo="infinite-scroll-reverse" data-title="A chat: more at the top" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/infinite-scroll-reverse.rui">
<div class="demo-stage" style="height:372px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Chat {
    #[ruvi(max = 1000)]
    pub said: Vec<Message>,
    pub draft: String,
    pub loading: bool,
    /// The number of the oldest one that is here.
    pub oldest: i32,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<Message>>,
}

#[derive(ruvi::Item)]
pub struct Message {
    pub text: String,
    pub mine: bool,
}

impl Chat {
    pub fn init(&mut self) {
        self.oldest = 60;
    }

    pub fn older(&mut self) {
        self.loading = true;
        let to = self.oldest;
        self.load.run(move || {
            let one = |n: i32| Message { text: format!("Message {n}"), mine: n % 3 == 0 };
            ((to - 14).max(1)..=to).map(one).collect()
        });
    }

    pub fn on_background(&mut self) {
        while let Some(older) = self.load.take() {
            self.oldest -= older.len() as i32;
            self.said.splice(0..0, older);
            self.loading = false;
        }
    }

    pub fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        if !text.trim().is_empty() {
            self.said.push(Message { text, mine: true });
        }
    }
}
</rscript>

<template title="A chat: more at the top" height="372">
    <col class="p-6 gap-3">
        <scroll class="h-64 rounded-xl border border-line bg-surface">
            <infinite-scroll reverse offset="50" :loading="chat.loading" :disable="chat.oldest == 0" @load="chat.older">
                <row v-for="m in chat.said" virtual class="h-11 px-3 items-center" :justify="m.mine ? 'end' : 'start'">
                    <box class="w-fit px-3 py-1.5 rounded-xl" :class="{ 'bg-primary': m.mine, 'bg-surface-2': !m.mine }">
                        <text class="text-sm" :class="{ 'text-on-primary': m.mine, 'text-text': !m.mine }">{{ m.text }}</text>
                    </box>
                </row>
            </infinite-scroll>
        </scroll>
        <input v-model="chat.draft" placeholder="Say something" aria-label="Message" @submit="chat.send" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A chat: more at the top" height="372">
    <col class="p-6 gap-3">
        <scroll class="h-64 rounded-xl border border-line bg-surface">
            <infinite-scroll reverse offset="50" :loading="chat.loading" :disable="chat.oldest == 0" @load="chat.older">
                <row v-for="m in chat.said" virtual class="h-11 px-3 items-center" :justify="m.mine ? 'end' : 'start'">
                    <box class="w-fit px-3 py-1.5 rounded-xl" :class="{ 'bg-primary': m.mine, 'bg-surface-2': !m.mine }">
                        <text class="text-sm" :class="{ 'text-on-primary': m.mine, 'text-text': !m.mine }">{{ m.text }}</text>
                    </box>
                </row>
            </infinite-scroll>
        </scroll>
        <input v-model="chat.draft" placeholder="Say something" aria-label="Message" @submit="chat.send" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Chat {
    #[ruvi(max = 1000)]
    pub said: Vec<Message>,
    pub draft: String,
    pub loading: bool,
    /// The number of the oldest one that is here.
    pub oldest: i32,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<Message>>,
}

#[derive(ruvi::Item)]
pub struct Message {
    pub text: String,
    pub mine: bool,
}

impl Chat {
    pub fn init(&mut self) {
        self.oldest = 60;
    }

    pub fn older(&mut self) {
        self.loading = true;
        let to = self.oldest;
        self.load.run(move || {
            let one = |n: i32| Message { text: format!("Message {n}"), mine: n % 3 == 0 };
            ((to - 14).max(1)..=to).map(one).collect()
        });
    }

    pub fn on_background(&mut self) {
        while let Some(older) = self.load.take() {
            self.oldest -= older.len() as i32;
            self.said.splice(0..0, older);
            self.loading = false;
        }
    }

    pub fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        if !text.trim().is_empty() {
            self.said.push(Message { text, mine: true });
        }
    }
}
```

</div>

</div>

Put what comes in front of the list: `self.said.splice(0..0, older)`.

It has its own state, so it can't be in the rows of a `virtual` list.

## API

### `<infinite-scroll>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `loading` | yes or no | no | More is on its way: `@load` waits, and the slot `loading` shows. |
| `disable` | yes or no | no | There is no more, or not now. |
| `offset` | number | `500` | It asks so many pixels before the end comes into view. |
| `reverse` | yes or no | no | More comes at the top. It starts at the end and stays there while something is added below; what you read stays in place while more comes above. |

| Event | When |
| --- | --- |
| `@load` | It is time to get more. |

What is inside it is its content.
