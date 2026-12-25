# Inner loading

Covers a part of the page while it loads. What is under it can still be seen, but not clicked. For a whole list that isn't there yet, use a [skeleton](skeleton.md).

Put it last in a box, a card or a column: it covers that one.

[Example: Over a card](../../site/live/demos/feedback/inner-loading-basic.rui)

What is inside it replaces the spinner:

```html
<inner-loading :showing="page.loading"><text>One moment</text></inner-loading>
```

## API

[API: inner-loading](../../crates/ruvi-build/kit/feedback/inner-loading.rui)
