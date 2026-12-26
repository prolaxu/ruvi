# Dialog

Something to do before going on with the page. The focus stays in it, and a click outside or Esc closes it unless it is `persistent`.

[Example: A dialog](../../site/live/demos/overlays/dialog-basic.rui)

A `maximized` one covers the window: give it a button that closes it. A `seamless` one leaves the page beside it usable. A text field with `autofocus` has the keyboard as soon as the dialog opens, and what had it before gets it back.

[Example: Sizes, and one that has to be answered](../../site/live/demos/overlays/dialog-kinds.rui)

`@open` and `@close` run when it came and when it went, whatever did that.

## API

[API: dialog](../../crates/ruvi-build/kit/overlays/dialog.rui)
