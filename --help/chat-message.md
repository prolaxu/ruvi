# Chat message

What somebody said, in a bubble: at the left what the others say, at the right, with `sent`, what you do.

<div class="demo" data-demo="chat-message-basic" data-title="Messages" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chat-message-basic.rui">
<div class="demo-stage" style="height:400px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<template title="Messages" height="400">
    <col class="p-6 gap-2">
        <chat-message label="Sunday, the 19th" name="Ada" initials-of="Ada" text="Hey, how are you?" stamp="7 minutes ago" />
        <chat-message sent text="Fine, thanks! Did you see the lake?" stamp="4 minutes ago" />
        <chat-message name="Ada" avatar="../../pictures/lake.jpg" text="I did. I even took a picture, and I am not sure I ever want to leave again." stamp="Just now" />
        <chat-message sent bg-color="warning" text-color="on-primary" text="Then don't!" />
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="Messages" height="400">
    <col class="p-6 gap-2">
        <chat-message label="Sunday, the 19th" name="Ada" initials-of="Ada" text="Hey, how are you?" stamp="7 minutes ago" />
        <chat-message sent text="Fine, thanks! Did you see the lake?" stamp="4 minutes ago" />
        <chat-message name="Ada" avatar="../../pictures/lake.jpg" text="I did. I even took a picture, and I am not sure I ever want to leave again." stamp="Just now" />
        <chat-message sent bg-color="warning" text-color="on-primary" text="Then don't!" />
    </col>
</template>
```

</div>

</div>

`stamp` is the time below the text, and `label` a line above the message, for the day. A `name` and a picture usually go on one of several messages in a row only: give the others `indent`, and they stay in line with it. The picture is a file (`avatar`), the initials of a name (`initials-of`), or what you put in `#avatar`.

With `split`, each line of the `text` is a bubble of its own. Anything else goes inside: a picture, a link, a `<btn>`.

## A whole chat

`<infinite-scroll reverse>` starts at the end, stays there when a message is added, and asks for older ones as you come to the top.

<div class="demo" data-demo="chat-message-chat" data-title="A whole chat" data-source="https://github.com/prolaxu/ruvi/blob/main/site/live/demos/display/chat-message-chat.rui">
<div class="demo-stage" style="height:450px"></div>

<script type="text/plain" class="demo-file"><import src="ruvi:kit" />

<rscript>
#[derive(ruvi::Store)]
pub struct Chat {
    #[ruvi(max = 200)]
    pub said: Vec<Message>,
    pub draft: String,
    pub loading: bool,
    pub all: bool,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<Message>>,
}

#[derive(ruvi::Item)]
pub struct Message {
    pub text: String,
    pub mine: bool,
    pub at: String,
    /// The day, over the first message of one.
    pub day: String,
    /// The last of several by the same person: that one has the picture.
    pub last: bool,
}

/// The day, hour, whether it is mine, and the text; the newest last.
const SAID: [(u8, u8, bool, &str); 14] = [
    (0, 9, false, "Morning! Are we still on for the weekend?"),
    (0, 9, true, "Yes! I'd like to go up to the lake."),
    (0, 10, false, "The big one?"),
    (0, 10, false, "I haven't been there since school."),
    (0, 10, true, "That one. We could take the early train and be there by ten."),
    (0, 11, false, "How early is early?"),
    (0, 11, true, "Half past six."),
    (0, 11, false, "Oh."),
    (1, 8, false, "I bought a thermos. So I'm in."),
    (1, 8, true, "I knew I could count on you."),
    (1, 9, false, "It says rain on Sunday, by the way."),
    (1, 9, true, "Only after lunch. We will be on the way back by then."),
    (1, 9, false, "Then I'll bring the good jacket."),
    (1, 9, false, "And cake."),
];

/// Some of what was said, up to number `to`. Stands in for a server.
fn older(to: usize) -> Vec<Message> {
    let from = to.saturating_sub(6);
    (from..to)
        .map(|k| {
            let (day, hour, mine, text) = SAID[k];
            let days = ["Friday", "Saturday"];
            Message {
                text: text.into(),
                mine,
                at: format!("{hour}:{:02}", 10 + k * 3),
                day: match k == 0 || SAID[k - 1].0 != day {
                    true => days[day as usize].into(),
                    false => String::new(),
                },
                last: SAID.get(k + 1).is_none_or(|next| next.2 != mine),
            }
        })
        .collect()
}

impl Chat {
    pub fn init(&mut self) {
        self.said = older(SAID.len());
    }

    pub fn more(&mut self) {
        self.loading = true;
        let to = SAID.len() - self.said.iter().filter(|m| m.at != "now").count();
        self.load.run(move || older(to));
    }

    pub fn on_background(&mut self) {
        while let Some(more) = self.load.take() {
            self.all = more.len() < 6;
            self.said.splice(0..0, more);
            self.loading = false;
        }
    }

    pub fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        if !text.trim().is_empty() {
            let day = String::new();
            self.said.push(Message { text, mine: true, at: "now".into(), day, last: true });
        }
    }
}
</rscript>

