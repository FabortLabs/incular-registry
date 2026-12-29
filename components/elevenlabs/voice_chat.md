# Voice chat

A conversation with an agent, spoken or typed.

```sh
cargo incular add elevenlabs/voice_chat
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/conversation_bar, elevenlabs/copy_text, elevenlabs/message, elevenlabs/orb, elevenlabs/phone, elevenlabs/voice_call, input, marks, promptkit/chat_container, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        message::Sender, voice_chat::{Said, VoiceChat},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const ANSWERS: [&str; 3] = [
    "I found it. Your order left this morning and arrives on Thursday.",
    "Yes, you can still change the address. Which one should it go to?",
    "Done. You will get an email in a minute.",
];

fn said(sender: Sender, text: &str) -> Said {
    Said {
        sender,
        text: text.into(),
    }
}

fn example(bar: bool, start: &[(Sender, &'static str)]) -> Widget {
    let start: Vec<_> = start.iter().map(|(who, text)| said(*who, text)).collect();
    Widget::with_mounted_value(
        move || {
            let call = Signal::new(if bar { Call::Connected } else { Call::Ended });
            let muted = (
                Signal::new(false),
                Signal::new(vec![0.3, 0.6, 0.4, 0.8, 0.5]),
            );
            let thinking = Signal::new(false);
            (
                Signal::new(start.clone()),
                call,
                Signal::new(0.3),
                muted,
                thinking,
            )
        },
        move |(messages, call, level, (muted, levels), thinking), _| {
            let (list, act, think) = (messages.clone(), call.clone(), thinking.clone());
            let chat = VoiceChat::new(
                "Customer care",
                messages.clone(),
                call.clone(),
                level.clone(),
                move |action| match action {
                    BarAction::Start => {
                        act.set(Call::Connected);
                    }
                    BarAction::End => {
                        act.set(Call::Ended);
                    }
                    BarAction::Send(text) => {
                        list.update(|list| list.push(said(Sender::User, &text)));
                        think.set(true);
                    }
                },
            );
            let chat = if bar {
                chat.bar(muted.clone(), levels.clone())
            } else {
                chat
            };
            let (list, think) = (messages.clone(), thinking.clone());
            let answer = move || {
                think.set(false);
                let text = ANSWERS[list.get_untracked().len() / 2 % ANSWERS.len()];
                list.update(|list| list.push(said(Sender::Assistant, text)));
            };
            let chat = every(Duration::from_millis(900), thinking.clone(), answer, chat);
            SizedBox::new()
                .width(440.0)
                .height(430.0)
                .child(chat)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(
        false,
        &[
            (Sender::User, "Where is my order?"),
            (Sender::Assistant, "Let me look. Is it the one from Monday?"),
            (Sender::User, "Yes, the lamp"),
            (Sender::Assistant, ANSWERS[0]),
        ],
    )
}
```

## Examples

### Empty

```rust
use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        message::Sender, voice_chat::{Said, VoiceChat},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const ANSWERS: [&str; 3] = [
    "I found it. Your order left this morning and arrives on Thursday.",
    "Yes, you can still change the address. Which one should it go to?",
    "Done. You will get an email in a minute.",
];

fn said(sender: Sender, text: &str) -> Said {
    Said {
        sender,
        text: text.into(),
    }
}

fn example(bar: bool, start: &[(Sender, &'static str)]) -> Widget {
    let start: Vec<_> = start.iter().map(|(who, text)| said(*who, text)).collect();
    Widget::with_mounted_value(
        move || {
            let call = Signal::new(if bar { Call::Connected } else { Call::Ended });
            let muted = (
                Signal::new(false),
                Signal::new(vec![0.3, 0.6, 0.4, 0.8, 0.5]),
            );
            let thinking = Signal::new(false);
            (
                Signal::new(start.clone()),
                call,
                Signal::new(0.3),
                muted,
                thinking,
            )
        },
        move |(messages, call, level, (muted, levels), thinking), _| {
            let (list, act, think) = (messages.clone(), call.clone(), thinking.clone());
            let chat = VoiceChat::new(
                "Customer care",
                messages.clone(),
                call.clone(),
                level.clone(),
                move |action| match action {
                    BarAction::Start => {
                        act.set(Call::Connected);
                    }
                    BarAction::End => {
                        act.set(Call::Ended);
                    }
                    BarAction::Send(text) => {
                        list.update(|list| list.push(said(Sender::User, &text)));
                        think.set(true);
                    }
                },
            );
            let chat = if bar {
                chat.bar(muted.clone(), levels.clone())
            } else {
                chat
            };
            let (list, think) = (messages.clone(), thinking.clone());
            let answer = move || {
                think.set(false);
                let text = ANSWERS[list.get_untracked().len() / 2 % ANSWERS.len()];
                list.update(|list| list.push(said(Sender::Assistant, text)));
            };
            let chat = every(Duration::from_millis(900), thinking.clone(), answer, chat);
            SizedBox::new()
                .width(440.0)
                .height(430.0)
                .child(chat)
                .into()
        },
    )
}

pub fn empty() -> Widget {
    example(false, &[])
}
```

