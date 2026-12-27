# Loading bar

A thin line at the edge of the window while the app waits for something, like the one at the top of a web page. The page can still be used.

Put one `<loading-bar />` in the page, anywhere. Then any store can start it:

[Example: At the top of the window](../../site/live/demos/feedback/loading-bar-basic.rui)

| In an action | |
| --- | --- |
| `ruvi::loading_bar::start()` | It comes and creeps on, slower and slower. |
| `ruvi::loading_bar::set(0.4)` | How much is done, if you know. It stops creeping. |
| `ruvi::loading_bar::stop()` | It fills up and goes. |

Two things can be on their way at once: each calls `start` and `stop`, and the line goes with the last one. Without any code, `:loading="news.busy"` does the same.

Call these on the UI's thread: in an action, or in `on_background` when the work is done. All windows of an app share them: each that has a `<loading-bar />` shows it. A screen reader hears that something loads, and a number only once `set` gave one.

## API

[API: loading-bar](../../crates/ruvi-build/kit/feedback/loading-bar.rui)
