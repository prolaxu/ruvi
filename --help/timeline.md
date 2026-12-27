# Timeline

Events in order, the latest one first or last.

<div class="demo" data-demo="timeline-basic" data-title="What happened" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/timeline-basic.rui">
<div class="demo-stage" style="height:260px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="What happened" height="260">
    <col class="p-6">
        <timeline>
            <timeline-entry title="Delivered" subtitle="Today, 9:12" color="positive" />
            <timeline-entry title="On its way" subtitle="Yesterday"><text class="text-sm text-muted">Left the warehouse by train.</text></timeline-entry>
            <timeline-entry title="Ordered" subtitle="Monday" last />
        </timeline>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="What happened" height="260">
    <col class="p-6">
        <timeline>
            <timeline-entry title="Delivered" subtitle="Today, 9:12" color="positive" />
            <timeline-entry title="On its way" subtitle="Yesterday"><text class="text-sm text-muted">Left the warehouse by train.</text></timeline-entry>
            <timeline-entry title="Ordered" subtitle="Monday" last />
        </timeline>
    </col>
</template>
```

</div>

</div>

## Icons and headings

`icon` goes in the dot, `body` under the title. `heading` is a title over the entries after it. A `color` on the timeline counts for all its entries.

<div class="demo" data-demo="timeline-icons" data-title="Icons and headings" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/timeline-icons.rui">
<div class="demo-stage" style="height:370px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="Icons and headings" height="370">
    <col class="p-6">
        <timeline color="secondary">
            <timeline-entry heading title="March" />
            <timeline-entry title="Released" subtitle="Friday" icon="rocket" color="positive" body="Version 0.2.0 is out." />
            <timeline-entry title="Found a bug" subtitle="Tuesday" icon="bug_report" color="negative" body="And fixed it the same day." />
            <timeline-entry title="Started" subtitle="Monday" icon="flag" last />
        </timeline>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Icons and headings" height="370">
    <col class="p-6">
        <timeline color="secondary">
            <timeline-entry heading title="March" />
            <timeline-entry title="Released" subtitle="Friday" icon="rocket" color="positive" body="Version 0.2.0 is out." />
            <timeline-entry title="Found a bug" subtitle="Tuesday" icon="bug_report" color="negative" body="And fixed it the same day." />
            <timeline-entry title="Started" subtitle="Monday" icon="flag" last />
        </timeline>
    </col>
</template>
```

</div>

</div>

## On both sides

`layout="comfortable"` puts the subtitles on the other side of the line, from a window width of 640 pixels on.

<div class="demo" data-demo="timeline-comfortable" data-title="On both sides of the line" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/data/timeline-comfortable.rui">
<div class="demo-stage" style="height:280px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />


<template title="On both sides of the line" height="280">
    <col class="p-6">
        <timeline layout="comfortable">
            <timeline-entry title="Delivered" subtitle="Today, 9:12" color="positive" />
            <timeline-entry title="On its way" subtitle="Yesterday" body="Left the warehouse by train." />
            <timeline-entry title="Ordered" subtitle="Monday" last />
        </timeline>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="On both sides of the line" height="280">
    <col class="p-6">
        <timeline layout="comfortable">
            <timeline-entry title="Delivered" subtitle="Today, 9:12" color="positive" />
            <timeline-entry title="On its way" subtitle="Yesterday" body="Left the warehouse by train." />
            <timeline-entry title="Ordered" subtitle="Monday" last />
        </timeline>
    </col>
</template>
```

</div>

</div>

## API

### `<timeline>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `color` | color | `primary` | The color of the dots of its entries. |
| `layout` | text | `dense` | `dense`, or `comfortable`: the subtitles on the other side of the line, from a window width of 640 on. |

What is inside it is its content.

### `<timeline-entry>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `title` | text | none | What happened. |
| `subtitle` | text | none | When, or a smaller second line. |
| `body` | text | none | The text under them. |
| `icon` | text | none | An icon in its dot. |
| `color` | color | `primary` | The color of its dot. The timeline's, if it isn't given. If not given, that of the `<timeline>` around it. |
| `heading` | yes or no | no | A title over the entries after it, without a dot. |
| `last` | yes or no | no | Nothing comes after it: no line down. |
| `layout` | text | `dense` | Where its subtitle is: `dense` or `comfortable`. The timeline's, if it isn't given. If not given, that of the `<timeline>` around it. |

What is inside it is its content; it also has the slots `#title`.