### With a call bar

```rust
use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        message::Sender, voice_chat::{Said, VoiceChat},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const ANSWERS: [&str; 3] = [
    "I found it. Your order left this morning and arrives on Thursday.",
    "Yes, you can still change the address. Which one should it go to?",
    "Done. You will get an email in a minute.",
];

fn said(sender: Sender, text: &str) -> Said {
    Said {
        sender,
        text: text.into(),
    }
}

fn example(bar: bool, start: &[(Sender, &'static str)]) -> Widget {
    let start: Vec<_> = start.iter().map(|(who, text)| said(*who, text)).collect();
    Widget::with_mounted_value(
        move || {
            let call = Signal::new(if bar { Call::Connected } else { Call::Ended });
            let muted = (
                Signal::new(false),
                Signal::new(vec![0.3, 0.6, 0.4, 0.8, 0.5]),
            );
            let thinking = Signal::new(false);
            (
                Signal::new(start.clone()),
                call,
                Signal::new(0.3),
                muted,
                thinking,
            )
        },
        move |(messages, call, level, (muted, levels), thinking), _| {
            let (list, act, think) = (messages.clone(), call.clone(), thinking.clone());
            let chat = VoiceChat::new(
                "Customer care",
                messages.clone(),
                call.clone(),
                level.clone(),
                move |action| match action {
                    BarAction::Start => {
                        act.set(Call::Connected);
                    }
                    BarAction::End => {
                        act.set(Call::Ended);
                    }
                    BarAction::Send(text) => {
                        list.update(|list| list.push(said(Sender::User, &text)));
                        think.set(true);
                    }
                },
            );
            let chat = if bar {
                chat.bar(muted.clone(), levels.clone())
            } else {
                chat
            };
            let (list, think) = (messages.clone(), thinking.clone());
            let answer = move || {
                think.set(false);
                let text = ANSWERS[list.get_untracked().len() / 2 % ANSWERS.len()];
                list.update(|list| list.push(said(Sender::Assistant, text)));
            };
            let chat = every(Duration::from_millis(900), thinking.clone(), answer, chat);
            SizedBox::new()
                .width(440.0)
                .height(430.0)
                .child(chat)
                .into()
        },
    )
}

pub fn with_bar() -> Widget {
    example(
        true,
        &[
            (
                Sender::Assistant,
                "Hi, this is customer care. How can I help?",
            ),
            (Sender::User, "Can I still change the address?"),
        ],
    )
}
```

## ui/elevenlabs/voice_chat.rs

