# Loading bar

A thin line at the edge of the window while the app waits for something, like the one at the top of a web page. The page can still be used.

Put one `<loading-bar />` in the page, anywhere. Then any store can start it:

<div class="demo" data-demo="loading-bar-basic" data-title="At the top of the window" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/feedback/loading-bar-basic.rui">
<div class="demo-stage" style="height:150px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct News {
    pub text: String,
    pub busy: bool,
}

impl News {
    pub fn get(&mut self) {
        self.busy = true;
        ruvi::loading_bar::start();
    }

    pub fn came(&mut self) {
        (self.text, self.busy) = ("Three new messages.".into(), false);
        ruvi::loading_bar::stop();
    }
}
</rscript>

<template title="At the top of the window" height="150">
    <col class="p-6 gap-3">
        <loading-bar />
        <btn label="Get the news" icon="refresh" :disable="news.busy" @click="news.get" />
        <text class="text-sm text-muted">{{ news.busy ? 'One moment' : news.text }}</text>
        <!-- Stands in for a request over the network. -->
        <box v-if="news.busy" class="h-px" @timer="news.came" timer="3" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="At the top of the window" height="150">
    <col class="p-6 gap-3">
        <loading-bar />
        <btn label="Get the news" icon="refresh" :disable="news.busy" @click="news.get" />
        <text class="text-sm text-muted">{{ news.busy ? 'One moment' : news.text }}</text>
        <!-- Stands in for a request over the network. -->
        <box v-if="news.busy" class="h-px" @timer="news.came" timer="3" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct News {
    pub text: String,
    pub busy: bool,
}

impl News {
    pub fn get(&mut self) {
        self.busy = true;
        ruvi::loading_bar::start();
    }

    pub fn came(&mut self) {
        (self.text, self.busy) = ("Three new messages.".into(), false);
        ruvi::loading_bar::stop();
    }
}
```

</div>

</div>

| In an action | |
| --- | --- |
| `ruvi::loading_bar::start()` | It comes and creeps on, slower and slower. |
| `ruvi::loading_bar::set(0.4)` | How much is done, if you know. It stops creeping. |
| `ruvi::loading_bar::stop()` | It fills up and goes. |

Two things can be on their way at once: each calls `start` and `stop`, and the line goes with the last one. Without any code, `:loading="news.busy"` does the same.

Call these on the UI's thread: in an action, or in `on_background` when the work is done. All windows of an app share them: each that has a `<loading-bar />` shows it. A screen reader hears that something loads, and a number only once `set` gave one.

## API

### `<loading-bar>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `loading` | yes or no | no | Something is on its way, also without `ruvi::loading_bar::start()`. |
| `position` | text | `top` | The edge it is at: `top`, `bottom`, `left` or `right`. |
| `size` | number | `3` | How thick it is, in pixels. |
| `color` | color | `primary` | Its color: a token's name, or any color. |
| `reverse` | yes or no | no | Fills from the other end. |

| Event | When |
| --- | --- |
| `@start` | It comes. |
| `@stop` | It is full, and goes. |
