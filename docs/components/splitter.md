# Splitter

Two panes with a bar between them to drag. The arrow keys move it too; Home and End go to its limits, `min` and `max`.

[Example: Drag the bar](../../site/live/demos/layout/splitter-basic.rui)

## Above each other

`horizontal` puts one pane over the other. Give the splitter a height then.

[Example: Above each other](../../site/live/demos/layout/splitter-horizontal.rui)

## In pixels

With `unit="px"`, the first pane keeps its width when the window changes. With `reverse`, the second one does. For a grip of your own, fill `<template #separator>`.

[Example: A side pane that keeps its width](../../site/live/demos/layout/splitter-px.rui)

## API

[API: splitter](../../crates/ruvi-build/kit/layout/splitter.rui)
