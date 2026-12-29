//! The date, and what comes next.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        date::Date,
        theme::Theme,
    },
    hues::hue,
    tile::{Shape, digits, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct UpNext {
    today: Date,
    plan: String,
    time: String,
    action: Option<(String, Rc<dyn Fn()>)>,
}

impl UpNext {
    /// `time` says when `plan` begins, such as "7:30" or "in 7 minutes".
    #[must_use]
    pub fn new(today: Date, plan: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            today,
            plan: plan.into(),
            time: time.into(),
            action: None,
        }
    }

    /// Adds a button, such as one that joins a call.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let date = [
            Text::new(self.today.weekday().name()).style(Theme::text(theme.muted_foreground)),
            Text::new(self.today.day().to_string()).style(digits(theme.card_foreground, 36.0)),
        ];
        let date = Column::new(date)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let words = [
            (&self.plan, Theme::label(theme.card_foreground)),
            (&self.time, Theme::small(theme.muted_foreground)),
        ];
        let words = words.map(|(text, style)| {
            Text::new(text.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        });
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let bar = Container::new().width(3.0).height(34.0).decoration(
            BoxDecoration::new()
                .color(hue(0))
                .border_radius(BorderRadius::circular(2.0)),
        );
        let next = Row::new([Widget::from(bar), Expanded::new(words).into()]).spacing(8.0);
        let action = self.action.as_ref().map(|(label, on_press)| {
            let on_press = Rc::clone(on_press);
            Button::new(label.clone())
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || on_press())
                .into()
        });
        let parts = [Widget::from(date), next.into()];
        let content = Column::new(parts.into_iter().chain(action))
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<UpNext> for Widget {
    fn from(value: UpNext) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
