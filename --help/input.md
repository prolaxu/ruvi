# Input

A line of text. Its `v-model` is a `String` in your store.

## Basic

The label sits inside the field. Without one the field is lower.

<div class="demo" data-demo="input-basic" data-title="Text fields" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub city: String,
    pub secret: String,
}
</rscript>

<template title="Text fields" height="260">
    <col class="p-6 gap-3">
        <input v-model="page.name" label="Name" placeholder="Ada Lovelace" />
        <input v-model="page.city" placeholder="City, without a label" dense />
        <input v-model="page.secret" label="Password" password />
        <text class="text-sm text-muted">{{ page.name == '' ? 'Type a name.' : 'Hello, ' + page.name + '.' }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Text fields" height="260">
    <col class="p-6 gap-3">
        <input v-model="page.name" label="Name" placeholder="Ada Lovelace" />
        <input v-model="page.city" placeholder="City, without a label" dense />
        <input v-model="page.secret" label="Password" password />
        <text class="text-sm text-muted">{{ page.name == '' ? 'Type a name.' : 'Hello, ' + page.name + '.' }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub city: String,
    pub secret: String,
}
```

</div>

</div>

## Looks

Plain is a border on a filled field. `outlined`, `filled`, `standout` and `borderless` are the others, and `rounded`, `square` and `dense` change its shape. `color` is what the label and the border get while it has the keyboard.

<div class="demo" data-demo="input-looks" data-title="Looks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-looks.rui">
<div class="demo-stage" style="height:480px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub a: String,
    pub b: String,
    pub c: String,
    pub d: String,
    pub e: String,
}
</rscript>

<template title="Looks" height="480">
    <col class="p-6 gap-3">
        <input v-model="page.a" label="Outlined" outlined />
        <input v-model="page.b" label="Filled" filled />
        <input v-model="page.c" label="Standout" standout color="info" />
        <input v-model="page.d" label="Borderless" borderless />
        <input v-model="page.e" label="Rounded, in a color" outlined rounded color="positive" label-color="positive" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Looks" height="480">
    <col class="p-6 gap-3">
        <input v-model="page.a" label="Outlined" outlined />
        <input v-model="page.b" label="Filled" filled />
        <input v-model="page.c" label="Standout" standout color="info" />
        <input v-model="page.d" label="Borderless" borderless />
        <input v-model="page.e" label="Rounded, in a color" outlined rounded color="positive" label-color="positive" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub a: String,
    pub b: String,
    pub c: String,
    pub d: String,
    pub e: String,
}
```

</div>

</div>

## Hints and errors

`hint` is a line of help under the field. With `error`, the field turns red and `error-message` takes the hint's place. Bind `:error` to a getter: it runs again only when the text changes. `counter` shows how much is typed, and `clearable` adds a button that empties it.

To check a field without a getter, give it [`rules`](form.md#rules): `:rules="[required, email]"`. In a [form](form.md), all fields are checked before it is sent.

`type="number"` takes only what a number is written with. The value is still text; for a number in your store, use a [number input](number-input.md).

<div class="demo" data-demo="input-hints" data-title="Hints and errors" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-hints.rui">
<div class="demo-stage" style="height:330px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "12")]
    pub price: String,
    #[ruvi(default = "Ada")]
    pub nick: String,
}

impl Page {
    pub fn short(&self) -> bool {
        self.nick.trim().chars().count() < 4
    }
}
</rscript>

<template title="Hints and errors" height="330">
    <col class="p-6 gap-3">
        <input v-model="page.price" label="Price" type="number" prefix="$" suffix="each" hint="Before tax" clearable />
        <input v-model="page.nick" label="Nickname" counter maxlength="12"
               :error="page.short" error-message="At least four letters" hint="Others see this" />
        <text class="text-sm text-muted">{{ page.short ? 'Not yet.' : 'That will do.' }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Hints and errors" height="330">
    <col class="p-6 gap-3">
        <input v-model="page.price" label="Price" type="number" prefix="$" suffix="each" hint="Before tax" clearable />
        <input v-model="page.nick" label="Nickname" counter maxlength="12"
               :error="page.short" error-message="At least four letters" hint="Others see this" />
        <text class="text-sm text-muted">{{ page.short ? 'Not yet.' : 'That will do.' }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "12")]
    pub price: String,
    #[ruvi(default = "Ada")]
    pub nick: String,
}

impl Page {
    pub fn short(&self) -> bool {
        self.nick.trim().chars().count() < 4
    }
}
```

</div>

</div>

## In front of it and after it

`prefix` and `suffix` are text. The slots `#prepend` and `#append` take anything, like an icon or a button. A click on a button in the field leaves it the keyboard.

