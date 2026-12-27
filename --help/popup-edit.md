# Popup edit

Shows a value. A click on it, or Enter with the keyboard on it, opens a small form to change it.

<div class="demo" data-demo="popup-edit-basic" data-title="Click to change" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/popup-edit-basic.rui">
<div class="demo-stage" style="height:380px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub about: String,
    pub stars: String,
}

impl Page {
    pub fn init(&mut self) {
        self.name = "Mira Lang".into();
        self.stars = "3".into();
    }
}
</rscript>

<template title="Click to change" height="380">
    <col class="p-6 gap-5">
        <col class="gap-1">
            <text class="label">Name: Enter saves</text>
            <popup-edit class="w-fit" v-model="page.name" title="Name" hint="At least 2 letters" :rules="[required, min_length(2)]" />
        </col>
        <col class="gap-1">
            <text class="label">About: several lines, with buttons</text>
            <popup-edit class="w-fit" v-model="page.about" type="textarea" title="About" placeholder="Nothing yet" buttons />
        </col>
        <col class="gap-1">
            <text class="label">Stars: a field of your own, and a click outside saves</text>
            <popup-edit class="w-fit" v-model="page.stars" title="Stars" auto-save width="190">
                <chip icon="star" :label="page.stars + ' of 5'" />
                <template #edit="{ value }">
                    <select v-model="value" aria-label="Stars">
                        <select-option v-model="value" value="1" label="1" />
                        <select-option v-model="value" value="2" label="2" />
                        <select-option v-model="value" value="3" label="3" />
                        <select-option v-model="value" value="4" label="4" />
                        <select-option v-model="value" value="5" label="5" />
                    </select>
                </template>
            </popup-edit>
        </col>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Click to change" height="380">
    <col class="p-6 gap-5">
        <col class="gap-1">
            <text class="label">Name: Enter saves</text>
            <popup-edit class="w-fit" v-model="page.name" title="Name" hint="At least 2 letters" :rules="[required, min_length(2)]" />
        </col>
        <col class="gap-1">
            <text class="label">About: several lines, with buttons</text>
            <popup-edit class="w-fit" v-model="page.about" type="textarea" title="About" placeholder="Nothing yet" buttons />
        </col>
        <col class="gap-1">
            <text class="label">Stars: a field of your own, and a click outside saves</text>
            <popup-edit class="w-fit" v-model="page.stars" title="Stars" auto-save width="190">
                <chip icon="star" :label="page.stars + ' of 5'" />
                <template #edit="{ value }">
                    <select v-model="value" aria-label="Stars">
                        <select-option v-model="value" value="1" label="1" />
                        <select-option v-model="value" value="2" label="2" />
                        <select-option v-model="value" value="3" label="3" />
                        <select-option v-model="value" value="4" label="4" />
                        <select-option v-model="value" value="5" label="5" />
                    </select>
                </template>
            </popup-edit>
        </col>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Page {
    pub name: String,
    pub about: String,
    pub stars: String,
}

impl Page {
    pub fn init(&mut self) {
        self.name = "Mira Lang".into();
        self.stars = "3".into();
    }
}
```

</div>

</div>

The value changes when it is saved, not while one types:

- **Enter** saves and closes it; in a `textarea`, Ctrl+Enter.
- **Esc** and a click outside close it without a change. With `auto-save` a click outside saves too, if what is typed is right.
- `buttons` adds one to save and one to cancel. With `persistent` only these close it, and Enter.

Then the keyboard goes back to the value it came from.

Its `rules` are [those of a field](form.md#rules): as long as one is broken it stays open and says why. `@save` tells what the value is now and what it was; `@cancel` that nothing changed.

What is between its tags shows in place of the plain value. The slot `edit` holds a field of your own: bind the `value` it gives, and that is what gets saved. Give the field itself the `rules` then, and `autofocus` if it is a text field.

```html
<popup-edit v-model="page.city" title="City">
    <chip :label="page.city" />
    <template #edit="{ value }"><select v-model="value" :options="page.cities" /></template>
