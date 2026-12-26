# Notification

A message over the page that closes by itself. The page can be used meanwhile.

[Example: Messages that go away](../../site/live/demos/feedback/notify-basic.rui)

Those that would be over each other go beside each other, also from different corners on a phone. It stays while the pointer or the keyboard is on it, and its time starts again after that. `action` is a button on it, which runs `@action` and closes it.

[Example: Undo, and something going on](../../site/live/demos/feedback/notify-action.rui)

With `v-model:count` instead of `v-model`, the same message again is no second one: each `page.copies += 1` shows it, starts its time again, and from the second on it says how many there were. Closing it makes the number 0.

One about something that goes on has `type="ongoing"`: a spinner, and no time. Give it another `:type` and `:message` when that is done, and it closes after 5 seconds from then on. `:timeout` can follow state in the same way, and `progress` shows how much time is left.

[Example: Counted, and one that changes](../../site/live/demos/feedback/notify-count.rui)

`@open` and `@close` run when it came and when it went, whatever did that: its time, the user, or your state.

## API

[API: notify](../../crates/ruvi-build/kit/overlays/notify.rui)