<div class="demo" data-demo="input-slots" data-title="In front of it and after it" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-slots.rui">
<div class="demo-stage" style="height:250px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "open sesame")]
    pub secret: String,
    pub shown: bool,
    #[ruvi(default = "https://example.org/x7f3")]
    pub link: String,
}
</rscript>

<template title="In front of it and after it" height="250">
    <col class="p-6 gap-3">
        <input v-model="page.secret" label="Password" :password="!page.shown">
            <template #prepend><icon name="lock" class="text-sm text-muted" /></template>
            <template #append>
                <btn flat dense :label="page.shown ? 'Hide' : 'Show'" @click="page.shown = !page.shown" />
            </template>
        </input>
        <input v-model="page.link" label="Your link" readonly hint="It can be selected and copied" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In front of it and after it" height="250">
    <col class="p-6 gap-3">
        <input v-model="page.secret" label="Password" :password="!page.shown">
            <template #prepend><icon name="lock" class="text-sm text-muted" /></template>
            <template #append>
                <btn flat dense :label="page.shown ? 'Hide' : 'Show'" @click="page.shown = !page.shown" />
            </template>
        </input>
        <input v-model="page.link" label="Your link" readonly hint="It can be selected and copied" />
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    #[ruvi(default = "open sesame")]
    pub secret: String,
    pub shown: bool,
    #[ruvi(default = "https://example.org/x7f3")]
    pub link: String,
}
```

</div>

</div>

## Enter to submit

`@submit` runs on Enter and `@change` after each edit. `@focus` and `@blur` when the keyboard comes and goes. `autofocus` works as on any [text box](../guide.md#text-input).

<div class="demo" data-demo="input-submit" data-title="Enter to submit" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-submit.rui">
<div class="demo-stage" style="height:230px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub text: String,
    #[ruvi(max = 3)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
}

impl Page {
    pub fn add(&mut self) {
        let title = std::mem::take(&mut self.text);
        if !title.trim().is_empty() {
            self.todos.insert(0, Todo { title });
            self.todos.truncate(3);
        }
    }
}
</rscript>

<template title="Enter to submit" height="230">
    <col class="p-6 gap-3">
        <input v-model="page.text" label="New to-do" placeholder="Press Enter to add it" maxlength="40" @submit="page.add" />
        <text v-if="page.todos.len == 0" class="text-sm text-muted">Nothing to do.</text>
        <text v-for="t in page.todos" class="body">{{ t.title }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Enter to submit" height="230">
    <col class="p-6 gap-3">
        <input v-model="page.text" label="New to-do" placeholder="Press Enter to add it" maxlength="40" @submit="page.add" />
        <text v-if="page.todos.len == 0" class="text-sm text-muted">Nothing to do.</text>
        <text v-for="t in page.todos" class="body">{{ t.title }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub text: String,
    #[ruvi(max = 3)]
    pub todos: Vec<Todo>,
}

#[derive(ruvi::Item)]
pub struct Todo {
    pub title: String,
}

impl Page {
    pub fn add(&mut self) {
        let title = std::mem::take(&mut self.text);
        if !title.trim().is_empty() {
            self.todos.insert(0, Todo { title });
            self.todos.truncate(3);
        }
    }
}
```

</div>

</div>

## Masks

With `mask`, what is typed goes in a form: `mask="##/##"` makes `12/31` of `1231`. Where a mark is, only what fits it can be typed; everything else in the mask is added by itself.

| Mark | Takes |
| --- | --- |
| `#` | A digit. |
| `S` | A letter. |
| `N` | A letter or a digit. |
| `A`, `a` | A letter, and makes it a capital or a small one. |
| `X`, `x` | The same, or a digit. |
| `\` | The next character is no mark: `\#`. |

Some have a name: `date` (`####-##-##`, as `<date>` writes it), `datetime`, `time`, `fulltime`, `phone` (`(###) ### - ####`) and `card`.

- `fill-mask` shows a `_`, or the character you give, where it is still empty. It is not in your store.
- `unmasked-value` stores only what was typed: `5551234`, not `(555) 123 - 4`. `masked(page.phone, 'phone')` shows such a text in its mask anywhere.
- `reverse-fill-mask` fills it from the right. `mask="#.##" fill-mask="0" reverse-fill-mask` is an amount of money: `1234` is `12.34`, and there is no limit to the front. A `0` that fills it is stored, being part of the number.

