//! A verdict, and what it is made of.

use super::{
    super::{
        badge::{Badge, BadgeVariant},
        theme::{Theme, hex},
        toolui::panel::{panel, stack},
    },
    meter::meter,
};
use incular::prelude::*;

/// One thing that was judged.
#[derive(Clone, Debug)]
pub struct Criterion {
    name: String,
    score: f32,
    weight: f32,
    note: Option<String>,
}

impl Criterion {
    /// `weight` is how much it counts, next to the others.
    #[must_use]
    pub fn new(name: impl Into<String>, score: f32, weight: f32) -> Self {
        Self {
            name: name.into(),
            score,
            weight: weight.max(0.0),
            note: None,
        }
    }

    /// Why it is not higher.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

#[derive(Clone, Debug)]
pub struct ScoreBreakdown {
    verdict: String,
    best: f32,
    criteria: Vec<Criterion>,
}

impl ScoreBreakdown {
    /// `best` is the best score there is, such as 10.
    #[must_use]
    pub fn new(
        verdict: impl Into<String>,
        best: f32,
        criteria: impl IntoIterator<Item = Criterion>,
    ) -> Self {
        Self {
            verdict: verdict.into(),
            best: best.max(f32::MIN_POSITIVE),
            criteria: criteria.into_iter().collect(),
        }
    }

    /// The mean of all scores, by their weight.
    #[must_use]
    pub fn total(&self) -> f32 {
        let weight: f32 = self.criteria.iter().map(|one| one.weight).sum();
        let sum: f32 = self.criteria.iter().map(|one| one.score * one.weight).sum();
        if weight > 0.0 { sum / weight } else { 0.0 }
    }

    /// Green when good, red when bad.
    fn color(&self, score: f32) -> Color {
        match score / self.best {
            good if good >= 0.75 => hex(0x0010_b981),
            fair if fair >= 0.5 => hex(0x00f5_9e0b),
            _ => hex(0x00ef_4444),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total = self.total();
        let gray = Theme::small(theme.muted_foreground);
        let number = Theme::title(theme.card_foreground).font_size(28.0);
        let dot = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(self.color(total))
                .border_radius(BorderRadius::circular(4.0)),
        );
        let head = Row::new([
            Text::new(format!("{total:.1}")).style(number).into(),
            Text::new(format!("of {}", self.best))
                .style(gray.clone())
                .into(),
            Expanded::new(SizedBox::shrink()).into(),
            Widget::from(dot),
            Badge::new(self.verdict.clone())
                .variant(BadgeVariant::Secondary)
                .into(),
        ])
        .spacing(8.0);
        let rows = self.criteria.iter().map(|one| {
            let score = format!("{:.1}", one.score);
            let line = Row::new([
                Text::new(one.name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Widget::from(Expanded::new(
                    Text::new(format!("× {}", one.weight)).style(gray.clone()),
                )),
                Text::new(score.clone())
                    .style(Theme::text(theme.card_foreground))
                    .into(),
            ])
            .spacing(6.0);
            let said = format!("{score} of {}", self.best);
            let color = self.color(one.score);
            let bar = meter(theme, &one.name, &said, one.score / self.best, color);
            let note = one.note.as_ref();
            let note = note.map(|note| Text::new(note.clone()).style(gray.clone()).into());
            stack([line.into(), bar].into_iter().chain(note), 6.0)
        });
        let parts = [Widget::from(head), stack(rows, 14.0)];
        panel(theme, "Score", stack(parts, 16.0))
    }
}

impl From<ScoreBreakdown> for Widget {
    fn from(value: ScoreBreakdown) -> Self {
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
