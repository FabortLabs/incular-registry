//! How hard to think, and how much of that was used.

use super::{
    super::{
        evilcharts::chart::number,
        theme::Theme,
        toggle_group::{ToggleGroup, ToggleItem},
        toolui::panel::{panel, stack},
    },
    meter::meter,
};
use incular::prelude::*;

/// One level, and the tokens it allows.
#[derive(Clone, Debug)]
pub struct Effort {
    name: String,
    budget: u16,
}

impl Effort {
    #[must_use]
    pub fn new(name: impl Into<String>, budget: u16) -> Self {
        Self {
            name: name.into(),
            budget,
        }
    }
}

#[derive(Clone)]
pub struct EffortPicker {
    levels: Vec<Effort>,
    chosen: Signal<Option<usize>>,
    spent: u16,
}

impl EffortPicker {
    /// `spent` is how many tokens the last answer used to think.
    #[must_use]
    pub fn new(
        levels: impl IntoIterator<Item = Effort>,
        chosen: Signal<Option<usize>>,
        spent: u16,
    ) -> Self {
        Self {
            levels: levels.into_iter().collect(),
            chosen,
            spent,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let level = self.chosen.get().and_then(|index| self.levels.get(index));
        let budget = level.map_or(0, |level| level.budget);
        let title = Text::new("Effort").style(Theme::label(theme.card_foreground));
        let used = format!(
            "{} of {} tokens",
            number(self.spent.into()),
            number(budget.into())
        );
        let words = Text::new(used.clone()).style(Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(Expanded::new(title)), words.into()]);
        let levels = self.levels.iter().enumerate();
        let levels = levels.map(|(index, level)| ToggleItem::new(index, level.name.clone()));
        let group = ToggleGroup::single("Effort", self.chosen.clone(), levels);
        let fraction = f32::from(self.spent) / f32::from(budget.max(1));
        let bar = meter(theme, "Used", &used, fraction, theme.primary);
        panel(
            theme,
            "Effort",
            stack([head.into(), group.into(), bar], 12.0),
        )
    }
}

impl From<EffortPicker> for Widget {
    fn from(value: EffortPicker) -> Self {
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