A mask doesn't check that all of it is there: the rule [`pattern`](form.md#rules) does, with the same marks. `:mask` can follow your store, for a number that depends on a country.

<div class="demo" data-demo="input-mask" data-title="Masks" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-mask.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub day: String,
    pub phone: String,
    pub plate: String,
    pub amount: String,
}
</rscript>

<template title="Masks" height="400">
    <col class="p-6 gap-3">
        <input v-model="page.day" label="Day" mask="date" fill-mask :rules="[pattern('####-##-##')]" lazy-rules />
        <input v-model="page.phone" label="Phone" mask="phone" fill-mask unmasked-value />
        <input v-model="page.plate" label="Number plate" mask="AA-## XXX" placeholder="BE-12 AB3" />
        <input v-model="page.amount" label="Amount" mask="#.##" fill-mask="0" reverse-fill-mask suffix="€" />
        <text class="text-sm text-muted">In the store: {{ page.day }} {{ page.phone }} {{ page.plate }} {{ page.amount }}</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Masks" height="400">
    <col class="p-6 gap-3">
        <input v-model="page.day" label="Day" mask="date" fill-mask :rules="[pattern('####-##-##')]" lazy-rules />
        <input v-model="page.phone" label="Phone" mask="phone" fill-mask unmasked-value />
        <input v-model="page.plate" label="Number plate" mask="AA-## XXX" placeholder="BE-12 AB3" />
        <input v-model="page.amount" label="Amount" mask="#.##" fill-mask="0" reverse-fill-mask suffix="€" />
        <text class="text-sm text-muted">In the store: {{ page.day }} {{ page.phone }} {{ page.plate }} {{ page.amount }}</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub day: String,
    pub phone: String,
    pub plate: String,
    pub amount: String,
}
```

</div>

</div>

## Wait until the typing stops

With `debounce`, `@change` waits that many milliseconds after the last edit, for a search that takes a while. The text in your store is up to date all the time. Enter, and leaving the field, end the wait.

<div class="demo" data-demo="input-debounce" data-title="Wait until the typing stops" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/input-debounce.rui">
<div class="demo-stage" style="height:170px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub query: String,
    pub asked: u32,
}
</rscript>

<template title="Wait until the typing stops" height="170">
    <col class="p-6 gap-3">
        <input v-model="page.query" label="Search" debounce="400" @change="page.asked += 1" />
        <text class="text-sm text-muted">Searched {{ page.asked }} times</text>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Wait until the typing stops" height="170">
    <col class="p-6 gap-3">
        <input v-model="page.query" label="Search" debounce="400" @change="page.asked += 1" />
        <text class="text-sm text-muted">Searched {{ page.asked }} times</text>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub query: String,
    pub asked: u32,
}
```

</div>

</div>

## A field around something else

`<field>` puts a label above any control and a hint or an error under it.

<div class="demo" data-demo="field-validation" data-title="Checking what is typed" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/field-validation.rui">
<div class="demo-stage" style="height:190px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub email: String,
}

impl Page {
    pub fn bad(&self) -> bool {
        !self.email.is_empty() && !self.email.contains('@')
    }
}
</rscript>

<template title="Checking what is typed" height="190">
    <col class="p-6">
        <field label="Email" hint="Only used to sign in" :error="page.bad" error-message="An address has an @ in it">
            <input v-model="page.email" placeholder="ada@example.org" />
        </field>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Checking what is typed" height="190">
    <col class="p-6">
        <field label="Email" hint="Only used to sign in" :error="page.bad" error-message="An address has an @ in it">
            <input v-model="page.email" placeholder="ada@example.org" />
        </field>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub email: String,
}

impl Page {
    pub fn bad(&self) -> bool {
        !self.email.is_empty() && !self.email.contains('@')
    }
}
```

</div>

</div>

## A field of your own

`<field-frame>` is what the fields of the kit are drawn with. Put it in the box that is clicked or typed in, for a field that looks like them.

<div class="demo" data-demo="field-own" data-title="A field of your own" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/inputs/field-own.rui">
<div class="demo-stage" style="height:210px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Kathmandu")]
    pub place: String,
}
</rscript>

<template title="A field of your own" height="210">
    <col class="p-6">
        <box role="button" aria-label="Place" @click="page.open = !page.open">
            <field-frame drawn label="Place" :active="page.open" hint="Click it">
                <text class="text-sm">{{ page.place }}</text>
                <template #append><icon name="place" class="text-sm text-muted" /></template>
            </field-frame>
        </box>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A field of your own" height="210">
    <col class="p-6">
        <box role="button" aria-label="Place" @click="page.open = !page.open">
            <field-frame drawn label="Place" :active="page.open" hint="Click it">
                <text class="text-sm">{{ page.place }}</text>
                <template #append><icon name="place" class="text-sm text-muted" /></template>
            </field-frame>
        </box>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub open: bool,
    #[ruvi(default = "Kathmandu")]
    pub place: String,
}
```

