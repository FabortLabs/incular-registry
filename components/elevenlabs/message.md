# Message

One message in a chat, on the side of whoever sent it.

```sh
cargo incular add elevenlabs/message
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::elevenlabs::message::{Message, Sender};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Message::new(Sender::User, "You", "What is on my calendar today?"),
        Message::new(
            Sender::Assistant,
            "AI",
            "Two meetings: the design review at ten, and lunch with Grace at noon.",
        ),
        Message::new(Sender::User, "You", "Move lunch to one, please."),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
```

## Examples

### Flat

For long answers: no bubble, only the text.

```rust
use crate::ui::elevenlabs::message::{Message, Sender};
use incular::prelude::*;

pub fn flat() -> Widget {
    Message::new(Sender::Assistant, "AI", "Lunch is at one now.")
        .flat()
        .into()
}
```

## ui/elevenlabs/message.rs

```rust
//! One message in a chat, on the side of whoever sent it.

use super::super::theme::Theme;
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sender {
    User,
    Assistant,
}

#[derive(Clone)]
pub struct Message {
    sender: Sender,
    name: String,
    content: Content,
    flat: bool,
}

#[derive(Clone)]
enum Content {
    Text(String),
    Widget(Widget),
}

impl Message {
    /// `name` is whose message it is, and gives the avatar its letters.
    #[must_use]
    pub fn new(sender: Sender, name: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            sender,
            name: name.into(),
            content: Content::Text(text.into()),
            flat: false,
        }
    }

    /// A message with more than text in it.
    #[must_use]
    pub fn rich(sender: Sender, name: impl Into<String>, content: impl Into<Widget>) -> Self {
        Self {
            sender,
            name: name.into(),
            content: Content::Widget(content.into()),
            flat: false,
        }
    }

    /// Leaves out the bubble around the assistant, for long answers.
    #[must_use]
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let user = self.sender == Sender::User;
        let (fill, text) = match (user, self.flat) {
            (true, false) => (theme.primary, theme.primary_foreground),
            (true, true) | (false, false) => (theme.secondary, theme.secondary_foreground),
            (false, true) => (Color::TRANSPARENT, theme.foreground),
        };
        let content = match &self.content {
            Content::Text(body) => Text::new(body.clone()).style(Theme::text(text)).into(),
            Content::Widget(widget) => widget.clone(),
        };
        let bubble = Container::new()
            .padding(EdgeInsets::symmetric(16.0, 12.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius + 2.0)),
            )
            .child(content);
        let letters: String = self.name.chars().take(2).collect();
        let avatar = Container::new()
            .width(32.0)
            .height(32.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(
                Text::new(letters)
                    .style(Theme::small(theme.foreground))
                    .max_lines(Some(1)),
            );
        // The space in front keeps a long message off the other side.
        let mut parts: [Widget; 3] = [
            SizedBox::new().width(40.0).into(),
            Flexible::new(bubble).into(),
            ExcludeSemantics::new(avatar).into(),
        ];
        if !user {
            parts.reverse();
        }
        let row = Row::new(parts)
            .main_axis_alignment(if user {
                MainAxisAlignment::End
            } else {
                MainAxisAlignment::Start
            })
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(8.0);
        Semantics::new(row)
            .container(true)
            .role(SemanticRole::Group)
            .label(self.name.clone())
            .into()
    }
}

impl From<Message> for Widget {
    fn from(value: Message) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
