# Message draft

A message that waits for a yes before it goes out.

```sh
cargo incular add toolui/message_draft
```

- Works with incular 0.1.6
- Also adds: button, separator, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::message_draft::{DraftState, MessageDraft};
use incular::prelude::*;

pub fn preview() -> Widget {
    let draft = MessageDraft::new(
        ["Ada", "Grace"],
        "Meeting on Thursday",
        "Hello both,\n\nCould we move our meeting to three o'clock?",
        Signal::new(DraftState::Waiting),
    )
    .on_send(|| {});
    SizedBox::new().width(400.0).child(draft).into()
}
```

## ui/toolui/message_draft.rs

```rust
//! A message that waits for a yes before it goes out.

use super::{
    super::{
        button::{Button, ButtonVariant},
        separator::Separator,
        theme::Theme,
    },
    panel::{actions, panel, receipt, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DraftState {
    #[default]
    Waiting,
    Sent,
    Discarded,
}

/// The state is a signal you own. Sending is up to `on_send`.
#[derive(Clone)]
pub struct MessageDraft {
    subject: String,
    body: String,
    to: Rc<[String]>,
    state: Signal<DraftState>,
    on_send: Option<Rc<dyn Fn()>>,
}

impl MessageDraft {
    #[must_use]
    pub fn new<S: Into<String>>(
        to: impl IntoIterator<Item = S>,
        subject: impl Into<String>,
        body: impl Into<String>,
        state: Signal<DraftState>,
    ) -> Self {
        Self {
            subject: subject.into(),
            body: body.into(),
            to: to.into_iter().map(Into::into).collect(),
            state,
            on_send: None,
        }
    }

    #[must_use]
    pub fn on_send(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_send = Some(Rc::new(callback));
        self
    }

    fn recipients(&self) -> String {
        /// More names than this are counted.
        const NAMED: usize = 3;
        let named = self.to.iter().take(NAMED).map(String::as_str);
        let names = named.collect::<Vec<_>>().join(", ");
        match self.to.len().checked_sub(NAMED) {
            None | Some(0) => names,
            Some(more) => format!("{names} and {more} more"),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let detail = format!("{} to {}", self.subject, self.recipients());
        match self.state.get() {
            DraftState::Waiting => {}
            DraftState::Sent => return receipt(theme, true, "Sent", &detail),
            DraftState::Discarded => return receipt(theme, false, "Discarded", &detail),
        }
        let (send, discard) = (self.state.clone(), self.state.clone());
        let on_send = self.on_send.clone();
        let to = Row::new([
            Widget::from(Text::new("To").style(Theme::label(theme.muted_foreground))),
            Expanded::new(Text::new(self.recipients()).style(Theme::text(theme.card_foreground)))
                .into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0);
        let parts = [
            to.into(),
            Text::new(self.subject.clone())
                .style(Theme::title(theme.card_foreground))
                .into(),
            Separator::horizontal().into(),
            Text::new(self.body.clone())
                .style(Theme::text(theme.card_foreground))
                .into(),
            actions([
                Button::new("Discard")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        discard.set(DraftState::Discarded);
                    })
                    .into(),
                Button::new("Send")
                    .on_press(move || {
                        send.set(DraftState::Sent);
                        if let Some(on_send) = &on_send {
                            on_send();
                        }
                    })
                    .into(),
            ]),
        ];
        panel(
            theme,
            &format!("Draft: {}", self.subject),
            stack(parts, 16.0),
        )
    }
}

impl From<MessageDraft> for Widget {
    fn from(value: MessageDraft) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