<template title="A whole chat" height="450">
    <col class="p-6 gap-3">
        <scroll class="h-80 rounded-xl border border-line bg-surface">
            <infinite-scroll reverse offset="40" :loading="chat.loading" :disable="chat.all" @load="chat.more">
                <col class="p-3 gap-2">
                    <chat-message v-for="m in chat.said" :text="m.text" :sent="m.mine" :stamp="m.at" :label="m.day" :initials-of="!m.mine && m.last ? 'Bo' : ''" :indent="!m.mine" />
                </col>
            </infinite-scroll>
        </scroll>
        <row class="gap-2 items-center">
            <input v-model="chat.draft" class="flex-1" placeholder="Say something" aria-label="Message" @submit="chat.send" />
            <btn icon="send" round aria-label="Send" @click="chat.send" />
        </row>
    </col>
</template>
</script>

<div class="demo-code" data-tab="Template">

```html
<template title="A whole chat" height="450">
    <col class="p-6 gap-3">
        <scroll class="h-80 rounded-xl border border-line bg-surface">
            <infinite-scroll reverse offset="40" :loading="chat.loading" :disable="chat.all" @load="chat.more">
                <col class="p-3 gap-2">
                    <chat-message v-for="m in chat.said" :text="m.text" :sent="m.mine" :stamp="m.at" :label="m.day" :initials-of="!m.mine && m.last ? 'Bo' : ''" :indent="!m.mine" />
                </col>
            </infinite-scroll>
        </scroll>
        <row class="gap-2 items-center">
            <input v-model="chat.draft" class="flex-1" placeholder="Say something" aria-label="Message" @submit="chat.send" />
            <btn icon="send" round aria-label="Send" @click="chat.send" />
        </row>
    </col>
</template>
```

</div>

<div class="demo-code" data-tab="Script">

```rust,ignore
#[derive(ruvi::Store)]
pub struct Chat {
    #[ruvi(max = 200)]
    pub said: Vec<Message>,
    pub draft: String,
    pub loading: bool,
    pub all: bool,
    #[ruvi(skip)]
    load: ruvi::Background<Vec<Message>>,
}

#[derive(ruvi::Item)]
pub struct Message {
    pub text: String,
    pub mine: bool,
    pub at: String,
    /// The day, over the first message of one.
    pub day: String,
    /// The last of several by the same person: that one has the picture.
    pub last: bool,
}

/// The day, hour, whether it is mine, and the text; the newest last.
const SAID: [(u8, u8, bool, &str); 14] = [
    (0, 9, false, "Morning! Are we still on for the weekend?"),
    (0, 9, true, "Yes! I'd like to go up to the lake."),
    (0, 10, false, "The big one?"),
    (0, 10, false, "I haven't been there since school."),
    (0, 10, true, "That one. We could take the early train and be there by ten."),
    (0, 11, false, "How early is early?"),
    (0, 11, true, "Half past six."),
    (0, 11, false, "Oh."),
    (1, 8, false, "I bought a thermos. So I'm in."),
    (1, 8, true, "I knew I could count on you."),
    (1, 9, false, "It says rain on Sunday, by the way."),
    (1, 9, true, "Only after lunch. We will be on the way back by then."),
    (1, 9, false, "Then I'll bring the good jacket."),
    (1, 9, false, "And cake."),
];

/// Some of what was said, up to number `to`. Stands in for a server.
fn older(to: usize) -> Vec<Message> {
    let from = to.saturating_sub(6);
    (from..to)
        .map(|k| {
            let (day, hour, mine, text) = SAID[k];
            let days = ["Friday", "Saturday"];
            Message {
                text: text.into(),
                mine,
                at: format!("{hour}:{:02}", 10 + k * 3),
                day: match k == 0 || SAID[k - 1].0 != day {
                    true => days[day as usize].into(),
                    false => String::new(),
                },
                last: SAID.get(k + 1).is_none_or(|next| next.2 != mine),
            }
        })
        .collect()
}

impl Chat {
    pub fn init(&mut self) {
        self.said = older(SAID.len());
    }

    pub fn more(&mut self) {
        self.loading = true;
        let to = SAID.len() - self.said.iter().filter(|m| m.at != "now").count();
        self.load.run(move || older(to));
    }

    pub fn on_background(&mut self) {
        while let Some(more) = self.load.take() {
            self.all = more.len() < 6;
            self.said.splice(0..0, more);
            self.loading = false;
        }
    }

    pub fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        if !text.trim().is_empty() {
            let day = String::new();
            self.said.push(Message { text, mine: true, at: "now".into(), day, last: true });
        }
    }
}
```

</div>

</div>

To a screen reader each message is a group with the name of who said it, or "You".

## API

### `<chat-message>`

| Prop | Type | Default | What it does |
| --- | --- | --- | --- |
| `text` | text | none | What was said. |
| `split` | yes or no | no | Each line of `text` is a bubble of its own, 20 at most. |
| `sent` | yes or no | no | It is yours: at the right. |
| `name` | text | none | Who said it, above the text. |
| `avatar` | text | none | A picture of who said it: a file. |
| `initials-of` | text | none | The initials of this name instead of a picture. |
| `indent` | yes or no | no | Leaves the room of the picture free, so that several in a row are in line. |
| `stamp` | text | none | When it was said, under the text. |
| `label` | text | none | A line above it, in the middle: the day. |
| `bg-color` | color | none | The color of the bubble. Else the brand color for what you `sent`, and a gray. |
| `text-color` | color | none | The color of the text in it. |

What is inside it is its content; it also has the slots `#label`, `#avatar`, `#stamp`.
