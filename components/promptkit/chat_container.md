# Chat container

Messages that scroll, and stay at the newest until the user looks back.

```sh
cargo incular add promptkit/chat_container
```

- Works with incular 0.1.6
- Also adds: icon, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::message::{Message, Sender},
    promptkit::chat_container::ChatContainer,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let messages = [
        Message::new(Sender::User, "You", "Which lakes are good for a swim?"),
        Message::new(
            Sender::Assistant,
            "Ada",
            "The two in the hills are clean and warm until late September.",
        ),
        Message::new(Sender::User, "You", "Can I get there by bus?"),
        Message::new(Sender::Assistant, "Ada", "Yes, line 12 stops at both."),
    ];
    SizedBox::new()
        .width(420.0)
        .height(280.0)
        .child(ChatContainer::new("Chat with Ada", messages))
        .into()
}
```

## ui/promptkit/chat_container.rs

```rust
//! Messages that scroll, and stay at the newest until the user looks back.

use super::super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Give it a bounded height.
#[derive(Clone)]
pub struct ChatContainer {
    label: String,
    messages: Vec<Widget>,
    spacing: f32,
}

struct Local {
    scroll: ScrollController,
    /// Whether the newest message is in view, to which it keeps.
    at_end: Rc<Cell<bool>>,
    /// The same, for what is drawn.
    away: Signal<bool>,
}

impl ChatContainer {
    /// `label` is the accessible name of the conversation.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        messages: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            messages: messages.into_iter().map(Into::into).collect(),
            spacing: 16.0,
        }
    }

    /// The space between messages.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        /// How far from the end still counts as being there.
        const NEAR: f32 = 24.0;
        let column = Column::new(self.messages.iter().cloned())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(self.spacing);
        let messages = ScrollArea::new(Padding::new(EdgeInsets::all(16.0), column))
            .controller(local.scroll.clone());

        let (scroll, at_end, away) = (
            local.scroll.clone(),
            local.at_end.clone(),
            local.away.clone(),
        );
        let watched = NotificationListener::new(messages).on_notification(move |event| {
            let end = scroll.max_offset();
            if event.kind == ScrollNotificationType::Metrics {
                // There is more to show, or less room for it.
                if at_end.get() {
                    scroll.jump_to(end);
                }
            } else {
                at_end.set(end - scroll.offset() <= NEAR);
            }
            away.set(!at_end.get());
            false
        });
        let mut layers: Vec<Widget> = vec![watched.into()];
        if local.away.get() {
            let still = context.disable_animations();
            let (scroll, at_end) = (local.scroll.clone(), local.at_end.clone());
            let button = to_end().on_press(move || {
                let end = scroll.max_offset();
                if still {
                    scroll.jump_to(end);
                } else {
                    scroll.animate_to(end, Duration::from_millis(300), Curve::EaseOut);
                }
                at_end.set(true);
            });
            layers.push(
                Positioned::new(Align::new(Alignment::BOTTOM_CENTER, button))
                    .left(0.0)
                    .right(0.0)
                    .bottom(12.0)
                    .into(),
            );
        }
        Semantics::new(Stack::new(layers))
            .role(SemanticRole::Region)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// The round button that goes back to the newest message.
fn to_end() -> Pressable {
    const SIZE: f32 = 36.0;
    Pressable::new("Scroll to the newest", move |theme, state| {
        let fill = if state.hovered {
            theme.accent
        } else {
            theme.background
        };
        Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(SIZE / 2.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(icon(Glyph::ChevronDown, 18.0, theme.foreground))
            .into()
    })
    .radius(SIZE / 2.0)
}

impl From<ChatContainer> for Widget {
    fn from(value: ChatContainer) -> Self {
        Self::with_mounted_value(
            || Local {
                scroll: ScrollController::new(),
                at_end: Rc::new(Cell::new(true)),
                away: Signal::new(false),
            },
            move |local, context| value.build(local, context),
        )
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
