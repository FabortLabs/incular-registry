//! Says that something is not done, and what could be instead.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    marks::{Mark, mark},
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Refusal {
    title: String,
    reason: String,
    rule: String,
    instead: Vec<String>,
    on_pick: Rc<dyn Fn(usize)>,
}

impl Refusal {
    /// `rule` names what it goes back to. `instead` can be picked.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        reason: impl Into<String>,
        rule: impl Into<String>,
        instead: impl IntoIterator<Item = impl Into<String>>,
        on_pick: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            reason: reason.into(),
            rule: rule.into(),
            instead: instead.into_iter().map(Into::into).collect(),
            on_pick: Rc::new(on_pick),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let gray = theme.muted_foreground;
        let title = Text::new(self.title.clone()).style(Theme::label(theme.card_foreground));
        let rule = Text::new(self.rule.clone()).style(Theme::small(gray));
        let head = Row::new([
            mark(Mark::Info, 16.0, gray),
            Expanded::new(title).into(),
            Widget::from(rule),
        ])
        .spacing(8.0);
        let reason = Text::new(self.reason.clone()).style(Theme::text(gray));
        let instead = self.instead.iter().enumerate().map(|(index, label)| {
            let on_pick = Rc::clone(&self.on_pick);
            Button::new(label.clone())
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || on_pick(index))
        });
        let instead = Wrap::new(instead).spacing(8.0).run_spacing(8.0);
        let instead = (!self.instead.is_empty()).then(|| instead.into());
        let parts = [Widget::from(head), reason.into()];
        panel(
            theme,
            &self.title,
            stack(parts.into_iter().chain(instead), 12.0),
        )
    }
}

impl From<Refusal> for Widget {
    fn from(value: Refusal) -> Self {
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
