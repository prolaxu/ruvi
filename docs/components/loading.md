# Loading

Covers the whole window, for the few things that nobody can go on without. For a part of the page there is [inner loading](inner-loading.md), and for work that others can go on beside, the [loading bar](loading-bar.md).

Put one `<loading />` in the page, anywhere:

[Example: Over the whole window](../../site/live/demos/feedback/loading-basic.rui)

| In an action | |
| --- | --- |
| `ruvi::loading::show("Saving")` | Covers the window. Called again, it only changes the message. |
| `ruvi::loading::hide()` | Takes the cover away, however often `show` was called. |

Or without code: `<loading :showing="work.saving" message="Saving" />`.

Neither a click nor a key gets through it, and Esc doesn't close it, so be sure to `hide` it also when the work fails. With `delay="0.2"` it comes only if the work takes longer than that; until then the page can be used.

All windows of an app share `show` and `hide`: each that has a `<loading />` is covered. Use `:showing` for only one of them.

What is inside it takes the place of the spinner and the message.

## API

[API: loading](../../crates/ruvi-build/kit/feedback/loading.rui)
