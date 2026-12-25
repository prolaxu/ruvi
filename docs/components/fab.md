# Floating button

The main action of a page, floating over a corner of the window while the page scrolls.

[Example: A floating button](../../site/live/demos/buttons/fab-basic.rui)

## With actions

Put `<fab-action>`s inside, and the button opens them. They close after a click, with Esc, or with a click beside them. `v-model` binds whether they are open, `direction` says where they go, and `persistent` keeps them open until one is picked.

[Example: With actions](../../site/live/demos/buttons/fab-actions.rui)

## Corners and sizes

[Example: Corners and sizes](../../site/live/demos/buttons/fab-looks.rui)

## API

[API: fab](../../crates/ruvi-build/kit/buttons/fab.rui)

[API: fab-action](../../crates/ruvi-build/kit/buttons/fab-action.rui)
