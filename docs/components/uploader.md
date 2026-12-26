# Uploader

A box to drop files on, with a list of them and how far each is.

## Basic

ruvi sends nothing by itself. The files are a list in your store: `@added` hands you the new ones, `@upload` says that the button was clicked, and what you write in the list shows.

[Example: Uploader](../../site/live/demos/inputs/uploader-basic.rui)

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

[API: uploader](../../crates/ruvi-build/kit/inputs/uploader.rui)
