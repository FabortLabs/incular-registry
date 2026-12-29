//! What a run cost, and which model spent it.

use super::super::{
    evilcharts::chart::{color, swatch},
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// What one model used.
#[derive(Clone, Debug)]
pub struct Spent {
    model: String,
    tokens: [u32; 2],
    cost: f32,
}

impl Spent {
    /// `read` and `written` are tokens. `cost` is in whatever you pay with.
    #[must_use]
    pub fn new(model: impl Into<String>, read: u32, written: u32, cost: f32) -> Self {
        Self {
            model: model.into(),
            tokens: [read, written],
            cost: cost.max(0.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CostMeter {
    lines: Vec<Spent>,
    session: f32,
    currency: String,
}

impl CostMeter {
    /// `session` is what all runs until now cost, with this one.
    #[must_use]
    pub fn new(lines: impl IntoIterator<Item = Spent>, session: f32) -> Self {
        Self {
            lines: lines.into_iter().collect(),
            session,
            currency: "$".to_owned(),
        }
    }

    /// Stands before each price. Defaults to "$".
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = currency.into();
        self
    }

    fn price(&self, cost: f32) -> String {
        format!("{}{cost:.2}", self.currency)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total: f32 = self.lines.iter().map(|line| line.cost).sum();
        let gray = Theme::small(theme.muted_foreground);
        let head = Row::new([
            Text::new(self.price(total))
                .style(Theme::title(theme.card_foreground).font_size(24.0))
                .into(),
            Text::new("this run").style(gray.clone()).into(),
            Widget::from(Expanded::new(
                Text::new(format!("{} so far", self.price(self.session)))
                    .style(gray.clone())
                    .align(TextAlign::End),
            )),
        ])
        .cross_axis_alignment(CrossAxisAlignment::End)
        .spacing(8.0);
        let spent = self.lines.iter().enumerate();
        let parts = spent
            .clone()
            .filter(|(_, line)| line.cost > 0.0)
            .map(|(index, line)| {
                let part = Container::new().height(8.0).color(color(theme, index));
                // Shares of a whole number, which keeps small ones visible.
                Expanded::new(part).flex(share(line.cost, total))
            });
        let bar = Row::new(parts).spacing(2.0);
        let bar = ExcludeSemantics::new(ClipRRect::new(4.0, bar));
        let rows = spent.map(|(index, line)| {
            let [read, written] = line.tokens.map(tokens);
            let used = Text::new(format!("{read} in, {written} out")).style(gray.clone());
            Row::new([
                swatch(color(theme, index)),
                Text::new(line.model.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Expanded::new(used.align(TextAlign::End)).into(),
                Text::new(self.price(line.cost))
                    .style(Theme::text(theme.card_foreground))
                    .into(),
            ])
            .spacing(8.0)
            .into()
        });
        let parts = [Widget::from(head), bar.into(), stack(rows, 8.0)];
        panel(theme, "Cost", stack(parts, 14.0))
    }
}

/// Of a thousand, and at least a little.
fn share(cost: f32, total: f32) -> u32 {
    const PARTS: f32 = 1000.0;
    let wanted = cost / total * PARTS;
    let share = (10_u32..1000).find(|part| f32_of(*part) >= wanted);
    share.unwrap_or(1000)
}

fn f32_of(part: u32) -> f32 {
    u16::try_from(part).map_or(f32::MAX, f32::from)
}

/// Such as "12.4k".
fn tokens(count: u32) -> String {
    match count {
        0..1000 => count.to_string(),
        1000..1_000_000 => format!("{}.{}k", count / 1000, count % 1000 / 100),
        _ => format!("{}.{}M", count / 1_000_000, count % 1_000_000 / 100_000),
    }
}

impl From<CostMeter> for Widget {
    fn from(value: CostMeter) -> Self {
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
