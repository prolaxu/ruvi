# Form

Fields that are checked together. It runs `@submit` only when all of them are right.

## Basic

Give a field `rules`, and put a button with `type="submit"` in the form. If something is wrong, `@submit` doesn't run: the first field that is wrong says so and gets the keyboard. Enter in a text field submits too. A button with `type="reset"` runs `@reset`, where you empty the fields.

<div class="demo" data-demo="form-basic" data-title="Sign up" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/form-basic.rui">
<div class="demo-stage" style="height:380px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Signup {
    pub name: String,
    pub email: String,
    pub agree: bool,
    pub sent: String,
}

impl Signup {
    pub fn send(&mut self) {
        self.sent = format!("Welcome, {}!", self.name);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
</rscript>

<template title="Sign up" height="380">
    <form class="p-6" @submit="signup.send" @reset="signup.clear">
        <input v-model="signup.name" label="Name" :rules="[required, min_length(3)]" />
        <input v-model="signup.email" label="Email" lazy-rules :rules="[required, email]" />
        <checkbox v-model="signup.agree" label="I have read the terms" :rules="[required('Please read them first')]" />
        <row class="gap-2 items-center flex-wrap">
            <btn type="submit" label="Sign up" />
            <btn type="reset" flat label="Clear" />
            <text class="text-sm text-positive">{{ signup.sent }}</text>
        </row>
    </form>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Sign up" height="380">
    <form class="p-6" @submit="signup.send" @reset="signup.clear">
        <input v-model="signup.name" label="Name" :rules="[required, min_length(3)]" />
        <input v-model="signup.email" label="Email" lazy-rules :rules="[required, email]" />
        <checkbox v-model="signup.agree" label="I have read the terms" :rules="[required('Please read them first')]" />
        <row class="gap-2 items-center flex-wrap">
            <btn type="submit" label="Sign up" />
            <btn type="reset" flat label="Clear" />
            <text class="text-sm text-positive">{{ signup.sent }}</text>
        </row>
    </form>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Signup {
    pub name: String,
    pub email: String,
    pub agree: bool,
    pub sent: String,
}

impl Signup {
    pub fn send(&mut self) {
        self.sent = format!("Welcome, {}!", self.name);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
```

</div>

</div>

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

<div class="demo" data-demo="form-rules" data-title="Rules of all kinds" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/form-rules.rui">
<div class="demo-stage" style="height:560px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Account {
    pub user: String,
    pub password: String,
    pub again: String,
    pub plate: String,
    #[ruvi(default = 2)]
    pub seats: f32,
    pub saved: u32,
}

impl Account {
    /// A rule: what is wrong, or `None`.
    pub fn free(&self, name: &str) -> Option<String> {
        let taken = ["ada", "grace"].contains(&name);
        taken.then(|| format!("{name} is taken"))
    }
}
</rscript>

<template title="Rules of all kinds" height="560">
    <form class="p-6" greedy @submit="account.saved += 1">
        <input v-model="account.user" label="User name" hint="ada and grace are taken" :rules="[required, account.free]" />
        <input v-model="account.password" type="password" label="Password" lazy-rules :rules="[min_length(8, 'Use 8 characters or more')]" />
        <input v-model="account.again" type="password" label="The same again" lazy-rules :rules="[same(account.password)]" />
        <input v-model="account.plate" label="Number plate" hint="Like AB-1234" lazy-rules :rules="[pattern('AA-####')]" />
        <number-input v-model="account.seats" label="Seats" max="9" :rules="[account.seats % 2 == 0 ? '' : 'They come in pairs']" />
        <row class="gap-3 items-center">
            <btn type="submit" label="Save" />
            <text v-if="account.saved > 0" class="text-sm text-muted">Saved {{ account.saved }}x</text>
        </row>
    </form>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Rules of all kinds" height="560">
    <form class="p-6" greedy @submit="account.saved += 1">
        <input v-model="account.user" label="User name" hint="ada and grace are taken" :rules="[required, account.free]" />
        <input v-model="account.password" type="password" label="Password" lazy-rules :rules="[min_length(8, 'Use 8 characters or more')]" />
        <input v-model="account.again" type="password" label="The same again" lazy-rules :rules="[same(account.password)]" />
        <input v-model="account.plate" label="Number plate" hint="Like AB-1234" lazy-rules :rules="[pattern('AA-####')]" />
        <number-input v-model="account.seats" label="Seats" max="9" :rules="[account.seats % 2 == 0 ? '' : 'They come in pairs']" />
        <row class="gap-3 items-center">
            <btn type="submit" label="Save" />
            <text v-if="account.saved > 0" class="text-sm text-muted">Saved {{ account.saved }}x</text>
        </row>
    </form>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Account {
    pub user: String,
    pub password: String,
    pub again: String,
    pub plate: String,
    #[ruvi(default = 2)]
    pub seats: f32,
    pub saved: u32,
}

impl Account {
    /// A rule: what is wrong, or `None`.
    pub fn free(&self, name: &str) -> Option<String> {
        let taken = ["ada", "grace"].contains(&name);
        taken.then(|| format!("{name} is taken"))
    }
}
```

</div>

</div>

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

<div class="demo" data-demo="form-words" data-title="Another language" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/form-words.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub email: String,
    pub german: bool,
}

const GERMAN: [(&str, &str); 3] = [
    ("required", "Bitte ausfüllen"),
    ("min_length", "Mindestens {} Zeichen"),
    ("email", "Das ist keine E-Mail-Adresse"),
];

impl Page {
    pub fn speak(&mut self) {
        if self.german {
            ruvi::words::set(GERMAN).expect("words of the kit");
        } else {
            ruvi::words::reset();
        }
        ruvi::validate("greeting");
    }
}
</rscript>

<template title="Another language" height="300">
    <col class="p-6 gap-4">
        <toggle v-model="page.german" label="Deutsch" @update:model="page.speak" />
        <form id="greeting" greedy no-error-focus>
            <input v-model="page.name" label="Name" :rules="[required, min_length(3)]" />
            <input v-model="page.email" label="Email" :rules="[required, email]" />
        </form>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Another language" height="300">
    <col class="p-6 gap-4">
        <toggle v-model="page.german" label="Deutsch" @update:model="page.speak" />
        <form id="greeting" greedy no-error-focus>
            <input v-model="page.name" label="Name" :rules="[required, min_length(3)]" />
            <input v-model="page.email" label="Email" :rules="[required, email]" />
        </form>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub email: String,
    pub german: bool,
}

const GERMAN: [(&str, &str); 3] = [
    ("required", "Bitte ausfüllen"),
    ("min_length", "Mindestens {} Zeichen"),
    ("email", "Das ist keine E-Mail-Adresse"),
];

impl Page {
    pub fn speak(&mut self) {
        if self.german {
            ruvi::words::set(GERMAN).expect("words of the kit");
        } else {
            ruvi::words::reset();
        }
        ruvi::validate("greeting");
    }
}
```

</div>

</div>

## API

### `<form>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `greedy` | yes or no | no | Shows what is wrong with every field, not only with the first. |
| `autofocus` | yes or no | no | Its first text field gets the keyboard when it shows up, and after a reset. |
| `no-error-focus` | yes or no | no | The keyboard doesn't go to a field that is wrong. |
| `no-reset-focus` | yes or no | no | With `autofocus`: not after a reset. |

| Event | When |
| --- | --- |
| `@submit` | All of it is right, and it was submitted. |
| `@reset` | It was reset: empty the fields. |
| `@validation-success` | It was submitted or validated, and all of it is right. |
| `@validation-error` | It was submitted or validated, and this is wrong first. |

What is inside it is its content.
