//! Who came to a site, by what they came with.

use super::{
    super::{drawing::filling, evilcharts::chart::number, motion::glide, theme::Theme},
    hues::hue,
    tile::{Shape, header, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// There is room for four kinds.
#[derive(Clone, Debug)]
pub struct Visitors {
    title: String,
    kinds: Vec<(String, u16)>,
}

impl Visitors {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            kinds: Vec::new(),
        }
    }

    /// How many came with something, such as a phone.
    #[must_use]
    pub fn kind(mut self, name: impl Into<String>, count: u16) -> Self {
        if self.kinds.len() < 4 {
            self.kinds.push((name.into(), count));
        }
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total: f32 = self.kinds.iter().map(|(_, count)| f32::from(*count)).sum();
        let shares = self
            .kinds
            .iter()
            .map(|(_, count)| f32::from(*count) / total.max(1.0));
        let shares: Rc<[f32]> = shares.collect();
        let bar = glide(0.0, 1.0, Duration::from_millis(900), move |grown| {
            filling((Rc::clone(&shares), grown), draw)
        });
        let bar =
            ExcludeSemantics::new(ClipRRect::new(6.0, SizedBox::new().height(12.0).child(bar)));
        let rows = self.kinds.iter().enumerate();
        let rows = rows.map(|(index, (name, count))| {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(hue(index))
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let name = Text::new(name.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let count = number(f32::from(*count));
            Row::new([
                Widget::from(dot),
                Expanded::new(name).into(),
                Text::new(count)
                    .style(Theme::small(theme.card_foreground))
                    .into(),
            ])
            .spacing(8.0)
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let content = Column::new([
            header(theme, &self.title, Some(&number(total))),
            bar.into(),
            rows.into(),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

fn draw((shares, grown): &(Rc<[f32]>, f32), canvas: &mut Canvas, size: Size) {
    /// Between two parts.
    const GAP: f32 = 2.0;
    let mut left = 0.0;
    for (index, share) in shares.iter().enumerate() {
        let wide = share * size.width * grown;
        let part = Rect::from_origin_size(
            Offset::new(left, 0.0),
            Size::new((wide - GAP).max(0.0), size.height),
        );
        canvas.draw_rect(part, &Paint::new().color(hue(index)));
        left += wide;
    }
}

impl From<Visitors> for Widget {
    fn from(value: Visitors) -> Self {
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
