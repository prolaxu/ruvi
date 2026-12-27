# Uploader

A box to drop files on, with a list of them and how far each is.

## Basic

ruvi sends nothing by itself. The files are a list in your store: `@added` hands you the new ones, `@upload` says that the button was clicked, and what you write in the list shows.

<div class="demo" data-demo="uploader-basic" data-title="Uploader" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/uploader-basic.rui">
<div class="demo-stage" style="height:420px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Paper {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub status: String,
    pub progress: f32,
    pub error: String,
}

#[derive(ruvi::Store)]
pub struct Sending {
    #[ruvi(max = 10)]
    pub files: Vec<Paper>,
    pub busy: bool,
}

impl Sending {
    pub fn init(&mut self) {
        let paper = |name: &str, size, status: &str| Paper {
            name: name.into(),
            size,
            status: status.into(),
            ..Default::default()
        };
        self.files = vec![
            paper("Contract.pdf", 182_000, "uploaded"),
            paper("Photos of the house.zip", 24_600_000, ""),
            paper("Notes.txt", 1_300, ""),
        ];
    }

    pub fn add(&mut self, files: String) {
        for path in ruvi::paths(&files) {
            self.files.push(Paper {
                name: path.file_name().unwrap_or_default().to_string_lossy().into(),
                size: std::fs::metadata(&path).map_or(0, |m| m.len()),
                path: path.display().to_string(),
                ..Default::default()
            });
        }
    }

    pub fn remove(&mut self, index: i32) {
        self.files.remove(index as usize);
    }

    /// Here an app starts to send them.
    pub fn start(&mut self) {
        self.busy = true;
        self.go_on();
    }

    pub fn stop(&mut self) {
        self.busy = false;
        for f in self.files.iter_mut().filter(|f| f.status == "uploading") {
            f.status = "failed".into();
            f.error = "Stopped".into();
        }
    }

    /// And here it hears how far it is.
    pub fn go_on(&mut self) {
        for f in self.files.iter_mut().filter(|f| f.status != "uploaded") {
            f.progress = if f.status == "uploading" { f.progress + 0.3 } else { 0.1 };
            f.status = if f.progress < 1.0 { "uploading" } else { "uploaded" }.into();
        }
        self.busy = self.files.iter().any(|f| f.status == "uploading");
    }
}
</rscript>

<template title="Uploader" height="420">
    <col class="p-6 gap-3">
        <uploader :files="sending.files" label="Papers" multiple max-files="10" max-file-size="50000000" :uploading="sending.busy"
                  @added="sending.add" @removed="sending.remove" @upload="sending.start" @abort="sending.stop" />
        <btn flat label="A moment later" :disable="!sending.busy" @click="sending.go_on" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Uploader" height="420">
    <col class="p-6 gap-3">
        <uploader :files="sending.files" label="Papers" multiple max-files="10" max-file-size="50000000" :uploading="sending.busy"
                  @added="sending.add" @removed="sending.remove" @upload="sending.start" @abort="sending.stop" />
        <btn flat label="A moment later" :disable="!sending.busy" @click="sending.go_on" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Paper {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub status: String,
    pub progress: f32,
    pub error: String,
}

#[derive(ruvi::Store)]
pub struct Sending {
    #[ruvi(max = 10)]
    pub files: Vec<Paper>,
    pub busy: bool,
}

impl Sending {
    pub fn init(&mut self) {
        let paper = |name: &str, size, status: &str| Paper {
            name: name.into(),
            size,
            status: status.into(),
            ..Default::default()
        };
        self.files = vec![
            paper("Contract.pdf", 182_000, "uploaded"),
            paper("Photos of the house.zip", 24_600_000, ""),
            paper("Notes.txt", 1_300, ""),
        ];
    }

    pub fn add(&mut self, files: String) {
        for path in ruvi::paths(&files) {
            self.files.push(Paper {
                name: path.file_name().unwrap_or_default().to_string_lossy().into(),
                size: std::fs::metadata(&path).map_or(0, |m| m.len()),
                path: path.display().to_string(),
                ..Default::default()
            });
        }
    }

    pub fn remove(&mut self, index: i32) {
        self.files.remove(index as usize);
    }

    /// Here an app starts to send them.
    pub fn start(&mut self) {
        self.busy = true;
        self.go_on();
    }

    pub fn stop(&mut self) {
        self.busy = false;
        for f in self.files.iter_mut().filter(|f| f.status == "uploading") {
            f.status = "failed".into();
            f.error = "Stopped".into();
        }
    }

