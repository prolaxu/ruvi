# Date

Picks a day from a calendar. The value is text like `2026-03-09`, which sorts by itself and is easy to save. What is no date counts as none.

A click on the month's name shows the months of the year, and another one the years. In the calendar, the arrow keys go from day to day, Page Up and Page Down from month to month and, with Shift, from year to year. Enter picks.

[Example: A day](../../site/live/demos/inputs/date-basic.rui)

## Only some days

`min` and `max` are the first and the last day that can be picked. Weeks start on Monday, unless `first-day-of-week` says otherwise: 0 is Sunday.

[Example: Only some days](../../site/live/demos/inputs/date-limits.rui)

## A range, or several days

With `range`, two clicks pick all days from one to another. The value is then `2026-03-09/2026-03-12`, and one day alone if both are the same. It changes with the second click.

With `multiple`, a click adds a day and another one takes it away: `2026-03-04,2026-03-18`. The days are always in order. Both together pick several ranges, `2026-03-01/2026-03-05,2026-03-20`; those that touch become one.

`split('/')` and `split(',')` take it apart in Rust.

[Example: A range, or several days](../../site/live/demos/inputs/date-range.rui)

## Today and marked days

`today-btn` adds a button that picks today, and a ring around that day. With `range`, it only goes there. Today is what the clock of the computer says, in its time zone.

`events` puts a dot below days, in `event-color`. It is written like the value of `multiple`, so a getter can put it together: `:events="page.holidays"`. The calendar reads it when it opens.

## A year first

`default-view` opens it with the `months` or the `years` instead of a month's days. For a birthday, that is quicker.

[Example: A year first](../../site/live/demos/inputs/date-birthday.rui)

The names of the months and days, and the word on the button, are [words of the kit](../theming.md#the-kits-words): `months`, `months_short`, `weekdays`, `today`. To show a date elsewhere or reckon with it, see [Dates](../helpers.md#dates).

## API

[API: date](../../crates/ruvi-build/kit/inputs/date.rui)
