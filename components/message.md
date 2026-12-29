# Message

A message in a conversation: who sent it, what it says and when.

```sh
cargo incular add message
```

- Works with incular 0.1.6
- Also adds: bubble, theme

## Usage

```rust
use crate::ui::{
    avatar::Avatar, bubble::{Bubble, BubbleSide, BubbleVariant},
    message::Message,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let theirs = Message::new([
        Bubble::new("The train leaves at nine. Shall I get the tickets?")
            .variant(BubbleVariant::Secondary),
    ])
    .avatar(Avatar::new("Ada Lovelace").size(32.0))
    .header("Ada Lovelace");
    let own = Message::new([Bubble::new("Yes please, two of them.").side(BubbleSide::End)])
        .side(BubbleSide::End)
        .footer("Read at 9:41");
    Column::new([theirs, own])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
```

## Examples

### Several bubbles

One picture for everything that someone says in a row.

```rust
use crate::ui::{
    avatar::Avatar, bubble::{Bubble, BubbleVariant},
    message::Message,
};
use incular::prelude::*;

pub fn several() -> Widget {
    Message::new([
        Bubble::new("I found the photos.").variant(BubbleVariant::Secondary),
        Bubble::new("There are about three hundred.").variant(BubbleVariant::Secondary),
        Bubble::new("I will send you the best ten.").variant(BubbleVariant::Secondary),
    ])
    .avatar(Avatar::new("Grace Hopper").size(32.0))
    .footer("Grace, 14:20")
    .into()
}
```

### With an attachment

```rust
use crate::ui::{
    attachment::Attachment, bubble::{Bubble, BubbleSide},
    icons::lucide, message::Message, vector::vector,
};
use incular::prelude::*;

pub fn attachment() -> Widget {
    let file = Attachment::new("floor-plan.pdf")
        .detail("PDF, 1.2 MB")
        .icon(|color| vector(lucide::FILE_TEXT, 16.0, color));
    let content: [Widget; 2] = [
        Align::new(AlignmentDirectional::CENTER_END, file)
            .height_factor(1.0)
            .into(),
        Bubble::new("The kitchen is on the left now.")
            .side(BubbleSide::End)
            .into(),
    ];
    Message::new(content).side(BubbleSide::End).into()
}
```

Its icons: `cargo incular add icons/lucide/file-text`

### With actions

Buttons under an answer that has no box.

```rust
use crate::ui::{
    bubble::{Bubble, BubbleVariant},
    button::{Button, ButtonVariant},
    icons::lucide, message::Message, vector::vector,
};
use incular::prelude::*;

pub fn actions() -> Widget {
    let answer = Bubble::new(
        "Water boils at a lower temperature up there, so pasta takes a few minutes longer.",
    )
    .variant(BubbleVariant::Ghost);
    let button = |label, icon| {
        Button::icon(label, move |color| vector(icon, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(|| {})
    };
    let actions = Row::new([
        button("Copy", lucide::COPY),
        button("Good answer", lucide::THUMBS_UP),
        button("Bad answer", lucide::THUMBS_DOWN),
        button("Try again", lucide::REFRESH_CW),
    ])
    .main_axis_size(MainAxisSize::Min);
    Message::new([answer]).actions(actions).into()
}
```

Its icons: `cargo incular add icons/lucide/copy icons/lucide/refresh-cw icons/lucide/thumbs-down icons/lucide/thumbs-up`

## ui/message.rs

```rust
//! A message in a conversation: who sent it, what it says and when.

use super::{bubble::BubbleSide, theme::Theme};
use incular::prelude::*;

/// Lines up small text with the words in a bubble.
const INDENT: f32 = 12.0;

/// The content under a name and over a footnote, beside a picture.
#[derive(Clone)]
pub struct Message {
    content: Vec<Widget>,
    side: BubbleSide,
    avatar: Option<Widget>,
    header: Option<String>,
    footer: Option<Widget>,
}

impl Message {
    /// `content` is usually one [`super::bubble::Bubble`], or several with
    /// attachments between them. Give each the same side as the message.
    #[must_use]
    pub fn new(content: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            content: content.into_iter().map(Into::into).collect(),
            side: BubbleSide::default(),
            avatar: None,
            header: None,
            footer: None,
        }
    }

    #[must_use]
    pub fn side(mut self, side: BubbleSide) -> Self {
        self.side = side;
        self
    }

    /// A picture of the sender, 32 high.
    #[must_use]
    pub fn avatar(mut self, avatar: impl Into<Widget>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    /// A line above the content, usually the sender's name.
    #[must_use]
    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// A line below the content, such as the time.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        let footer = footer.into();
        self.footer = Some(
            Builder::new(move |context| {
                let theme = Theme::of(context);
                let footer = Text::new(footer.clone()).style(Theme::small(theme.muted_foreground));
                Padding::new(EdgeInsets::symmetric(INDENT, 0.0), footer).into()
            })
            .into(),
        );
        self
    }

    /// Something else below the content, such as buttons to copy it or to try
    /// again.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.footer = Some(actions.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let edge = match self.side {
            BubbleSide::Start => AlignmentDirectional::CENTER_START,
            BubbleSide::End => AlignmentDirectional::CENTER_END,
        };
        let aligned = |line: Widget| Align::new(edge, line).height_factor(1.0);
        let mut lines: Vec<Widget> = Vec::new();
        lines.extend(self.header.clone().map(|header| {
            let style = Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM);
            let header = Text::new(header).style(style);
            aligned(Padding::new(EdgeInsets::symmetric(INDENT, 0.0), header).into()).into()
        }));
        lines.extend(self.content.iter().cloned());
        let body = stretched(lines);
        let mut parts: Vec<Widget> = self.avatar.clone().into_iter().collect();
        parts.push(Expanded::new(body).into());
        if self.side == BubbleSide::End {
            parts.reverse();
        }
        let row = Row::new(parts)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(8.0);
        let Some(footer) = self.footer.clone() else {
            return row.into();
        };
        // The picture stays beside the content, so the footer is on its own.
        let room = if self.avatar.is_some() { 40.0 } else { 0.0 };
        let insets = match self.side {
            BubbleSide::Start => EdgeInsetsDirectional::only(room, 0.0, 0.0, 0.0),
            BubbleSide::End => EdgeInsetsDirectional::only(0.0, 0.0, room, 0.0),
        };
        stretched(vec![
            row.into(),
            Padding::new(insets, aligned(footer)).into(),
        ])
    }
}

fn stretched(lines: Vec<Widget>) -> Widget {
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(6.0)
        .into()
}

impl From<Message> for Widget {
    fn from(value: Message) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
