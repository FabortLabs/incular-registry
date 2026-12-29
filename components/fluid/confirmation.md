# Confirmation

A question before something runs, which gives way to its answer.

```sh
cargo incular add fluid/confirmation
```

- Works with incular 0.1.6
- Also adds: button, icon, marks, theme

## Usage

```rust
use crate::ui::fluid::confirmation::{Confirmation, Verdict};
use incular::prelude::*;

pub fn preview() -> Widget {
    Confirmation::new("Run the build?", Signal::new(Verdict::Asked))
        .detail("cargo build --release, in this folder")
        .into()
}
```

## Examples

### Answered

```rust
use crate::ui::fluid::confirmation::{Confirmation, Verdict};
use incular::prelude::*;

pub fn answered() -> Widget {
    Confirmation::new("Send the invoice?", Signal::new(Verdict::Approved))
        .detail("To Ines Marsh, for €48")
        .words(["Send", "Not now", "Sent", "Not sent"])
        .into()
}
```

## ui/fluid/confirmation.rs

```rust
//! A question before something runs, which gives way to its answer.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// What was said to a [`Confirmation`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Verdict {
    #[default]
    Asked,
    Approved,
    Denied,
}

/// The answer is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct Confirmation {
    question: String,
    detail: Option<String>,
    verdict: Signal<Verdict>,
    words: [String; 4],
    on_answer: Option<Rc<dyn Fn(bool)>>,
}

impl Confirmation {
    /// Ask so that yes and no answer it, as in `Run the build?`.
    #[must_use]
    pub fn new(question: impl Into<String>, verdict: Signal<Verdict>) -> Self {
        Self {
            question: question.into(),
            detail: None,
            verdict,
            words: ["Approve", "Deny", "Approved", "Denied"].map(String::from),
            on_answer: None,
        }
    }

    /// What it will do, or why it is asked.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// What the two buttons say, and the two answers.
    #[must_use]
    pub fn words(mut self, words: [&str; 4]) -> Self {
        self.words = words.map(String::from);
        self
    }

    /// Called with whether it was approved.
    #[must_use]
    pub fn on_answer(mut self, callback: impl Fn(bool) + 'static) -> Self {
        self.on_answer = Some(Rc::new(callback));
        self
    }

    fn button(&self, yes: bool) -> Widget {
        let (verdict, tell) = (self.verdict.clone(), self.on_answer.clone());
        let (word, variant, answer) = if yes {
            (&self.words[0], ButtonVariant::Primary, Verdict::Approved)
        } else {
            (&self.words[1], ButtonVariant::Ghost, Verdict::Denied)
        };
        Button::new(word.clone())
            .variant(variant)
            .on_press(move || {
                verdict.set(answer);
                if let Some(tell) = &tell {
                    tell(yes);
                }
            })
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut words =
            vec![Text::new(self.question.clone()).style(Theme::label(theme.foreground))];
        words.extend(
            self.detail
                .clone()
                .map(|detail| Text::new(detail).style(Theme::text(theme.muted_foreground))),
        );
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let color = theme.foreground;
        let answer = |glyph: Glyph, word: &str| {
            let word = Text::new(word.to_string()).style(Theme::label(color));
            let answer = Row::new([icon(glyph, 14.0, color), word.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            let answer = Semantics::new(answer).live_region(true);
            Padding::new(EdgeInsets::only(0.0, 0.0, 8.0, 0.0), answer).into()
        };
        let right: Widget = match self.verdict.get() {
            Verdict::Asked => Row::new([self.button(false), self.button(true)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0)
                .into(),
            Verdict::Approved => answer(Glyph::Check, &self.words[2]),
            Verdict::Denied => answer(Glyph::Close, &self.words[3]),
        };
        // As high as the buttons, so that the answer moves nothing.
        let row = Row::new([
            mark(Mark::Info, 18.0, theme.muted_foreground),
            Expanded::new(words).into(),
            SizedBox::new()
                .height(36.0)
                .child(Align::new(Alignment::CENTER_RIGHT, right).width_factor(1.0))
                .into(),
        ])
        .spacing(12.0);
        let banner = Container::new()
            .padding(EdgeInsets::only(16.0, 10.0, 10.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(row);
        Semantics::new(banner)
            .label(self.question.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<Confirmation> for Widget {
    fn from(value: Confirmation) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
