# Time

Picks a time of day. The value is text like `14:30`.

[Example: A time](../../site/live/demos/inputs/time-basic.rui)

## Limits and seconds

A time before `min` or after `max` becomes the limit when it is set. With `with-seconds`, the value is like `14:30:15`.

[Example: Office hours](../../site/live/demos/inputs/time-limits.rui)

## AM and PM

`:format24h="false"` asks for 12 hours and AM or PM, and shows the time that way. The value stays `14:30`; [`clock12(text)`](../templates.md#expressions) shows it like the field elsewhere. `now-btn` adds a button that sets the time it is now, in the time zone of the computer.

[Example: AM and PM](../../site/live/demos/inputs/time-half.rui)

## API

[API: time](../../crates/ruvi-build/kit/inputs/time.rui)
