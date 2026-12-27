# File

A field for one file or several, to choose or to drop on it.

## Basic

`v-model` is a `String` with the path. With `multiple` it has a path in each line, and `ruvi::paths(&self.papers)` gives them as `PathBuf`s. New files take the place of those that were there, or are added to them with `append`.

<div class="demo" data-demo="file-basic" data-title="Files" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/file-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Letter {
    pub photo: String,
    pub papers: String,
}
</rscript>

<template title="Files" height="260">
    <col class="p-6 gap-3">
        <file v-model="letter.photo" label="Photo" accept="image/*" clearable />
        <file v-model="letter.papers" label="Papers" multiple append use-chips counter max-files="5" max-file-size="10000000" accept=".pdf, .docx, .txt"
              hint="PDF, Word or text, up to 10 MB each" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Files" height="260">
    <col class="p-6 gap-3">
        <file v-model="letter.photo" label="Photo" accept="image/*" clearable />
        <file v-model="letter.papers" label="Papers" multiple append use-chips counter max-files="5" max-file-size="10000000" accept=".pdf, .docx, .txt"
              hint="PDF, Word or text, up to 10 MB each" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Letter {
    pub photo: String,
    pub papers: String,
}
```

</div>

</div>

A click opens the desktop's dialog. Files can be dropped on Windows, on a Mac and on Linux with X11. On Wayland, in a browser and on phones the window isn't told about them; [more about that](../platforms.md#files-that-are-dropped). The example here is in a browser, so nothing can be chosen in it either.

## What it takes

| | |
| --- | --- |
| `accept` | The kinds, with commas: `.pdf`, `image/*`, `application/pdf`. |
| `max-file-size` | Bytes in one file. |
| `max-total-size` | Bytes in all of them. |
| `max-files` | How many, with `multiple`. |

The desktop tells only a file's name, so `accept` looks at how that ends. Someone can rename a file; look at what is in it before you trust it.

What isn't taken is said under the field, in [the app's language](../theming.md#the-kits-words). `@rejected` gets the paths, and the reasons in the same lines: `accept`, `max-file-size`, `max-total-size`, `max-files`, `duplicate`, or `unreadable` for a folder or a file that went away.

```rust
pub fn refused(&mut self, files: String, reasons: String) {
    for (file, reason) in ruvi::paths(&files).zip(reasons.lines()) {
        println!("{}: {reason}", file.display());
    }
}
```

## Reading it

The field has only the path. Read the file on another thread: a big one, or one on a slow disk, would freeze the window.

<div class="demo" data-demo="file-read" data-title="Read a file" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/file-read.rui">
<div class="demo-stage" style="height:160px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
use std::path::PathBuf;

#[derive(ruvi::Store)]
pub struct Reader {
    pub path: String,
    pub words: u32,
    pub busy: bool,
    pub error: String,
    #[ruvi(skip)]
    read: ruvi::Background<Result<String, String>>,
}

impl Reader {
    /// Runs when a file was chosen. The reading itself is on another thread.
    pub fn open(&mut self) {
        let path = PathBuf::from(&self.path);
        (self.words, self.busy) = (0, !self.path.is_empty());
        self.error.clear();
        if self.busy {
            self.read
                .run(move || std::fs::read_to_string(path).map_err(|e| e.to_string()));
        }
    }

    pub fn on_background(&mut self) {
        while let Some(text) = self.read.take() {
            self.busy = false;
            match text {
                Ok(text) => self.words = text.split_whitespace().count() as u32,
                Err(error) => self.error = error,
            }
        }
    }
}
</rscript>

<template title="Read a file" height="160">
    <col class="p-6 gap-3">
        <file v-model="reader.path" label="Text" accept="text/*" :loading="reader.busy" :error="reader.error != ''" :error-message="reader.error" @change="reader.open" />
        <text class="text-sm text-muted">{{ reader.words }} words</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Read a file" height="160">
    <col class="p-6 gap-3">
        <file v-model="reader.path" label="Text" accept="text/*" :loading="reader.busy" :error="reader.error != ''" :error-message="reader.error" @change="reader.open" />
        <text class="text-sm text-muted">{{ reader.words }} words</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
use std::path::PathBuf;

#[derive(ruvi::Store)]
pub struct Reader {
    pub path: String,
    pub words: u32,
    pub busy: bool,
    pub error: String,
    #[ruvi(skip)]
    read: ruvi::Background<Result<String, String>>,
}

impl Reader {
    /// Runs when a file was chosen. The reading itself is on another thread.
    pub fn open(&mut self) {
        let path = PathBuf::from(&self.path);
        (self.words, self.busy) = (0, !self.path.is_empty());
        self.error.clear();
        if self.busy {
            self.read
                .run(move || std::fs::read_to_string(path).map_err(|e| e.to_string()));
        }
    }

    pub fn on_background(&mut self) {
        while let Some(text) = self.read.take() {
            self.busy = false;
            match text {
                Ok(text) => self.words = text.split_whitespace().count() as u32,
                Err(error) => self.error = error,
            }
        }
    }
}
```

</div>

</div>

## In a form

It takes [`rules`](form.md#rules), like every field.

<div class="demo" data-demo="file-form" data-title="In a form" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/file-form.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Job {
    pub name: String,
    pub letter: String,
    pub sent: bool,
}

impl Job {
    pub fn send(&mut self) {
        self.sent = true;
    }
}
</rscript>

<template title="In a form" height="280">
    <form class="p-6 gap-3" greedy @submit="job.send">
        <input v-model="job.name" label="Name" :rules="[required]" />
        <file v-model="job.letter" label="Letter" accept=".pdf" :rules="[required('Add your letter')]" />
        <row class="gap-3 items-center">
            <btn type="submit" label="Send" />
            <text v-if="job.sent" class="text-sm text-positive">Sent</text>
        </row>
    </form>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In a form" height="280">
    <form class="p-6 gap-3" greedy @submit="job.send">
        <input v-model="job.name" label="Name" :rules="[required]" />
        <file v-model="job.letter" label="Letter" accept=".pdf" :rules="[required('Add your letter')]" />
        <row class="gap-3 items-center">
            <btn type="submit" label="Send" />
            <text v-if="job.sent" class="text-sm text-positive">Sent</text>
        </row>
    </form>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Job {
    pub name: String,
    pub letter: String,
    pub sent: bool,
}

impl Job {
    pub fn send(&mut self) {
        self.sent = true;
    }
}
```

</div>

</div>

## Looks

<div class="demo" data-demo="file-looks" data-title="Looks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/file-looks.rui">
<div class="demo-stage" style="height:440px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Looks {
    #[ruvi(default = "/home/ada/notes.txt")]
    pub one: String,
    #[ruvi(default = "/home/ada/sea.jpg\n/home/ada/hills at noon.jpg\n/home/ada/town.png")]
    pub many: String,
}
</rscript>

<template title="Looks" height="440">
    <col class="p-6 gap-3">
        <file v-model="looks.one" label="Outlined" outlined clearable />
        <file v-model="looks.one" label="Filled" filled dense>
            <template #prepend><icon name="description" class="text-sm text-muted" /></template>
        </file>
        <file v-model="looks.many" label="With chips" multiple use-chips counter />
        <file v-model="looks.one" label="Something is wrong" error error-message="The server didn't want it" />
        <file v-model="looks.one" label="Off" disable />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks" height="440">
    <col class="p-6 gap-3">
        <file v-model="looks.one" label="Outlined" outlined clearable />
        <file v-model="looks.one" label="Filled" filled dense>
            <template #prepend><icon name="description" class="text-sm text-muted" /></template>
        </file>
        <file v-model="looks.many" label="With chips" multiple use-chips counter />
        <file v-model="looks.one" label="Something is wrong" error error-message="The server didn't want it" />
        <file v-model="looks.one" label="Off" disable />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Looks {
    #[ruvi(default = "/home/ada/notes.txt")]
    pub one: String,
    #[ruvi(default = "/home/ada/sea.jpg\n/home/ada/hills at noon.jpg\n/home/ada/town.png")]
    pub many: String,
}
```

</div>

</div>

For a list with sizes and how far each is sent, there is the [uploader](uploader.md).

## A box of your own

Any box takes files with [`@drop-files`](../guide.md#dropped-files). `@drag-files` says that some are held over the window.

<div class="demo" data-demo="drop-files" data-title="Your own box" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/drop-files.rui">
<div class="demo-stage" style="height:200px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Album {
    pub files: String,
    pub over: bool,
}

impl Album {
    pub fn add(&mut self, files: String) {
        self.files = files;
    }

    pub fn choose(&mut self) {
        ruvi::Files::new()
            .filter("Pictures", &["png", "jpg"])
            .open_many_here();
    }
}
</rscript>

<template title="Your own box" height="200">
    <col class="p-6">
        <col class="p-6 gap-3 rounded-xl items-center bg-surface-2" :border="album.over ? '2 ' + $primary : '2 ' + $line"
             @drop-files="album.add" @drag-files="album.over = $event">
            <text class="text-sm text-center">{{ album.over ? 'Let go' : album.files == '' ? 'Drop pictures here' : file_name(album.files) }}</text>
            <btn flat label="Choose pictures" @click="album.choose" />
        </col>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Your own box" height="200">
    <col class="p-6">
        <col class="p-6 gap-3 rounded-xl items-center bg-surface-2" :border="album.over ? '2 ' + $primary : '2 ' + $line"
             @drop-files="album.add" @drag-files="album.over = $event">
            <text class="text-sm text-center">{{ album.over ? 'Let go' : album.files == '' ? 'Drop pictures here' : file_name(album.files) }}</text>
            <btn flat label="Choose pictures" @click="album.choose" />
        </col>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Album {
    pub files: String,
    pub over: bool,
}

impl Album {
    pub fn add(&mut self, files: String) {
        self.files = files;
    }

    pub fn choose(&mut self) {
        ruvi::Files::new()
            .filter("Pictures", &["png", "jpg"])
            .open_many_here();
    }
}
```

</div>

</div>

## In a test

```rust
screen.choose_files(["a.png"]); // what the next dialog answers
screen.click("Photo");
screen.settle();
screen.drop_files("Papers", ["b.pdf", "c.pdf"]);
```

## Keyboard

| Key | |
| --- | --- |
| Enter, Space | Opens the dialog. |
| Tab | Goes on to the button that empties it, and those of the chips. |

## API

### `<file>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The path, or one in each line. |
| `label` | text | none | What it is for, above the names. |
| `multiple` | yes or no | no | More than one file. |
| `append` | yes or no | no | New files are added to those that are there. Without it they take their place. |
| `accept` | text | none | The kinds of files, with commas: `.pdf`, `image/*`, `image/png`. Any, if there is none. |
| `max-file-size` | number | `0` | The most bytes a file has; 0 for no limit. |
| `max-total-size` | number | `0` | The most bytes all of them have together; 0 for no limit. |
| `max-files` | number | `0` | The most files; 0 for no limit. |
| `placeholder` | text | none | Shown while it is empty, instead of "Choose a file". |
| `display-value` | text | none | Shown instead of the names. |
| `use-chips` | yes or no | no | Each file is a chip, which has a button that removes it. Shows 20. |
| `prefix` | text | none | Text in front of the names. |
| `suffix` | text | none | Text after them. |
| `counter` | yes or no | no | Shows how many there are under the field, and how much is in them. |
| `counter-label` | text | none | Shown there instead. |
| `clearable` | yes or no | no | Has a button that empties it, while something is in it. |
| `loading` | yes or no | no | Shows a spinner. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while files are held over the window. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `color` | color | `primary` | Its color while files are held over the window. |
| `label-color` | color | `muted` | The color of the label. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while files are held over the window. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall. |
| `readonly` | yes or no | no | Only shows it: no clicks, drops, keys or focus. |
| `disable` | yes or no | no | Grayed out: no clicks, drops, keys or focus. |

| Event | When |
| --- | --- |
| `@change` | Files were taken or removed. |
| `@clear` | The button that empties it was clicked. |
| `@rejected` | Files weren't taken: their paths, and why, a line for each. That is `accept`, `max-file-size`, `max-total-size`, `max-files`, `duplicate` or `unreadable`. The field shows it as well. |

Slots: `#prepend`, `#append`.
