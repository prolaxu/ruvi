# Avatar

Stands for a person: the initials of a name, an icon, or a few letters of your own.

[Example: Avatars](../../site/live/demos/display/avatar-basic.rui)

## Sizes

`size` goes from `xs` to `xl`; `font-size` changes only the letters.

[Example: Sizes](../../site/live/demos/display/avatar-sizes.rui)

## A picture

What is inside replaces the initials, fills the avatar and is as round as it is. Keep the `label`: screen readers say it.

```html
<avatar label="Ada Lovelace"><img src="ada.png" class="w-full h-full" /></avatar>
```

## API

[API: avatar](../../crates/ruvi-build/kit/display/avatar.rui)
