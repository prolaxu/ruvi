# Icon

`<icon>` is part of the language, not of the kit. It has 874 names, from Font Awesome 4.7 and the common Material ones; a name that doesn't exist fails the build with a suggestion. Size and color are those of text.

For others, put `.svg` files in a folder and name it in a `<style>`: `<icons src="icons" />`. [Icons of your own](../theming.md#icons-of-your-own) says how, and where to get sets.

[Example: Icons](../../site/live/demos/display/icon-basic.rui)

| Attribute | What it does |
| --- | --- |
| `name` | Which icon. `:name="on ? 'check' : 'close'"` follows the state. |
| `class` | `text-xl` sets the size, `text-primary` the color. |
