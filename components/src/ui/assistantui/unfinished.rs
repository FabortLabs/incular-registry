//! Something that was left half done: a draft that was not sent, or an answer
//! that was stopped.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// What to do with it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rest {
    Resume,
    Discard,
}

#[derive(Clone)]
pub struct Unfinished {
    what: String,
    text: String,
    resume: String,
    on_choose: Rc<dyn Fn(Rest)>,
}

impl Unfinished {
    /// `what` says what it is, such as "Not sent, from 14:20". `resume` is
    /// the label of the button that goes on with it.
    #[must_use]
    pub fn new(
        what: impl Into<String>,
        text: impl Into<String>,
        resume: impl Into<String>,
        on_choose: impl Fn(Rest) + 'static,
    ) -> Self {
        Self {
            what: what.into(),
            text: text.into(),
            resume: resume.into(),
            on_choose: Rc::new(on_choose),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let button = |label: &str, variant: ButtonVariant, rest: Rest| {
            let on_choose = Rc::clone(&self.on_choose);
            Button::new(label)
                .variant(variant)
                .size(ButtonSize::Small)
                .on_press(move || on_choose(rest))
                .into()
        };
        let words = [
            Text::new(self.what.clone()).style(Theme::small(theme.muted_foreground)),
            Text::new(self.text.clone())
                .style(Theme::text(theme.card_foreground))
                .max_lines(Some(2))
                .overflow(TextOverflow::Ellipsis),
        ];
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let line = Row::new([
            mark(Mark::Pencil, 16.0, theme.muted_foreground),
            Expanded::new(words).into(),
            button("Discard", ButtonVariant::Ghost, Rest::Discard),
            button(&self.resume, ButtonVariant::Outline, Rest::Resume),
        ])
        .spacing(8.0);
        Container::new()
            .padding(EdgeInsets::symmetric(14.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(line)
            .into()
    }
}

impl From<Unfinished> for Widget {
    fn from(value: Unfinished) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
