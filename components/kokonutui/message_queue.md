# Message queue

Messages that wait until an agent is done with the one before.

```sh
cargo incular add kokonutui/message_queue
```

- Works with incular 0.1.6
- Also adds: button, icon, input, marks, theme

## Usage

```rust
use crate::ui::kokonutui::message_queue::MessageQueue;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let waiting = ["Use the new icons too", "Then write a changelog"];
            let waiting = (0..).zip(waiting.map(str::to_owned));
            (Signal::new(waiting.collect()), Signal::new(true))
        },
        |(waiting, busy), _| {
            let stop = busy.clone();
            let queue = MessageQueue::new(waiting.clone(), busy.get(), move || {
                stop.set(false);
            });
            SizedBox::new().width(400.0).child(queue).into()
        },
    )
}
```

## ui/kokonutui/message_queue.rs

```rust
//! Messages that wait until an agent is done with the one before.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    marks::{Mark, mark},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// The number tells a message from the others.
pub type Waiting = Vec<(u32, String)>;

/// Take the first message out of the queue when the agent can go on.
#[derive(Clone)]
pub struct MessageQueue {
    waiting: Signal<Waiting>,
    busy: bool,
    on_stop: Rc<dyn Fn()>,
}

struct Local {
    text: TextEditingController,
    field: FocusNode,
}

impl MessageQueue {
    /// `on_stop` is called when someone does not want to wait.
    #[must_use]
    pub fn new(waiting: Signal<Waiting>, busy: bool, on_stop: impl Fn() + 'static) -> Self {
        Self {
            waiting,
            busy,
            on_stop: Rc::new(on_stop),
        }
    }

    fn send(waiting: &Signal<Waiting>, local: &Local) {
        let text = local.text.text().trim().to_owned();
        if !text.is_empty() {
            waiting.update(|all| {
                let last = all.iter().map(|(id, _)| *id).max();
                all.push((last.map_or(0, |id| id.wrapping_add(1)), text));
            });
            local.text.clear();
        }
    }

    fn message(
        &self,
        index: usize,
        id: u32,
        text: &str,
        local: &Rc<Local>,
        theme: &Theme,
    ) -> Widget {
        let number = Text::new((index + 1).to_string()).style(Theme::small(theme.muted_foreground));
        let words = Text::new(text)
            .style(Theme::text(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let button = |label: &str, look: fn(Color) -> Widget| {
            Button::icon(format!("{label} {text}"), look).variant(ButtonVariant::Ghost)
        };
        let (up, out, edit) = (
            self.waiting.clone(),
            self.waiting.clone(),
            self.waiting.clone(),
        );
        let (own, written) = (local.clone(), text.to_owned());
        let first = button("Send first:", |color| mark(Mark::ArrowUp, 15.0, color))
            .enabled(index > 0)
            .on_press(move || {
                up.update(|all| {
                    if let Some(at) = all.iter().position(|(other, _)| *other == id) {
                        let message = all.remove(at);
                        all.insert(0, message);
                    }
                });
            });
        let edit = button("Edit", |color| mark(Mark::Pencil, 15.0, color)).on_press(move || {
            edit.update(|all| all.retain(|(other, _)| *other != id));
            own.text.set_text(written.clone());
            own.field.request_focus();
        });
        let out = button("Remove", |color| icon(Glyph::Close, 14.0, color))
            .on_press(move || out.update(|all| all.retain(|(other, _)| *other != id)));
        let number = SizedBox::new().width(16.0).child(number);
        let line = Row::new([
            Widget::from(number),
            Expanded::new(words).into(),
            first.into(),
            edit.into(),
            out.into(),
        ])
        .spacing(4.0);
        KeyedSubtree::new(ValueKey::new(id), line).into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let all = self.waiting.get();
        let messages = all.iter().enumerate();
        let messages = messages.map(|(at, (id, text))| self.message(at, *id, text, local, theme));
        let mut parts: Vec<Widget> = Vec::new();
        if !all.is_empty() {
            let title = format!("{} waiting", all.len());
            let title = Text::new(title).style(Theme::small(theme.muted_foreground));
            parts.push(Semantics::new(title).live_region(true).into());
            parts.extend(messages);
        }
        let (submit, send) = (self.waiting.clone(), self.waiting.clone());
        let (own, other) = (local.clone(), local.clone());
        let hint = if self.busy {
            "Add to the queue…"
        } else {
            "Send a message…"
        };
        let field = Input::new("Message", local.text.clone())
            .placeholder(hint)
            .focus_node(local.field.clone())
            .on_submit(move |_| Self::send(&submit, &own));
        let add = Button::icon("Send", |color| mark(Mark::ArrowUp, 16.0, color))
            .on_press(move || Self::send(&send, &other));
        let stop = self.on_stop.clone();
        let stop: Option<Widget> = self.busy.then(|| {
            Button::icon("Stop", |color| mark(Mark::Stop, 16.0, color))
                .variant(ButtonVariant::Outline)
                .on_press(move || stop())
                .into()
        });
        let field = [Expanded::new(field).into(), add.into()];
        parts.push(Row::new(field.into_iter().chain(stop)).spacing(8.0).into());
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts)
            .into()
    }
}

impl From<MessageQueue> for Widget {
    fn from(value: MessageQueue) -> Self {
        let local = || {
            Rc::new(Local {
                text: TextEditingController::new(),
                field: FocusNode::new(),
            })
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
