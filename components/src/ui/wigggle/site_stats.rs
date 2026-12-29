//! Some numbers of a site, each with whether it went up or down.

use super::{
    super::{
        marks::{Mark, mark},
        theme::Theme,
    },
    hues::trend,
    tile::{Shape, header, tile},
};
use incular::prelude::*;

/// There is room for four rows.
#[derive(Clone, Debug)]
pub struct SiteStats {
    title: String,
    rows: Vec<(String, String, f64)>,
}

impl SiteStats {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
        }
    }

    /// `change` is above zero for what went up. Only its sign counts.
    #[must_use]
    pub fn row(mut self, name: impl Into<String>, value: impl Into<String>, change: f64) -> Self {
        if self.rows.len() < 4 {
            self.rows.push((name.into(), value.into(), change));
        }
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.rows.iter().map(|(name, value, change)| {
            let (way, word) = if *change < 0.0 {
                (Mark::ArrowDown, "went down")
            } else {
                (Mark::ArrowUp, "went up")
            };
            let sign = Semantics::new(mark(way, 13.0, trend(theme, *change)))
                .role(SemanticRole::Image)
                .label(word);
            Row::new([
                Widget::from(Expanded::new(
                    Text::new(name.clone()).style(Theme::text(theme.muted_foreground)),
                )),
                Text::new(value.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                sign.into(),
            ])
            .spacing(6.0)
            .into()
        });
        let content = Column::new(std::iter::once(header(theme, &self.title, None)).chain(rows))
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<SiteStats> for Widget {
    fn from(value: SiteStats) -> Self {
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