</popup-edit>
```

## In a table

<div class="demo" data-demo="popup-edit-table" data-title="In a table" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/popup-edit-table.rui">
<div class="demo-stage" style="height:300px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: i32,
}

#[derive(ruvi::Store)]
pub struct Page {
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
}

impl Page {
    pub fn init(&mut self) {
        let part = |name: &str, stock| Part { name: name.into(), stock };
        self.parts = vec![part("Bolt M4", 120), part("Nut M4", 340), part("Washer", 75)];
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
    }

    /// The field holds text; the row, a number.
    pub fn count(&mut self, row: usize, now: String) {
        if let Ok(n) = now.parse() {
            self.parts[row].stock = n;
        }
    }
}
</rscript>

<template title="In a table" height="300">
    <col class="p-6">
        <data-table title="Parts" :rows="page.parts" :columns="page.columns" hide-bottom>
            <template #body-cell="{ row, column, index, value }">
                <popup-edit v-if="column.name == 'name'" v-model="row.name" title="Name" :rules="[required]" />
                <popup-edit v-if="column.name == 'stock'" type="number" width="180" title="In stock" :rules="[required, integer, min(0)]"
                            :model="value" @update:model="page.count(index, $event)" />
            </template>
        </data-table>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="In a table" height="300">
    <col class="p-6">
        <data-table title="Parts" :rows="page.parts" :columns="page.columns" hide-bottom>
            <template #body-cell="{ row, column, index, value }">
                <popup-edit v-if="column.name == 'name'" v-model="row.name" title="Name" :rules="[required]" />
                <popup-edit v-if="column.name == 'stock'" type="number" width="180" title="In stock" :rules="[required, integer, min(0)]"
                            :model="value" @update:model="page.count(index, $event)" />
            </template>
        </data-table>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub stock: i32,
}

#[derive(ruvi::Store)]
pub struct Page {
    pub parts: Vec<Part>,
    pub columns: Vec<ruvi::Column>,
}

impl Page {
    pub fn init(&mut self) {
        let part = |name: &str, stock| Part { name: name.into(), stock };
        self.parts = vec![part("Bolt M4", 120), part("Nut M4", 340), part("Washer", 75)];
        self.columns = vec![
            ruvi::Column::new("name", "Name").sortable(),
            ruvi::Column::new("stock", "In stock").right().sortable(),
        ];
    }

    /// The field holds text; the row, a number.
    pub fn count(&mut self, row: usize, now: String) {
        if let Ok(n) = now.parse() {
            self.parts[row].stock = n;
        }
    }
}
```

</div>

</div>

It holds text. For a number in your list, give the text with `:model` and take the change with `@update:model`, as here; `$event` is the new text.

It has its own state, so it can't be in the rows of a `virtual` list or of a data table with `virtual-scroll`.

## API

### `<popup-edit>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `v-model` | text | **needed** | The value. It changes when it is saved, not while one types. |
| `title` | text | none | What it is, above the field. Screen readers say it too. |
| `type` | text | `text` | `text`, `number`, `password`, or `textarea` for several lines, where Ctrl+Enter saves. |
| `label` | text | none | The label in the field. |
| `placeholder` | text | none | Shows in the field while it is empty, and in place of an empty value. |
| `hint` | text | none | Help, under the field. |
| `maxlength` | number | `0` | The most characters it takes; 0 for any number. |
| `buttons` | yes or no | no | Has a button to save and one to cancel. |
| `label-set` | text | none | What is on the button that saves, if not "Set". |
| `label-cancel` | text | none | What is on the other one, if not "Cancel". |
| `auto-save` | yes or no | no | A click outside saves too, if what is typed is right. Esc never does. |
| `persistent` | yes or no | no | A click outside or Esc doesn't close it. Give it `buttons`. |
| `disable` | yes or no | no | It can't be changed. |
| `align` | text | `left` | Where the value is if there is room beside it, and which side of the form is in line with it: `left`, `center` or `right`. In a table, as the cell has it. If not given, that of the `<td>` around it. |
| `width` | text | `260` | How wide the form is, in pixels. |
| `color` | color | `primary` | The color of the field and the buttons. |

| Event | When |
| --- | --- |
| `@save` | It was changed: what it is now, and what it was. |
| `@cancel` | Closed without a change. |
| `@open` | It is open now. |
| `@close` | It isn't open any more, whatever did that. |

What is inside it is its content; it also has the slots `#edit`.
