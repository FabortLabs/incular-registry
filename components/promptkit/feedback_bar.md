# Feedback bar

A question under an answer, with a thumb up, a thumb down and a way out.

```sh
cargo incular add promptkit/feedback_bar
```

- Works with incular 0.1.6
- Also adds: button, icon, marks, separator, theme

## Usage

```rust
use crate::ui::promptkit::feedback_bar::FeedbackBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    let shown = Signal::new(true);
    Builder::new(move |_| {
        if !shown.get() {
            return Text::new("Thank you!").into();
        }
        let answered = shown.clone();
        FeedbackBar::new("Was this answer helpful?", move |_feedback| {
            answered.set(false);
        })
        .into()
    })
    .into()
}
```

## ui/promptkit/feedback_bar.rs

```rust
//! A question under an answer, with a thumb up, a thumb down and a way out.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    separator::Separator,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Feedback {
    Helpful,
    NotHelpful,
    /// The user closed the bar.
    Dismissed,
}

#[derive(Clone)]
pub struct FeedbackBar {
    title: String,
    on_answer: Rc<dyn Fn(Feedback)>,
}

impl FeedbackBar {
    /// Take the bar away once it is answered.
    #[must_use]
    pub fn new(title: impl Into<String>, on_answer: impl Fn(Feedback) + 'static) -> Self {
        Self {
            title: title.into(),
            on_answer: Rc::new(on_answer),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let button = |label: &str, answer, icon: fn(Color) -> Widget| {
            let on_answer = self.on_answer.clone();
            Button::icon(label, icon)
                .variant(ButtonVariant::Ghost)
                .on_press(move || on_answer(answer))
        };
        let title = Text::new(self.title.clone()).style(Theme::label(theme.card_foreground));
        let row = Row::new([
            Widget::from(Flexible::new(title)),
            SizedBox::new().width(12.0).into(),
            button("Helpful", Feedback::Helpful, |color| {
                mark(Mark::ThumbUp, 16.0, color)
            })
            .into(),
            button("Not helpful", Feedback::NotHelpful, |color| {
                mark(Mark::ThumbDown, 16.0, color)
            })
            .into(),
            SizedBox::new()
                .height(24.0)
                .child(Separator::vertical())
                .into(),
            button("Close", Feedback::Dismissed, |color| {
                icon(Glyph::Close, 16.0, color)
            })
            .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0);
        Container::new()
            .padding(EdgeInsetsDirectional::only(16.0, 6.0, 6.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(row)
            .into()
    }
}

impl From<FeedbackBar> for Widget {
    fn from(value: FeedbackBar) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