</div>

</div>

## API

### `<input>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The text. |
| `label` | text | none | What it is for, inside the field. |
| `placeholder` | text | none | Shown while it is empty. |
| `type` | text | `text` | `text`, `password` (shows dots) or `number` (takes only digits, a sign and a decimal mark). |
| `password` | yes or no | no | Shows dots instead of the text; can follow state, for a button that shows it. |
| `prefix` | text | none | Text in front of what is typed, like `$`. |
| `suffix` | text | none | Text after what is typed, like `kg`. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it has the keyboard. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `counter` | yes or no | no | Counts the characters, under the field. |
| `maxlength` | number | `0` | The most characters it takes; 0 for any number. |
| `mask` | text | none | What is typed goes in this, like `##/##`: `#` is a digit, `S` a letter, `N` either, `A` and `a` a letter made a capital or a small one, `X` and `x` the same or a digit; anything else is added by itself, and `\` goes before a mark that is no mark. Or `date`, `datetime`, `time`, `fulltime`, `phone` or `card`. |
| `fill-mask` | text | none | Shows this character where the mask is still empty; `_` without a value. |
| `reverse-fill-mask` | yes or no | no | Fills the mask from the right, for an amount: `mask="#.##" fill-mask="0"`. |
| `unmasked-value` | yes or no | no | The model is only what was typed, without what the mask adds. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `clearable` | yes or no | no | Has a button that empties it, while there is something in it. |
| `loading` | yes or no | no | Shows a spinner. |
| `color` | color | none | The color of the label and the border while it has the keyboard; `$primary` if not given. |
| `label-color` | color | `muted` | The color of the label while it doesn't. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it has the keyboard. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `readonly` | yes or no | no | It can be read, selected and copied, not changed. |
| `disable` | yes or no | no | Grayed out: no clicks, keys or focus. |

| Event | When |
| --- | --- |
| `@clear` | It was emptied with its button. |

Slots: `#prepend`, `#append`.

### `<field>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | What is asked for, above the control. |
| `hint` | text | none | Help, below the control. |
| `error` | yes or no | no | Shows `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong. |

What is inside it is its content.

### `<field-frame>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `label` | text | none | What it is for, above the content. |
| `active` | yes or no | no | It is in use: it has the keyboard, or its list is open. |
| `drawn` | yes or no | no | It draws the border and the background. Without it the box around it does, and has the space at the sides. |
| `color` | color | `primary` | The color of the label and the border while it is in use. |
| `label-color` | color | `muted` | The color of the label while it isn't. |
| `bg-color` | color | none | The background. |
| `outlined` | yes or no | no | Only a border, not filled. |
| `filled` | yes or no | no | Filled, without a border. |
| `standout` | yes or no | no | Filled, and in its color while it is in use. |
| `borderless` | yes or no | no | No border and no background. |
| `rounded` | yes or no | no | Fully round ends. |
| `square` | yes or no | no | Square corners. |
| `dense` | yes or no | no | Less tall: as tall as without a label. |
| `rows` | number | `0` | The fewest lines it is tall, if it grows with its content; 0 for one line. |
| `tall` | yes or no | no | Its content can be more than a line, like chips: it keeps off the border. |
| `prefix` | text | none | Text in front of the content, like `$`. |
| `suffix` | text | none | Text after the content, like `kg`. |
| `hint` | text | none | Help, under the field. |
| `hide-hint` | yes or no | no | Shows the hint only while it is in use. |
| `error` | yes or no | no | Something is wrong: red, with `error-message` instead of the hint. |
| `error-message` | text | none | What is wrong, under the field. |
| `no-error-icon` | yes or no | no | No icon when something is wrong. |
| `counter` | yes or no | no | Shows `length` under the field. |
| `length` | text | none | How much is in it, like `3 / 20`. |
| `hide-bottom-space` | yes or no | no | No room under the field while there is nothing to say there. |
| `clearable` | yes or no | no | Has a button that empties it, which sends `clear`. |
| `loading` | yes or no | no | Shows a spinner. |

| Event | When |
| --- | --- |
| `@clear` | The button that empties it was clicked. |

What is inside it is its content; it also has the slots `#prepend`, `#append`.
