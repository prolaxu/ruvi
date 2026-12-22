# Dev kit

Tools for building an app, in the order they get built. Everything here is for
debug builds only: a release build has none of it, in code or in data.

| Part | State |
| --- | --- |
| Hot reload: `rui-dev` | ✅ rebuilds and restarts the app when a file is saved |
| Screenshots without a window: `RUI_SNAPSHOT=out.png`, `Screen::screenshot` | ✅ |
| Hot reload keeps the state | 1 |
| Inspector | 2 |
| State and events | 3 |
| Design editing | 4 |
| Network | 5 |

## How it fits together

`rui-dev` starts the app with a local socket. The app answers questions over it
(what is at this point, what is in this store) and draws only the highlight
around an element. The tools are a second window, written in `.rui` like any
app, so they never change the layout of the app they look at.

The compiler already knows where every element was written. In a debug build it
adds one table to `Meta`: for each box and label its tag, file, line and
classes. That table is all the inspector needs from it.

## 1. Hot reload keeps the state

A one-line change to the gallery takes about 3 s to build. What costs more is
clicking back to where you were. `#[derive(rui::Store)]` will write a store's
plain fields and lists out before a restart and read them back after it, along
with the scroll position and the focus. A field that is new or has another type
gets its default.

Not planned: running `.rui` files without compiling them. It would be instant,
but it needs a second implementation of the whole language, and what you see
while developing could differ from what you ship.

## 2. Inspector

- Ctrl+Shift+C, then point: the element's tag, size, padding, margin and gap,
  drawn over it.
- Click: its place in the tree, its classes and what each one sets, the props
  of the component it is in, and a link that opens `file:line` in the editor.

## 3. State and events

- Every store and its fields, live, and editable in place.
- A log of clicks, keys, `$emit`s and store actions, each with the fields it
  changed.
- For each frame: time in layout and in drawing, and why it was drawn.

## 4. Design editing

- Change a color, radius, border or opacity and see it at once: these don't
  need a layout, so the app can show them without a build.
- Change padding, size or text, and it is saved to the `.rui` file, which hot
  reload then picks up.
- The theme's tokens as swatches: one change recolors the app.

Edits go to the file as utility classes, so the result is what you would have
written.

## 5. Network

rui has no network code, and an app can use any HTTP library, so there is
nothing to intercept yet. Two things come first:

1. **Background work.** Something that runs off the UI thread and then changes
   a store. Today an app can only poll from `tick`.
2. **`rui-net`**, an optional crate for requests, built on it.

Requests made with it can then be listed (URL, status, time, headers, body),
repeated, answered with a saved response, slowed down or made to fail. Requests
made with another library won't show up.
