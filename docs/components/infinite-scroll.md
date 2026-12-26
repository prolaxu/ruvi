# Infinite scroll

Gets more as you scroll: `@load` runs when the end of what is in it comes near.

[Example: More at the end](../../site/live/demos/lists/infinite-scroll-basic.rui)

It goes by what it is in, a `<scroll>` or the page. If what is there doesn't fill that yet, it asks again until it does.

- Bind `loading` to what says that a request is on its way. It never asks a second time before that ends, and shows a spinner, or what you put in the slot `loading`.
- Bind `disable` to what says that there is no more. An empty answer alone doesn't make it ask again and again, and neither does a request that failed: it waits until you scroll away and back, or until there is more in it.
- `offset` is how many pixels ahead of the end it asks: more for a slow server, `0` for only when the end shows.

A `v-for` shows 100 rows at most. For more, give the list a greater `max`, and `virtual` to the rows, so that only those in view cost anything:

```rust
#[ruvi(max = 10000)]
pub posts: Vec<Post>,
```

To start over, after another search for example, empty the list and set `disable` back to false in the same action.

## More at the top

With `reverse` it starts at the end and asks when the beginning comes near, for chats and logs. What you read stays in place while more comes above it. Something added at the end shows if you were at the end, and else doesn't move what you read.

[Example: A chat: more at the top](../../site/live/demos/lists/infinite-scroll-reverse.rui)

Put what comes in front of the list: `self.said.splice(0..0, older)`.

It has its own state, so it can't be in the rows of a `virtual` list.

## API

[API: infinite-scroll](../../crates/ruvi-build/kit/lists/infinite-scroll.rui)
