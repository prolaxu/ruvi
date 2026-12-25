# Tree

Folders and files. The store has one flat list of the rows that show, each with its `level`; opening a folder puts its rows in the list. With the keyboard, Right opens a folder and Left closes it.

[Example: A tree](../../site/live/demos/lists/tree-basic.rui)

## Icons

`icon` goes in front of the name, and what is inside a `<tree-item>` at the end. A long name ends in `…`. `disable` grays a row out.

[Example: Icons and more at the end](../../site/live/demos/lists/tree-icons.rui)

Its rows are all as high, so a tree of thousands can be `virtual`, as in a [list](list.md).

## API

[API: tree-item](../../crates/ruvi-build/kit/lists/tree-item.rui)
