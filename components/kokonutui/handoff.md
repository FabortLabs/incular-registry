# Handoff

Hands a chat over to a person: a place in the line, and then who joined.

```sh
cargo incular add kokonutui/handoff
```

- Works with incular 0.1.6
- Also adds: avatar, button, card, marks, spinner, theme

## Usage

```rust
use crate::ui::{
    kokonutui::handoff::{Handoff, HandoffState},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const PEOPLE: [&str; 3] = ["Nora Lind", "Theo Marsh", "Ama Boateng"];

fn handoff(state: HandoffState) -> Handoff {
    Handoff::new("Billing team", PEOPLE, state).shared([
        "Two charges of $24.00 on 3 November",
        "One of them is to be paid back",
    ])
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(3_u16), Signal::new(true)),
        |(place, waiting), _| {
            // Stands in for the line moving on.
            let (next, stop, stay) = (place.clone(), waiting.clone(), waiting.clone());
            let tick = move || {
                next.update(|place| *place -= 1);
                if next.get_untracked() == 0 {
                    stop.set(false);
                }
            };
            let state = match place.get() {
                0 => HandoffState::Joined("Nora Lind".to_owned()),
                place => HandoffState::Waiting(place),
            };
            let card = handoff(state).on_stay(move || {
                stay.set(false);
            });
            let card = SizedBox::new().width(360.0).child(card);
            every(Duration::from_secs(3), waiting.clone(), tick, card)
        },
    )
}
```

## Examples

### Someone joined

```rust
use crate::ui::kokonutui::handoff::{Handoff, HandoffState};
use incular::prelude::*;

const PEOPLE: [&str; 3] = ["Nora Lind", "Theo Marsh", "Ama Boateng"];

fn handoff(state: HandoffState) -> Handoff {
    Handoff::new("Billing team", PEOPLE, state).shared([
        "Two charges of $24.00 on 3 November",
        "One of them is to be paid back",
    ])
}

pub fn joined() -> Widget {
    let card = handoff(HandoffState::Joined("Nora Lind".to_owned()));
    SizedBox::new().width(360.0).child(card).into()
}
```

## ui/kokonutui/handoff.rs

```rust
//! Hands a chat over to a person: a place in the line, and then who joined.

use super::super::{
    avatar::{Avatar, AvatarStack},
    button::{Button, ButtonSize, ButtonVariant},
    card::Card,
    marks::{Mark, mark},
    spinner::Spinner,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// How far the handover is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HandoffState {
    /// With the place in the line, from 1.
    Waiting(u16),
    /// Someone with this name is there.
    Joined(String),
}

#[derive(Clone)]
pub struct Handoff {
    team: String,
    people: Vec<String>,
    shared: Vec<String>,
    state: HandoffState,
    on_stay: Option<Rc<dyn Fn()>>,
}

/// "Next in line", "2nd in line" and so on.
#[must_use]
pub fn place(number: u16) -> String {
    let ending = match (number % 100, number % 10) {
        (..=1, _) if number <= 1 => return "Next in line".to_owned(),
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{number}{ending} in line")
}

impl Handoff {
    /// `people` are the names of those who can pick it up.
    #[must_use]
    pub fn new(
        team: impl Into<String>,
        people: impl IntoIterator<Item = impl Into<String>>,
        state: HandoffState,
    ) -> Self {
        Self {
            team: team.into(),
            people: people.into_iter().map(Into::into).collect(),
            shared: Vec::new(),
            state,
            on_stay: None,
        }
    }

    /// What the person is told, so that nobody has to ask it again.
    #[must_use]
    pub fn shared(mut self, shared: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.shared = shared.into_iter().map(Into::into).collect();
        self
    }

    /// Adds a button to stay with the assistant, while waiting.
    #[must_use]
    pub fn on_stay(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_stay = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (faces, title, about): (Widget, _, _) = match &self.state {
            HandoffState::Waiting(number) => {
                let faces = self.people.iter().map(|name| Avatar::new(name.clone()));
                let faces = AvatarStack::new(faces).size(32.0);
                (faces.into(), self.team.clone(), place(*number))
            }
            HandoffState::Joined(name) => {
                let face = Avatar::new(name.clone()).size(32.0);
                let about = format!("{} · joined the chat", self.team);
                (face.into(), name.clone(), about)
            }
        };
        let waits = matches!(self.state, HandoffState::Waiting(_));
        let words = Column::new([
            Text::new(title).style(Theme::label(theme.card_foreground)),
            Text::new(about).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let words = Semantics::new(words).live_region(true);
        let sign: Widget = if waits {
            Spinner::new("Waiting").size(16.0).into()
        } else {
            mark(Mark::Done, 18.0, theme.primary)
        };
        let head = Row::new([faces, Expanded::new(words).into(), sign]).spacing(12.0);
        let mut content: Vec<Widget> = vec![head.into()];
        if !self.shared.is_empty() {
            let title = Text::new(if waits { "They will know" } else { "They know" });
            let title = title.style(Theme::small(theme.muted_foreground));
            let facts = self.shared.iter().map(|fact| {
                let sign = mark(Mark::Done, 14.0, theme.muted_foreground);
                let fact = Text::new(fact.clone()).style(Theme::text(theme.card_foreground));
                Row::new([sign, Expanded::new(fact).into()])
                    .spacing(8.0)
                    .into()
            });
            let facts = Column::new(std::iter::once(Widget::from(title)).chain(facts))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0);
            let facts = Container::new()
                .padding(EdgeInsets::all(12.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(facts);
            content.push(facts.into());
        }
        if let Some(stay) = self.on_stay.clone().filter(|_| waits) {
            let button = Button::new("Stay with the assistant")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || stay());
            content.push(button.into());
        }
        let content = Column::new(content)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0);
        Card::new().child(content).into()
    }
}

impl From<Handoff> for Widget {
    fn from(value: Handoff) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
