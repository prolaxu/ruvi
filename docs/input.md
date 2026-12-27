# Keyboard, mouse, touch and files

React to what the user does: clicks, shortcuts, typing, swipes, and files that are chosen or dropped.

## Clicks and shortcuts

```html
<template title="Notes">
    <col @keydown.ctrl.s="notes.save">
        <row v-for="(n, i) in notes.all" @click="notes.open(i)" @contextmenu="notes.menu(i)">
            <text>{{ n.title }}</text>
        </row>
    </col>
</template>
```

| Event | When |
| --- | --- |
| `@click` | A click or a tap, and Enter or Space when it has the focus. |
| `@dblclick` | The second of two quick clicks. |
| `@contextmenu` | A right click, or a long press with a finger. |
| `@keydown.ctrl.s`, `@keydown.enter` | That key, while the element or one in it has the focus. The page's outermost element also hears keys when nothing has it, so shortcuts go there. |
| `@mouseenter`, `@mouseleave` | The pointer comes onto it, and leaves. |

[All of them](reference.md#interaction-attributes), with the names of the keys. [What the keyboard does by itself](reference.md#keyboard).

## Text input

For a text field with a label and a frame, use the kit's [`<input>`](components/input.md), [`<textarea>`](components/textarea.md) or [`<search>`](components/search.md):

[Example: Wait until the typing stops](../site/live/demos/inputs/input-debounce.rui)

They are made of a box with `v-model`, which edits a `String` of a store. A field of your own is one too:

```html
<box class="h-10 px-3 rounded-lg border border-line focus:border-primary" v-model="page.name"
     aria-label="Name" maxlength="80" @submit="page.save">
    <text>{{ page.name }}</text>
</box>
```

What is below works on any of them.

### React to typing

| | |
| --- | --- |
| `@submit="store.action"` | On Enter. |
| `@change` | After each edit. With `debounce="300"`, once the typing stops for that many milliseconds. |
| `@focus`, `@blur` | When the keyboard comes, and when it goes. |

### Limit what can be typed

| | |
| --- | --- |
| `maxlength="80"` | Its length. |
| `accept="number"` | Takes only what a number is written with. |
| `mask="##/##"` | Puts what is typed in a form, like a date or a [phone number](components/input.md#masks). |
| `readonly` | Leaves only selecting and copying. |
| `v-model.trim` | Takes the spaces around the text away when the field is left or submitted. |

To check what was typed, a kit field takes `rules`, and a [`<form>`](components/form.md) looks at all of them before it is sent.

### Several lines

`multiline` makes a field that wraps and takes several lines: Enter adds a line, Ctrl+Enter submits. The kit's `<textarea>` is one.

### Put the keyboard in a field

- `autofocus` does so at the start, and in a dialog when it opens.
- From an action, `ruvi::focus("notes.title")` goes to the field with that `v-model`, and `ruvi::focus_all` also selects its text.
- In a `v-for`, `v-model="todo.name"` edits that row's field. `ruvi::focus("page.todos[2].name")` goes to the third.
- With [event code of your own](app-events.md), `ui.focus(Some("notes.title"))` moves the keyboard, and `ui.focused_input()` tells which field has it.

`ruvi::copy(text)` fills the clipboard.

### Keys that work in every field

| Keys | |
| --- | --- |
| Click, arrows, Home, End | Move the caret; with Ctrl, arrows go by word. Shift selects. |
| Double click, Ctrl+A | Select a word, or all. |
| Ctrl+C, X, V | Copy, cut, paste. Ctrl+Insert, Shift+Delete and Shift+Insert too. |
| Ctrl+Backspace | Deletes a word. |
| Ctrl+Z, Ctrl+Shift+Z or Ctrl+Y | Undo, a word at a time, and redo. |
| Tab, Shift+Tab | To the next field or button, and back. |
| Esc, or a click elsewhere | Leaves the field. |

Input methods for Chinese, Japanese and other languages work. What is being composed shows at the caret, and is in the store once it is finished.

### An editor of your own

- `focused` is a bool inside the box, for what shows only then: `<box v-if="focused" .../>`.
- `caret="store.caret"` keeps a `pub caret: ruvi::Sel` field at the caret, in bytes of the text. Set it to move the caret. `ruvi::edit::insert` writes at it.
- `highlight="crate::sql::colors"` on the `<text>` inside colors parts of it. It is a Rust function from the text to `Vec<(Range<usize>, ruvi::Color)>`, called when the text changes.
- `@keydown.enter.capture="store.enter"` comes before the field uses the key. If the method returns a `bool`, `false` hands the key on. So a list of suggestions can take Enter only while it is open.
- Put that list in `<overlay v-if="..." position="caret">`. It follows the caret while typing goes on.

`examples/db-client` has such an editor.

## Gestures

`@swipe`, `@pan`, `@hold` and `@click.repeat` go on any box, and work with a finger and with the mouse:

```html
<box @swipe.horizontal="album.turn($event.direction)" />
<box @pan.down="sheet.pull($event.y, $event.end)" />
<box @hold="page.menu = true" />
<btn icon="add" aria-label="More" @click.repeat="page.count += 1" />
```

[Example: Swipe, pan and hold](../site/live/demos/lists/gestures-basic.rui)

| Event | When |
| --- | --- |
| `@swipe` | Flicked. `$event.direction` is `'left'`, `'right'`, `'up'` or `'down'`. |
| `@pan` | Dragged from anywhere in it. `$event.x` and `$event.y` are how far. |
| `@hold` | Pressed for a while without moving. |
| `@click.repeat` | Clicked, and again and again while it stays pressed. |

[What each tells](reference.md#interaction-attributes), and the ways it can be for: `.left`, `.right`, `.up`, `.down`, `.horizontal` and `.vertical`.

**A gesture can't be seen, and not everyone can make it.** Whatever one does needs a button, a menu or a key too.

### Gestures and scrolling

The first few pixels decide what a press becomes, and it stays that until it is let go:

- The innermost box with a gesture for that way gets it. Then nothing is clicked.
- A finger scrolls instead when the way is one that the gesture doesn't name. So a row in a list takes `@pan.horizontal`, and the list still scrolls up and down.
- A `<scroll>` inside the box goes first, as long as it can go further that way. At its top, `@pan.down` around it begins.
- A gesture inside a `<scroll>` goes before scrolling. With `.edge` it waits until that is at its end: `@pan.down.edge` in a list begins only at the list's top.
- `@drag`, and selecting text in a field with the mouse, go before any gesture.

About `@pan`:

- It counts from where it was told apart from a click, so what follows it doesn't jump.
- What moves in the element goes along at once, also if it has a `transition`. That eases it back when it is let go.
- It always gets an `$event.end`, also when the system takes the finger away.

In a test, `screen.swipe(from, to)` is a finger and `screen.drag_at(from, to)` the mouse. `screen.hold(from, to)`, `screen.wait(0.6)` and `screen.let_go()` do it slowly.

## Choosing files

`ruvi::Files` opens the desktop's own dialogs. The answer comes like that of [background work](state.md#background-work), and is empty if the user cancelled:

```rust
#[derive(ruvi::Store)]
pub struct Photos {
    pub photo: String,
    #[ruvi(skip)]
    chosen: ruvi::Background<Vec<std::path::PathBuf>>,
}

impl Photos {
    pub fn choose(&mut self) {
        ruvi::Files::new()
            .filter("Pictures", &["png", "jpg", "webp"])
            .open(&self.chosen);
    }
    pub fn on_background(&mut self) {
        while let Some(files) = self.chosen.take() {
            if let Some(file) = files.first() {
                self.photo = file.display().to_string();
            }
        }
    }
}
```

| Ends with | It asks for |
| --- | --- |
| `open`, `open_many` | One file, or any number. |
| `folder` | A folder. |
| `save` | Where to save a file. |
| `write` | The same, and [writes text or bytes there](helpers.md#saving-a-file). |
| `open_here`, `open_many_here` | Files, for [the box they could be dropped on](#dropped-files). |

Before that, `title`, `filter`, `start_in` and `name` set up the dialog.

- For a form, the kit has [`<file>`](components/file.md) and [`<uploader>`](components/uploader.md).
- In a test no dialog opens: `screen.choose_files(["a.png"])` says what the next one answers.
- Phones and browsers have [no dialogs](platforms.md#what-doesnt-work-yet), and answer as if the user cancelled.

## Dropped files

`@drop-files` on any box runs when files are dropped on it, and `@drag-files` when some are held over the window:

[Example: Your own box](../site/live/demos/inputs/drop-files.rui)

- `$event` of `@drop-files` is a `String` with a path in each line. An action written alone gets it, and `ruvi::paths` takes it apart:

```rust
pub fn add(&mut self, files: String) {
    self.photos.extend(ruvi::paths(&files).map(Photo::new));
}
```

- `$event` of `@drag-files` is true while files are held over the window, and false when they aren't any more.
- `Files::open_here` and `open_many_here`, in the action of a `@click`, open a dialog whose answer goes to the `@drop-files` of the box that was clicked, or the nearest around it. So both ways end in one place.

**Always have a button too.** [Where files can be dropped](platforms.md#files-that-are-dropped) depends on the system.

No system says where over the window the files are. So:

- With one such box in sight, a drop anywhere in the window is for it.
- With several, it goes to the innermost one that the pointer is on when it next moves, which is right after the drop. All of them hear `@drag-files`.
- While a dialog is open, only what is in the dialog counts.

In a test, `screen.drop_files("Drop pictures here", ["a.png"])` drops some, and `screen.hold_files(true)` holds them over the window.
