# For everyone

Some people can't see the window, some don't use a mouse, and some get sick from things that move. Most of what they need is there already. This page says what is left for you.

## Screen readers

People who can't see the window use it through a screen reader, like Orca. ruvi tells it what is on screen:

| On the page | The reader hears |
| --- | --- |
| A box with `@click` | A button, named by the text in it. |
| A box with `v-model` | A text field. |
| A `v-for` | A list. |
| A component of `ruvi:kit` | What it is, its name and its state. |

### What needs words from you

**A button with only an icon** has no name. Put a `<tooltip>` on it, or an `aria-label`:

```html
<btn icon="delete" aria-label="Delete" @click="page.delete" />
```

**A control of your own** looks like something it doesn't say it is. Give it a `role` and its state:

```html
<box role="switch" aria-label="Dark mode" :aria-checked="page.dark" @click="page.dark = !page.dark">
```

**A picture** has an `alt`, which says what it shows. `alt=""` says that it is only there for its looks.

[All attributes](reference.md#screen-readers).

### Check it

- `screen.read_out()` in a test is the page as a reader gets it, one element a line.
- `screen.reader_press("Save")` presses a button by the name it is read with.
- [`check()`](devkit.md#problems-it-finds) hints at `no-label`: a control without a name.
- Go through the app once with a real one. On GNOME, Super+Alt+S starts Orca.

## Without a mouse

Tab goes from one control to the next, and Enter or Space clicks it. Whatever has a `@click` can be reached like this. The focus ring shows only for those who use the keyboard. [All keys](reference.md#keyboard).

What only a double click, a right click, hovering or [a gesture](input.md#gestures) does needs a button, a menu or a key too.

## Effects are optional

A plain element with `@click` has no effects. Add the ones you want, like `class="ripple press:scale-95 hover:bg-white/5 transition"`. Kit components come with theirs. To go without:

```html
<btn label="Save" no-ripple />                       <!-- one component -->
<col no-animation>...</col>                          <!-- a part of the page -->
<template title="App" no-ripple>                     <!-- the whole app -->
<template title="App" :no-animation="settings.calm"> <!-- a setting of the user's -->
```

- `no-ripple` turns off click ripples, `no-animation` everything that eases or moves: [more](reference.md#turning-effects-off).
- To change how the whole kit answers a press, declare its class again: `<class name="pressable" apply="press:scale-97 ripple transition-160" />`.
- `RUVI_REDUCED_MOTION=1` starts any app without animations.