```rust
//! A conversation with an agent, spoken or typed.

use super::{
    super::{
        button::{Button, ButtonVariant},
        input::Input,
        marks::{Mark, mark},
        promptkit::chat_container::ChatContainer,
        theme::Theme,
    },
    conversation_bar::{BarAction, Call, ConversationBar},
    copy_text::copy_text,
    message::{Message, Sender},
    orb::Orb,
    phone::phone,
    voice_call::status,
};
use incular::prelude::*;
use std::rc::Rc;

/// Something that was said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub sender: Sender,
    pub text: String,
}

/// The messages, how far the call is and how loud the agent is are signals
/// you own. Fills its parent, which must bound it.
#[derive(Clone)]
pub struct VoiceChat {
    name: String,
    messages: Signal<Vec<Said>>,
    call: Signal<Call>,
    level: Signal<f32>,
    /// Whether it is muted, and the loudnesses, for the bar.
    bar: Option<(Signal<bool>, Signal<Vec<f32>>)>,
    error: Option<String>,
    on_action: Rc<dyn Fn(BarAction)>,
}

impl VoiceChat {
    /// `name` is who is spoken to. `on_action` is told what to do.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        messages: Signal<Vec<Said>>,
        call: Signal<Call>,
        level: Signal<f32>,
        on_action: impl Fn(BarAction) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            messages,
            call,
            level,
            bar: None,
            error: None,
            on_action: Rc::new(on_action),
        }
    }

    /// Has a [`ConversationBar`] in place of the name and the field.
    #[must_use]
    pub fn bar(mut self, muted: Signal<bool>, levels: Signal<Vec<f32>>) -> Self {
        self.bar = Some((muted, levels));
        self
    }

    /// Why the call failed.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    fn orb(&self, size: f32) -> Widget {
        let orb = Orb::new(self.name.clone(), self.level.clone());
        SizedBox::new().width(size).height(size).child(orb).into()
    }

    fn head(&self, theme: &Theme) -> Widget {
        let name = Text::new(self.name.clone()).style(Theme::label(theme.foreground));
        let ended = "Call or type to begin";
        let how = status(self.call.get(), ended, self.error.as_deref(), theme);
        let words = Column::new([Widget::from(name), how])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let head = Row::new([self.orb(40.0), Expanded::new(words).into()]).spacing(14.0);
        Padding::new(EdgeInsets::all(16.0), head).into()
    }

    fn empty(&self, theme: &Theme) -> Widget {
        let (title, about) = match self.call.get() {
            Call::Ended => ("Start a conversation", "Type a message or call to talk"),
            Call::Connecting => ("Starting the conversation", "One moment"),
            Call::Connected => ("Start talking or type", "Ready when you are"),
        };
        let title = Text::new(title).style(Theme::label(theme.foreground));
        let about = Text::new(about).style(Theme::text(theme.muted_foreground));
        let words = Column::new([Widget::from(title), about.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let all = Column::new([self.orb(48.0), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        Center::new(all).into()
    }

    fn messages(&self, theme: &Theme) -> Widget {
        let messages = self.messages.get();
        if messages.is_empty() {
            return self.empty(theme);
        }
        let messages = messages.into_iter().map(|said| {
            let agent = said.sender == Sender::Assistant;
            let name = if agent { &self.name } else { "You" };
            let message = Message::new(said.sender, name, said.text.clone());
            if !agent {
                return message.into();
            }
            // Under the words, not under the picture beside them.
            let copy = Padding::new(EdgeInsets::only(36.0, 0.0, 0.0, 0.0), copy_text(said.text));
            Column::new([Widget::from(message), copy.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0)
                .into()
        });
        let messages: Vec<Widget> = messages.collect();
        ChatContainer::new("Conversation", messages).into()
    }

    fn foot(&self, words: &TextEditingController) -> Widget {
        let call = self.call.get();
        let send = {
            let (tell, words) = (self.on_action.clone(), words.clone());
            move || {
                let text = words.text().trim().to_owned();
                if !text.is_empty() {
                    words.clear();
                    tell(BarAction::Send(text));
                }
            }
        };
        let ready = call != Call::Connecting;
        let submit = send.clone();
        let field = Input::new("Message", words.clone())
            .placeholder("Type a message")
            .enabled(ready)
            .on_submit(move |_| submit());
        let send = Button::icon("Send", |color| mark(Mark::ArrowUp, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .enabled(ready && !words.text().trim().is_empty())
            .on_press(send);
        let on = call == Call::Connected;
        let label = if on { "End call" } else { "Start call" };
        let tell = self.on_action.clone();
        let phone = Button::icon(label, move |color| phone(16.0, color, on))
            .variant(if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .enabled(ready)
            .on_press(move || {
                tell(if on { BarAction::End } else { BarAction::Start });
            });
        let foot = Row::new([
            Widget::from(Expanded::new(field)),
            send.into(),
            phone.into(),
        ])
        .spacing(6.0);
        Padding::new(EdgeInsets::all(12.0), foot).into()
    }

    fn build(&self, words: &TextEditingController, theme: &Theme) -> Widget {
        let line = || Widget::from(Container::new().height(1.0).color(theme.border));
        let messages = Expanded::new(self.messages(theme));
        let parts = if let Some((muted, levels)) = &self.bar {
            let (call, tell) = (self.call.clone(), self.on_action.clone());
            let bar = ConversationBar::new(
                self.name.clone(),
                call,
                muted.clone(),
                levels.clone(),
                move |action| tell(action),
            );
            let bar = Padding::new(EdgeInsets::all(12.0), bar);
            vec![Widget::from(messages), bar.into()]
        } else {
            vec![
                self.head(theme),
                line(),
                messages.into(),
                line(),
                self.foot(words),
            ]
        };
        let all = Column::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(all)
            .into()
    }
}

impl From<VoiceChat> for Widget {
    fn from(value: VoiceChat) -> Self {
        Self::with_mounted_value_and_deactivate(
            TextEditingController::new,
            move |words, context| value.build(words, &Theme::of(context)),
            |_| {},
        )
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
