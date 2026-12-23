# Dev kit

```sh
cargo install ruvi-cli   # once
ruvi dev                 # in your app's folder
```

In a checkout of this repository: `cargo run -p ruvi-cli -- dev -p gallery`.

Your app opens, and the tools in a window beside it. Save a file and the app is
built and opened again, as it was. While a change has an error, the app that is
open stays. `ruvi dev --no-window` leaves out the tools window.

Everything here is for debug builds: a release build has none of the data and
doesn't connect to anything. It is only tested on Linux, like ruvi itself.

| Tab | What it does |
| --- | --- |
| Elements | The app's elements as a tree. **Pick**, or Ctrl+Shift+C in the app, then click one there: its file and line, size, colors and classes. Change the classes and save: they are checked, written to the `.rui` file, and hot reload shows them. |
| State | Every store and its fields, live. Click a `bool` to flip it; type a new value for text and numbers. |
| Events | Each click, key, timer and piece of background work, how long it took, and which fields it changed. Marked when it took longer than a frame. Click one to put the app back to the moment after it, with its timers stopped; **Go on** starts them again. **Save as test** writes what you did as a test. |
| Performance | The last 240 frames as a graph, laying out and drawing apart, and what the app itself took longest for. |
| Problems | What is wrong with what the app shows now (see below). Click one to see its element. |
| Network | Requests made with `ruvi-net`: what was sent and answered. Answer the next ones with something else, slow them down or make them fail. |
| Output | What cargo and the app print. |

**Open** uses `cursor` or `code`; set `RUVI_EDITOR` to another program that takes
`-g file:line:column`.

## Going back, and tests from clicks

The last 60 states are kept. Going back loads one of them: only what is listed
under *What is kept between runs*, so a file that was written or a request that
was sent stays so. Lists of more than 5,000 items aren't kept.

**Save as test** writes `tests/recorded.rs` (then `recorded_2.rs`, ...) with
each click, key and drag since the start or the last **Clear**, and what it
changed as notes. Turn the notes that matter into assertions. It starts from
`UiState::new()`, so an app that fills its state in `main.rs` needs that added.

## What is kept between runs

Store fields that are numbers, text, `bool`s, colors, lists, options and items
made of those; the size of the window, the scroll positions and the focus. A
field that is new or has another type gets its default. Other fields, and those
marked `#[ruvi(skip)]`, start afresh. **Start fresh** forgets all of it. If the
app crashes right after it got its state back, it is run again without.

## Problems it finds

Errors and warnings:

| Kind | What |
| --- | --- |
| `nan`, `nan-text`, `size` | A size or place that isn't a number, or is absurd |
| `rows` | A list longer than its `max`: the rest is not shown |
| `image` | A picture that can't be loaded |
| `off-window`, `cut-off` | Something that can't be reached or read in this window |
| `contrast` | Text that is hard to tell from what is behind it |
| `overlap`, `text-overlap` | Things drawn over each other |
| `no-way-out` | A dialog that nothing on it closes |

Hints, which don't fail a check: slightly low `contrast`, `small-target`,
`no-label`, `mouse-only`.

The same checks run in three places:

- the **Problems** tab, on what is on screen, each time it changes;
- **tests**: `screen.check()` fails with a list of problems, in windows of
  several widths, and `screen.monkey(seed, steps)` clicks, types and scrolls at
  random until something panics or breaks. Every kit component has both. (Don't
  let a monkey loose on an app that deletes files.)
- **CI**: `ruvi check -p my-app` looks at the first page without a window and
  fails if something is wrong; `--hints` lists hints too.

They look at one state at a time. A page nobody opens in a test or by hand is
not checked, and none of them can tell whether the app does what you meant.

## Network requests

```rust
#[derive(ruvi::Store)]
pub struct Posts {
    pub all: Vec<Post>,
    pub error: String,
    #[ruvi(skip)]
    load: ruvi::Background<Result<Vec<Post>, ruvi_net::Error>>,
}

impl Posts {
    pub fn refresh(&mut self) {
        self.load.run(|| ruvi_net::get("https://example.com/posts").send()?.json());
    }

    /// ruvi calls this when something came back.
    pub fn on_background(&mut self) {
        while let Some(posts) = self.load.take() {
            match posts {
                Ok(posts) => self.all = posts,
                Err(e) => self.error = e.to_string(),
            }
        }
    }
}
```

In a test, `let _posts = ruvi_net::fake("https://example.com/posts").text(200, "[]")`
answers instead of the network, and `screen.settle()` waits for the background
work. Requests made with another library work, but aren't listed. The values of
`Authorization`, `Cookie` and `X-Api-Key` headers are never sent to the tools;
addresses and bodies are.

## How it fits together

`ruvi dev` starts the app with the path of a socket in `RUVI_DEV`, in a folder
only you can open. Each message is a line of JSON: the app sends its state,
events and problems (`crates/ruvi/src/app/link.rs`), and is told what to show or
set. The tools window is a ruvi app (`crates/ruvi-cli/ui`).

The compiler knows where every element was written. In a debug build it adds
one table with each element's tag, file, line and parent (`codegen/dev.rs`);
problems and the inspector get their places from it.

Not planned: running `.rui` files without compiling them. It would be instant,
but it needs a second implementation of the whole language, and what you see
while developing could differ from what you ship.
