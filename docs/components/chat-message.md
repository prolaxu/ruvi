# Chat message

What somebody said, in a bubble: at the left what the others say, at the right, with `sent`, what you do.

[Example: Messages](../../site/live/demos/display/chat-message-basic.rui)

`stamp` is the time below the text, and `label` a line above the message, for the day. A `name` and a picture usually go on one of several messages in a row only: give the others `indent`, and they stay in line with it. The picture is a file (`avatar`), the initials of a name (`initials-of`), or what you put in `#avatar`.

With `split`, each line of the `text` is a bubble of its own. Anything else goes inside: a picture, a link, a `<btn>`.

## A whole chat

`<infinite-scroll reverse>` starts at the end, stays there when a message is added, and asks for older ones as you come to the top.

[Example: A whole chat](../../site/live/demos/display/chat-message-chat.rui)

To a screen reader each message is a group with the name of who said it, or "You".

## API

[API: chat-message](../../crates/ruvi-build/kit/display/chat-message.rui)
