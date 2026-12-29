//! Something to do every day, and how long it has gone well.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        theme::Theme,
    },
    hues::trend,
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Habit {
    name: String,
    days: u32,
    done: Signal<bool>,
    look: Rc<dyn Fn(Color, f32) -> Widget>,
}

impl Habit {
    /// `days` is how many there were in a row up to yesterday. `done` says
    /// whether today is, too. `look` builds an icon of a colour and size.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        days: u32,
        done: Signal<bool>,
        look: impl Fn(Color, f32) -> Widget + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            days,
            done,
            look: Rc::new(look),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let done = self.done.get();
        let days = self.days.saturating_add(u32::from(done));
        let days = match days {
            1 => "1 day in a row".to_owned(),
            days => format!("{days} days in a row"),
        };
        let words = Column::new([
            Text::new(self.name.clone()).style(Theme::label(theme.card_foreground).font_size(18.0)),
            Text::new(days).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        let color = trend(theme, if done { 1.0 } else { -1.0 });
        let signal = self.done.clone();
        let label = if done { "Done today" } else { "Mark as done" };
        let check = Button::icon(label, |color| icon(Glyph::Check, 16.0, color))
            .variant(ButtonVariant::Outline)
            .enabled(!done)
            .on_press(move || {
                signal.set(true);
            });
        let foot = Row::new([(self.look)(color, 48.0), check.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::End);
        let content = Column::new([Widget::from(words), foot.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Habit> for Widget {
    fn from(value: Habit) -> Self {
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
