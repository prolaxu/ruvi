# Showcase

Whole screens, made with nothing but ruvi's components and classes. They run right here: click around, and use the arrows in the corner of each to see it over the whole window, or as narrow as a phone.

Each is one file. **Copy file** takes all of it: put it in `ui/app.rui` of [a new app](start.md) and it is a native program.

## A shop's dashboard

Point at the line, switch between week, month and year, and make it narrow: the menu slides away and the four numbers become two rows.

[Example: A shop's dashboard](../site/live/demos/showcase/showcase-shop.rui)

What it uses: [layout](components/layout.md) with a drawer, the [grid](layout-grid.md#grid), [placing things freely](lists.md#placing-things-freely) for the chart.

## A music player

It really counts the time, and goes on to the next song. The colors follow the song.

[Example: A music player](../site/live/demos/showcase/showcase-music.rui)

What it uses: `@timer` for what moves, [slider](components/slider.md), gradients.

## A smart home

[Example: A smart home](../site/live/demos/showcase/showcase-home.rui)

What it uses: [knob](components/knob.md), [toggle](components/toggle.md), [chip](components/chip.md), `v-for` over a list that changes with the room.

## A mail app

On a phone, a letter covers the list and an arrow leads back.

[Example: A mail app](../site/live/demos/showcase/showcase-mail.rui)

What it uses: [search](components/search.md), [dialog](components/dialog.md), [notify](components/notify.md), `@resize` to know how wide it is.

## A board

Drag a card to another column.

[Example: A board](../site/live/demos/showcase/showcase-board.rui)

What it uses: [`@drag`](input.md#gestures), `<scroll sideways>`, a list in a list.

## A wallet

Pick a person and an amount, and send it.

[Example: A wallet](../site/live/demos/showcase/showcase-wallet.rui)

What it uses: gradients, [avatar](components/avatar.md), [notify](components/notify.md).

## Bigger ones

The [examples](../examples) are whole projects with tests: notes with a database, a database client, a process manager, and `mission-control`, which draws thousands of moving things.
