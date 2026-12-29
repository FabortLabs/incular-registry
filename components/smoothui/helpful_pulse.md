# Helpful pulse

Asks whether something helped, and then why.

```sh
cargo incular add smoothui/helpful_pulse
```

- Works with incular 0.1.6
- Also adds: bare_input, icon, marks, pressable, theme

## Usage

```rust
use crate::ui::smoothui::helpful_pulse::HelpfulPulse;
use incular::prelude::*;

pub fn preview() -> Widget {
    HelpfulPulse::new("Was this helpful?", |_| {}).into()
}
```

## ui/smoothui/helpful_pulse.rs

```rust
//! Asks whether something helped, and then why.

use super::super::{
    bare_input::BareInput,
    icon::{Glyph, icon},
    marks::{Mark, mark},
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSwitcher, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// What people answered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Answer {
    Vote(bool),
    /// They took their vote back.
    Undone,
    Comment {
        helpful: bool,
        text: String,
    },
}

#[derive(Clone)]
pub struct HelpfulPulse {
    question: String,
    on_answer: Rc<dyn Fn(Answer)>,
}

struct Local {
    vote: Signal<Option<bool>>,
    sent: Signal<bool>,
    words: TextEditingController,
}

impl HelpfulPulse {
    /// `question` is such as `Was this helpful?`.
    #[must_use]
    pub fn new(question: impl Into<String>, on_answer: impl Fn(Answer) + 'static) -> Self {
        Self {
            question: question.into(),
            on_answer: Rc::new(on_answer),
        }
    }

    fn vote(&self, local: &Local, helpful: bool) -> Widget {
        let (label, sign) = thumb(helpful);
        let (vote, tell) = (local.vote.clone(), self.on_answer.clone());
        round(label, sign, false, move || {
            vote.set(Some(helpful));
            tell(Answer::Vote(helpful));
        })
        .into()
    }

    fn undo(&self, local: &Local) -> Rc<dyn Fn()> {
        let (vote, sent) = (local.vote.clone(), local.sent.clone());
        let (words, tell) = (local.words.clone(), self.on_answer.clone());
        Rc::new(move || {
            vote.set(None);
            sent.set(false);
            words.clear();
            tell(Answer::Undone);
        })
    }

    fn comment(&self, local: &Local, helpful: bool, theme: &Theme) -> Widget {
        let undo = self.undo(local);
        let (_, sign) = thumb(helpful);
        let back = round("Change the vote", sign, true, move || undo());
        let (words, sent, tell) = (
            local.words.clone(),
            local.sent.clone(),
            self.on_answer.clone(),
        );
        let send: Rc<dyn Fn()> = Rc::new(move || {
            let text = words.text().trim().to_string();
            if !text.is_empty() {
                sent.set(true);
                tell(Answer::Comment { helpful, text });
            }
        });
        let hint = if helpful {
            "What worked well?"
        } else {
            "What could be better?"
        };
        let enter = send.clone();
        let field = BareInput::new("Comment", local.words.clone(), |_, field, _| field)
            .placeholder(hint)
            .style(Theme::text(theme.foreground))
            .on_submit(move |_| enter());
        let ready = !local.words.text().trim().is_empty();
        let send = round("Send the comment", Mark::ArrowUp, true, move || send()).enabled(ready);
        Row::new([back.into(), Expanded::new(field).into(), Widget::from(send)])
            .spacing(6.0)
            .into()
    }

    fn done(&self, local: &Local) -> Widget {
        let undo = self.undo(local);
        let tick = Container::new()
            .width(28.0)
            .height(28.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x15_80_3d))
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(icon(Glyph::Check, 16.0, Color::WHITE));
        let undo = Pressable::new("Undo", |theme, state| {
            let color = if state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let text = Text::new("Undo").style(Theme::label(color));
            Padding::new(EdgeInsets::symmetric(12.0, 8.0), text).into()
        })
        .radius(18.0)
        .on_press(move || undo());
        Row::new([Widget::from(tick), undo.into()])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let (vote, sent) = (local.vote.get(), local.sent.get());
        let (step, inside, width) = match vote {
            None => {
                let line = Container::new().width(1.0).height(16.0).color(theme.border);
                let row = Row::new([self.vote(local, true), line.into(), self.vote(local, false)])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(4.0);
                (0, Widget::from(row), None)
            }
            Some(_) if sent => (2, self.done(local), None),
            Some(helpful) => (1, self.comment(local, helpful, theme), Some(320.0)),
        };
        let mut pill = Container::new()
            .padding(EdgeInsets::all(3.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(inside);
        if let Some(width) = width {
            pill = pill.width(width);
        }
        let pill = KeyedSubtree::new(ValueKey::new(step), pill);
        let pill = AnimatedSwitcher::new(Duration::from_millis(180), Some(pill.into()));
        let say = if sent {
            "Thanks for your feedback"
        } else {
            &self.question
        };
        let say = Text::new(say).style(Theme::label(theme.foreground));
        let say = Semantics::new(say).live_region(true);
        Column::new([
            Widget::from(say),
            SizedBox::new()
                .height(48.0)
                .child(Center::new(pill).width_factor(1.0))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
    }
}

const fn thumb(helpful: bool) -> (&'static str, Mark) {
    if helpful {
        ("Helpful", Mark::ThumbUp)
    } else {
        ("Not helpful", Mark::ThumbDown)
    }
}

fn round(label: &str, sign: Mark, filled: bool, press: impl Fn() + 'static) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let (back, ink) = if filled && state.enabled {
            (theme.primary, theme.primary_foreground)
        } else if state.hovered && state.enabled {
            (theme.accent, theme.accent_foreground)
        } else {
            (Color::TRANSPARENT, theme.muted_foreground)
        };
        Container::new()
            .width(40.0)
            .height(40.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(20.0)),
            )
            .child(mark(sign, 17.0, ink))
            .into()
    })
    .radius(20.0)
    .on_press(press)
}

impl From<HelpfulPulse> for Widget {
    fn from(value: HelpfulPulse) -> Self {
        Self::with_mounted_value(
            || Local {
                vote: Signal::new(None),
                sent: Signal::new(false),
                words: TextEditingController::new(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
