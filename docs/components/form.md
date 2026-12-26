# Form

Fields that are checked together. It runs `@submit` only when all of them are right.

## Basic

Give a field `rules`, and put a button with `type="submit"` in the form. If something is wrong, `@submit` doesn't run: the first field that is wrong says so and gets the keyboard. Enter in a text field submits too. A button with `type="reset"` runs `@reset`, where you empty the fields.

[Example: Sign up](../../site/live/demos/inputs/form-basic.rui)

## Rules

`:rules` is a list. The first that isn't kept is what the field says.

| Rule | Keeps |
| --- | --- |
| `required` | Some text, or a checkbox that is on. |
| `min_length(3)`, `max_length(80)` | Text of so many characters. |
| `number`, `integer` | A number; one without decimals. |
| `min(1)`, `max(10)`, `between(1, 10)` | A number in these limits. |
| `email`, `url` | What looks like one. |
| `date`, `time`, `hex_color` | `2026-02-28`, a day that exists; `18:30`; `#ff8800`. |
| `pattern('AA-####')` | Text written like this: [the marks](#patterns). |
| `same(account.password)` | The same text as in another field. |
| `min_picked(1)`, `max_picked(3)` | For an [option group](option-group.md) of checkboxes, or a `<select multiple>` with `options`: how many are on. |

All but `required` and `same` let an empty field pass, so that it can be left out.

In plain text the list needs no brackets: `rules="required, email"`. Each takes a message of its own at the end: `min_length(8, 'Use 8 characters or more')`.

Rules of your own are, in the same list:

- **Text**, empty when all is well: `:rules="[page.seats % 2 == 0 ? '' : 'They come in pairs']"`.
- **A method of a store** that is given the value: `account.free`, which is `pub fn free(&self, name: &str) -> Option<String>`.
- **A Rust function**, by its path: `crate::account::free`. It is given the value, a `&str`, `f32` or `bool`, and returns an `Option` of a `String` or `&'static str`: `None` when all is well.

[Example: Rules of all kinds](../../site/live/demos/inputs/form-rules.rui)

### Patterns

| Mark | Stands for |
| --- | --- |
| `#` | A digit. |
| `S`, `N` | A letter; a letter or digit. |
| `A`, `a` | A capital letter; a small one. |
| `X`, `x` | A capital letter or digit; a small one or digit. |
| `[abc]`, `[a-f]`, `[^0-9]` | One of these; any but these. |
| `+`, `*`, `?` | After a mark: once or more, any number of times, at most once. |
| `\` | What comes after it is itself: `\#`. |

Anything else is itself.

## When a field says it

- As soon as it is typed in, or left, and from then on whenever it changes.
- With `lazy-rules`, only once it was left.
- With `lazy-rules="ondemand"`, only when the form is submitted or validated.

A field that is hidden or has `disable` isn't looked at. An `:error` of your own comes before the rules, for what only a server knows.

Rules also work on a field without a `<form>`, and for `<input>`, `<textarea>`, `<number-input>`, `<select>`, `<autocomplete>`, `<checkbox>`, `<radio>`, `<toggle>`, `<option-group>`, `<date>`, `<time>`, `<color-picker>`, `<file>` and `<uploader>`. With radios, give them to the last one. A component of your own takes `rules` if it has the props `model`, `error` and `error_message`, or if its outermost element is a field. One with a field further inside hands them on: `<input v-model="draft" rules="$rules" />`.

A `<form>` can't be in another one, except in an overlay, like a dialog that a field opens. That is a form of its own.

They can't be in the rows of a `virtual` list.

## From a store

With an `id` on the form, a store's action can do what its buttons do:

```rust
ruvi::submit("signup");
ruvi::validate("signup");         // shows what is wrong, without @submit
ruvi::reset("signup");
ruvi::reset_validation("signup"); // hides what is wrong until the next change
```

In a `v-for`, each row has a form: `ruvi::submit("guest[2]")` is the third.

`@validation-success` and `@validation-error` tell how it went. The second hands over what is wrong first: `@validation-error="page.failed"` for `pub fn failed(&mut self, message: String)`.

## Another language

"This is needed" and all else that the kit says by itself can be [in the app's language](../theming.md#the-kits-words).

[Example: Another language](../../site/live/demos/inputs/form-words.rui)

## API

[API: form](../../crates/ruvi-build/kit/inputs/form.rui)
