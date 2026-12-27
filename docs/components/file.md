# File

A field for one file or several, to choose or to drop on it.

## Basic

`v-model` is a `String` with the path. With `multiple` it has a path in each line, and `ruvi::paths(&self.papers)` gives them as `PathBuf`s. New files take the place of those that were there, or are added to them with `append`.

[Example: Files](../../site/live/demos/inputs/file-basic.rui)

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

[Example: Read a file](../../site/live/demos/inputs/file-read.rui)

## In a form

It takes [`rules`](form.md#rules), like every field.

[Example: In a form](../../site/live/demos/inputs/file-form.rui)

## Looks

[Example: Looks](../../site/live/demos/inputs/file-looks.rui)

For a list with sizes and how far each is sent, there is the [uploader](uploader.md).

## A box of your own

Any box takes files with [`@drop-files`](../input.md#dropped-files). `@drag-files` says that some are held over the window.

[Example: Your own box](../../site/live/demos/inputs/drop-files.rui)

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

[API: file](../../crates/ruvi-build/kit/inputs/file.rui)
