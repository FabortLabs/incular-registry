//! How much is left, and when there is more.

use super::{
    super::{
        button::{Button, ButtonSize},
        theme::{Theme, hex},
        toolui::panel::{panel, stack},
    },
    meter::meter,
};
use incular::prelude::*;
use std::rc::Rc;

/// What can be pressed: its label, and what it does.
type Action = (String, Rc<dyn Fn()>);

#[derive(Clone)]
pub struct QuotaBanner {
    unit: String,
    used: u32,
    limit: u32,
    more: String,
    action: Option<Action>,
}

impl QuotaBanner {
    /// `unit` is what is counted, such as "messages". `more` says when there
    /// is more, such as "Resets in 3 hours".
    #[must_use]
    pub fn new(unit: impl Into<String>, used: u32, limit: u32, more: impl Into<String>) -> Self {
        Self {
            unit: unit.into(),
            used,
            limit,
            more: more.into(),
            action: None,
        }
    }

    /// Adds a button, such as one that leads to a larger plan.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// From here on it is a warning.
        const TIGHT: f32 = 0.9;
        let left = self.limit.saturating_sub(self.used);
        let fraction = full(self.used, self.limit);
        let (ink, bar) = if left == 0 {
            (theme.destructive_text(), theme.destructive)
        } else if fraction >= TIGHT {
            (theme.card_foreground, hex(0x00f5_9e0b))
        } else {
            (theme.card_foreground, theme.primary)
        };
        let title = Text::new(format!("{left} {} left", self.unit)).style(Theme::label(ink));
        let more = Text::new(self.more.clone()).style(Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(Expanded::new(title)), more.into()]).spacing(8.0);
        let used = format!("{} of {} used", self.used, self.limit);
        let foot = Text::new(used.clone()).style(Theme::small(theme.muted_foreground));
        let action: Option<Widget> = self.action.as_ref().map(|(label, on_press)| {
            let on_press = Rc::clone(on_press);
            Button::new(label.clone())
                .size(ButtonSize::Small)
                .on_press(move || on_press())
                .into()
        });
        let foot = Row::new(std::iter::once(Expanded::new(foot).into()).chain(action));
        let parts = [
            head.into(),
            meter(theme, &self.unit, &used, fraction, bar),
            foot.into(),
        ];
        panel(theme, "Limit", stack(parts, 10.0))
    }
}

/// How full it is, from 0 to 1. Nothing fits into nothing, so that is full.
fn full(used: u32, limit: u32) -> f32 {
    if used >= limit {
        return 1.0;
    }
    let percent = u64::from(used) * 1000 / u64::from(limit);
    u16::try_from(percent).map_or(1.0, |percent| f32::from(percent) / 1000.0)
}

impl From<QuotaBanner> for Widget {
    fn from(value: QuotaBanner) -> Self {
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
