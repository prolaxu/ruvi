# Tree

Folders and files. The store has one flat list of the rows that show, each with its `level`; opening a folder puts its rows in the list. With the keyboard, Right opens a folder and Left closes it.

<div class="demo" data-demo="tree-basic" data-title="A tree" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/tree-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub shown: Vec<File>,
    src_open: bool,
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub level: i32,
    pub open: bool,
    pub leaf: bool,
}

impl Page {
    pub fn init(&mut self) {
        self.src_open = true;
        self.fill();
    }

    /// The rows that show: what is in a closed folder isn't in the list.
    fn fill(&mut self) {
        let row = |name: &str, level, open, leaf| File { name: name.into(), level, open, leaf };
        self.shown = vec![row("src", 0, self.src_open, false)];
        if self.src_open {
            self.shown.push(row("lib.rs", 1, false, true));
            self.shown.push(row("main.rs", 1, false, true));
        }
        self.shown.push(row("Cargo.toml", 0, false, true));
    }

    pub fn toggle(&mut self) {
        self.src_open = !self.src_open;
        self.fill();
    }

    pub fn pick(&mut self, i: usize) {
        self.picked = self.shown[i].name.clone();
    }
}
</rscript>

<template title="A tree" height="260">
    <col class="p-6 gap-3">
        <col class="gap-0.5">
            <tree-item v-for="(f, i) in page.shown" :label="f.name" :level="f.level" :open="f.open" :leaf="f.leaf"
                       :selected="f.name == page.picked" @toggled="page.toggle" @click="page.pick(i)" />
        </col>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A tree" height="260">
    <col class="p-6 gap-3">
        <col class="gap-0.5">
            <tree-item v-for="(f, i) in page.shown" :label="f.name" :level="f.level" :open="f.open" :leaf="f.leaf"
                       :selected="f.name == page.picked" @toggled="page.toggle" @click="page.pick(i)" />
        </col>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub shown: Vec<File>,
    src_open: bool,
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub level: i32,
    pub open: bool,
    pub leaf: bool,
}

impl Page {
    pub fn init(&mut self) {
        self.src_open = true;
        self.fill();
    }

    /// The rows that show: what is in a closed folder isn't in the list.
    fn fill(&mut self) {
        let row = |name: &str, level, open, leaf| File { name: name.into(), level, open, leaf };
        self.shown = vec![row("src", 0, self.src_open, false)];
        if self.src_open {
            self.shown.push(row("lib.rs", 1, false, true));
            self.shown.push(row("main.rs", 1, false, true));
        }
        self.shown.push(row("Cargo.toml", 0, false, true));
    }

    pub fn toggle(&mut self) {
        self.src_open = !self.src_open;
        self.fill();
    }

    pub fn pick(&mut self, i: usize) {
        self.picked = self.shown[i].name.clone();
    }
}
```

</div>

</div>

## Icons

`icon` goes in front of the name, and what is inside a `<tree-item>` at the end. A long name ends in `…`. `disable` grays a row out.

<div class="demo" data-demo="tree-icons" data-title="Icons and more at the end" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/lists/tree-icons.rui">
<div class="demo-stage" style="height:220px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Icons and more at the end" height="220">
    <col class="p-6 gap-0.5">
        <tree-item label="src" icon="folder" color="warning" open><badge label="2" /></tree-item>
        <tree-item label="lib.rs" icon="file" level="1" leaf selected />
        <tree-item label="a-file-with-a-name-that-is-longer-than-the-window-is-wide.rs" icon="file" level="1" leaf />
        <tree-item label="target" icon="folder" color="warning" disable />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons and more at the end" height="220">
    <col class="p-6 gap-0.5">
        <tree-item label="src" icon="folder" color="warning" open><badge label="2" /></tree-item>
        <tree-item label="lib.rs" icon="file" level="1" leaf selected />
        <tree-item label="a-file-with-a-name-that-is-longer-than-the-window-is-wide.rs" icon="file" level="1" leaf />
        <tree-item label="target" icon="folder" color="warning" disable />
    </col>
</template>
```

</div>

</div>

Its rows are all as high, so a tree of thousands can be `virtual`, as in a [list](list.md).

## API

### `<tree-item>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | **needed** | The text. |
| `level` | number | `0` | How deep it is, from 0. |
| `open` | yes or no | no | What is in it shows: the arrow points down. |
| `leaf` | yes or no | no | Nothing in it: no arrow. |
| `selected` | yes or no | no | Highlighted. |
| `icon` | text | none | An icon in front of the text. |
| `color` | color | `muted` | The color of the icon. |
| `selected-color` | color | `primary` | The color of the highlight. |
| `dense` | yes or no | no | Less high. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@toggled` | Its arrow was clicked, or Right or Left pressed to open or close it. |

What is inside it is its content.
