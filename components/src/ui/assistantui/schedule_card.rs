//! Something that runs by itself, again and again.

use super::super::{
    icon::{Glyph, icon},
    marks::{Mark, mark},
    switch::Switch,
    theme::Theme,
    toolui::panel::{fact, panel, stack},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct ScheduleCard {
    name: String,
    cadence: String,
    next: String,
    on: Signal<bool>,
    past: Vec<(String, bool)>,
}

impl ScheduleCard {
    /// `cadence` is how often, such as "Weekdays at 8:30".
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        cadence: impl Into<String>,
        next: impl Into<String>,
        on: Signal<bool>,
    ) -> Self {
        Self {
            name: name.into(),
            cadence: cadence.into(),
            next: next.into(),
            on,
            past: Vec::new(),
        }
    }

    /// When it ran, and whether that went well. The newest comes first.
    #[must_use]
    pub fn ran(mut self, when: impl Into<String>, well: bool) -> Self {
        self.past.push((when.into(), well));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let gray = Theme::small(theme.muted_foreground);
        let words = stack(
            [
                Text::new(self.name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Text::new(self.cadence.clone()).style(gray.clone()).into(),
            ],
            2.0,
        );
        let head = Row::new([
            mark(Mark::Retry, 18.0, theme.muted_foreground),
            Expanded::new(words).into(),
            Switch::new(self.name.clone(), self.on.clone()).into(),
        ])
        .spacing(12.0);
        let next = if self.on.get() { &self.next } else { "Paused" };
        let past = self.past.iter().map(|(when, well)| {
            let (glyph, color, word) = if *well {
                (Glyph::Check, theme.muted_foreground, "Done")
            } else {
                (Glyph::Close, theme.destructive_text(), "Failed")
            };
            Row::new([
                icon(glyph, 14.0, color),
                Expanded::new(Text::new(when.clone()).style(gray.clone())).into(),
                Text::new(word).style(Theme::small(color)).into(),
            ])
            .spacing(8.0)
            .into()
        });
        let parts = [Widget::from(head), fact(theme, "Next", next)];
        let past = (!self.past.is_empty()).then(|| stack(past, 6.0));
        panel(
            theme,
            &self.name,
            stack(parts.into_iter().chain(past), 14.0),
        )
    }
}

impl From<ScheduleCard> for Widget {
    fn from(value: ScheduleCard) -> Self {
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
