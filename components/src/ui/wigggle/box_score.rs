//! The score of a game, and of each part of it.

use super::{
    super::theme::Theme,
    tile::{Shape, digits, line, tile},
};
use incular::prelude::*;

/// Two sides, and up to five parts, such as quarters.
#[derive(Clone, Debug)]
pub struct BoxScore {
    sides: [(String, Vec<u16>); 2],
}

impl BoxScore {
    /// The short name of each side with its points in each part.
    #[must_use]
    pub fn new(
        home: (impl Into<String>, impl IntoIterator<Item = u16>),
        away: (impl Into<String>, impl IntoIterator<Item = u16>),
    ) -> Self {
        Self {
            sides: [
                (home.0.into(), home.1.into_iter().take(5).collect()),
                (away.0.into(), away.1.into_iter().take(5).collect()),
            ],
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let parts = self.sides[0].1.len().max(self.sides[1].1.len());
        let totals = self.sides.each_ref().map(|(name, points)| {
            let total: u32 = points.iter().copied().map(u32::from).sum();
            (name, total)
        });
        let best = totals[0].1.max(totals[1].1);
        let large = totals.map(|(name, total)| {
            // Whoever is behind is a little paler.
            let color = if total == best {
                theme.card_foreground
            } else {
                theme.muted_foreground
            };
            let words = [
                line(name, Theme::small(theme.muted_foreground)),
                line(&total.to_string(), digits(color, 32.0)),
            ];
            Column::new(words).main_axis_size(MainAxisSize::Min)
        });
        let large = Row::new(large).main_axis_alignment(MainAxisAlignment::SpaceAround);
        let cell = |text: &str, color: Color| Expanded::new(line(text, Theme::small(color)));
        let numbers = (1..=parts).map(|part| cell(&part.to_string(), theme.muted_foreground));
        let numbers = std::iter::once(cell("", theme.muted_foreground).flex(2)).chain(numbers);
        let rows = self.sides.iter().map(|(name, points)| {
            let name = Text::new(name.clone()).style(Theme::small(theme.muted_foreground));
            let points = (0..parts).map(|part| {
                let point = points.get(part).map_or_else(|| "–".into(), u16::to_string);
                cell(&point, theme.card_foreground)
            });
            Row::new(std::iter::once(Expanded::new(name).flex(2)).chain(points))
        });
        let table = Column::new(std::iter::once(Row::new(numbers)).chain(rows))
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let content = Column::new([Widget::from(large), table.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<BoxScore> for Widget {
    fn from(value: BoxScore) -> Self {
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