    /// And here it hears how far it is.
    pub fn go_on(&mut self) {
        for f in self.files.iter_mut().filter(|f| f.status != "uploaded") {
            f.progress = if f.status == "uploading" { f.progress + 0.3 } else { 0.1 };
            f.status = if f.progress < 1.0 { "uploading" } else { "uploaded" }.into();
        }
        self.busy = self.files.iter().any(|f| f.status == "uploading");
    }
}
```

</div>

</div>

An item has a `name`. It can have these too:

| Field | |
| --- | --- |
| `size` | Bytes. |
| `path` | A file that is in the list already isn't taken again. |
| `status` | `uploading`, `uploaded` or `failed`. Anything else waits. |
| `progress` | 0 to 1, while it is `uploading`. |
| `error` | What went wrong, for a `failed` one. |

`@removed` has the place in the list. The uploader takes nothing out by itself.

Files can be dropped on Windows, on a Mac and on Linux with X11. On Wayland, in a browser and on phones the window isn't told about them; [more about that](../platforms.md#files-that-are-dropped).

## Sending them

On a thread of its own, which reports how far it is:

```rust
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(max = 10)]
    pub files: Vec<Paper>,
    #[ruvi(skip)]
    sent: ruvi::Background<(String, Result<f32, String>)>,
}

impl Page {
    pub fn upload(&mut self) {
        for f in self.files.iter_mut().filter(|f| f.status != "uploaded") {
            f.status = "uploading".into();
            let (path, tell) = (f.path.clone(), self.sent.sender());
            std::thread::spawn(move || {
                // `send_file` is yours. It calls back with 0 to 1.
                let done = send_file(&path, |part| {
                    tell.send((path.clone(), Ok(part)));
                });
                tell.send((path, done.map(|()| 1.0)));
            });
        }
    }

    pub fn on_background(&mut self) {
        while let Some((path, news)) = self.sent.take() {
            // It may have been removed by now.
            let Some(f) = self.files.iter_mut().find(|f| f.path == path) else {
                continue;
            };
            match news {
                Ok(part) => {
                    f.progress = part;
                    f.status = if part < 1.0 { "uploading" } else { "uploaded" }.into();
                }
                Err(error) => (f.status, f.error) = ("failed".into(), error),
            }
        }
    }
}
```

`:uploading="page.busy"` turns the button that starts into one that stops, which is `@abort`. With `hide-upload-btn` there is none: send them in `@added`.

## Limits

`accept`, `max-files`, `max-file-size` and `max-total-size` are those of [`<file>`](file.md#what-it-takes), and so is `@rejected`. Without `multiple` it takes one file.

In a [form](form.md), its `rules` are about how many files there are: `required`, `min_picked(2)`, `max_picked(5)`.

## API

### `<uploader>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `files` | `Vec<_>` | **needed** | The files: a list of the store, whose items have a `name`. They can have a `size` in bytes, a `path`, a `status` (`uploading`, `uploaded`, `failed`, or anything else while it waits), a `progress` from 0 to 1 and an `error`. |
| `label` | text | none | What it is for, at the top. |
| `multiple` | yes or no | no | More than one file. |
| `accept` | text | none | The kinds of files, with commas: `.pdf`, `image/*`, `image/png`. Any, if there is none. |
| `max-file-size` | number | `0` | The most bytes a file has; 0 for no limit. |
| `max-total-size` | number | `0` | The most bytes all of them have together; 0 for no limit. |
| `max-files` | number | `0` | The most files; 0 for no limit. |
| `color` | color | `primary` | Its color. |
| `text-color` | color | `on-primary` | The color of what is on that. |
| `square` | yes or no | no | Square corners. |
| `flat` | yes or no | no | No border. |
| `uploading` | yes or no | no | The app is sending files: the button to start is one to stop. |
| `hide-upload-btn` | yes or no | no | Has no button to start: the app does it when files are added. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` under it. |
| `error-message` | text | none | What is wrong. |
| `readonly` | yes or no | no | Only shows the files: none can be added or removed. |
| `disable` | yes or no | no | Grayed out: no clicks, drops, keys or focus. |

| Event | When |
| --- | --- |
| `@added` | New files: their paths, one in each line, for `ruvi::paths`. |
| `@removed` | The button of a file was clicked: its place in the list, from 0. |
| `@change` | One of the two happened. |
| `@upload` | The button to start was clicked. |
| `@abort` | And the one to stop. |
| `@rejected` | Files weren't taken: their paths, and why, a line for each. That is `accept`, `max-file-size`, `max-total-size`, `max-files`, `duplicate` or `unreadable`. The uploader shows it as well. |

What is inside it is its content; it also has the slots `#header`.
