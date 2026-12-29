//! What there is to know about something, next to how full it is.

use super::{
    super::{motion::glide, theme::Theme},
    ring::circle,
    tile::{Shape, digits, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// Such as a database. There is room for six facts.
#[derive(Clone, Debug)]
pub struct Facts {
    name: String,
    full: f32,
    facts: Vec<(String, String)>,
}

impl Facts {
    /// `full` is from 0 to 1.
    #[must_use]
    pub fn new(name: impl Into<String>, full: f32) -> Self {
        Self {
            name: name.into(),
            full: full.clamp(0.0, 1.0),
            facts: Vec::new(),
        }
    }

    #[must_use]
    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        if self.facts.len() < 6 {
            self.facts.push((name.into(), value.into()));
        }
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const RING: f32 = 92.0;
        let percent = format!("{:.0} %", self.full * 100.0);
        let colors = [theme.primary, theme.muted];
        let ring = glide(0.0, self.full, Duration::from_millis(900), move |full| {
            circle(RING, full, colors)
        });
        let middle = Center::new(line(&percent, digits(theme.card_foreground, 20.0)));
        let ring = Stack::new([ring, Positioned::fill(middle).into()]);
        let ring = Semantics::new(ExcludeSemantics::new(ring))
            .role(SemanticRole::Image)
            .label(format!("{percent} full"));
        let left = Column::new([header(theme, &self.name, None), ring.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Center);
        let rows = self.facts.iter().map(|(name, value)| {
            let value = Text::new(value.clone())
                .style(Theme::small(theme.card_foreground))
                .align(TextAlign::End)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Row::new([
                Widget::from(Text::new(name.clone()).style(Theme::small(theme.muted_foreground))),
                Expanded::new(value).into(),
            ])
            .spacing(8.0)
        });
        let rows = Column::new(rows)
            .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let left = SizedBox::new().width(108.0).child(left);
        let content = Row::new([Widget::from(left), Expanded::new(rows).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(24.0);
        tile(theme, Shape::Wide, content)
    }
}

impl From<Facts> for Widget {
    fn from(value: Facts) -> Self {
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
