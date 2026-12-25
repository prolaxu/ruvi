# Date

Picks a day from a calendar. The value is text like `2026-03-09`, which sorts by itself and is easy to save. What is no date counts as none.

In the calendar, the arrow keys go from day to day, Page Up and Page Down from month to month and, with Shift, from year to year. Enter picks.

[Example: A day](../../site/live/demos/inputs/date-basic.rui)

## Only some days

`min` and `max` are the first and the last day that can be picked. Weeks start on Monday, unless `first-day-of-week` says otherwise: 0 is Sunday.

[Example: Only some days](../../site/live/demos/inputs/date-limits.rui)

## API

[API: date](../../crates/ruvi-build/kit/inputs/date.rui)
