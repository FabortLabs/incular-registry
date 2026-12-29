//! Cards of people that light up in their own color near the pointer.

use super::super::{
    avatar::Avatar,
    drawing::{behind, bounds, fade},
    letters::position,
    pointer::following,
    theme::Theme,
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};
use std::rc::Rc;

#[derive(Clone)]
pub struct GlowCard {
    name: String,
    handle: String,
    picture: Widget,
    color: Color,
}

impl GlowCard {
    /// `color` is the light of the card, best the main color of the picture.
    #[must_use]
    pub fn new(name: impl Into<String>, handle: impl Into<String>, color: Color) -> Self {
        let name = name.into();
        Self {
            picture: Avatar::new(name.clone()).size(72.0).into(),
            name,
            handle: handle.into(),
            color,
        }
    }

    /// Takes the place of the letters of the name. Make it 72 wide and high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = picture.into();
        self
    }

    /// `pointer` is measured from the corner of the card.
    fn build(&self, pointer: Option<Offset>, theme: &Theme) -> Widget {
        let name = Text::new(self.name.clone()).style(Theme::label(theme.foreground));
        let handle = Text::new(self.handle.clone()).style(Theme::text(theme.muted_foreground));
        let words = Column::new([name, handle].map(|text| text.max_lines(Some(1))))
            .main_axis_size(MainAxisSize::Min)
            .spacing(2.0);
        let all = Column::new([self.picture.clone(), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        let all = SizedBox::new().height(HEIGHT).child(Center::new(all));
        let glow = Glow {
            pointer,
            colors: [self.color, theme.card, theme.border],
        };
        behind(all, glow, draw)
    }
}

const HEIGHT: f32 = 190.0;
const GAP: f32 = 14.0;

/// As wide as its parent.
#[derive(Clone)]
pub struct GlowCardGrid {
    cards: Rc<[GlowCard]>,
    columns: usize,
}

impl GlowCardGrid {
    #[must_use]
    pub fn new(columns: usize, cards: impl IntoIterator<Item = GlowCard>) -> Self {
        Self {
            cards: cards.into_iter().collect(),
            columns: columns.max(1),
        }
    }

    fn build(&self, pointer: Option<Offset>, wide: f32, theme: &Theme) -> Widget {
        let step = (wide + GAP) / position(self.columns);
        let rows = self.cards.chunks(self.columns).enumerate();
        let rows = rows.map(|(row, cards)| {
            let cells = (0..self.columns).map(|column| {
                let card = cards.get(column).map(|card| {
                    let corner =
                        Offset::new(position(column) * step, position(row) * (HEIGHT + GAP));
                    let at = pointer.map(|at| Offset::new(at.x - corner.x, at.y - corner.y));
                    card.build(at, theme)
                });
                Expanded::new(card.unwrap_or_else(|| SizedBox::shrink().into()))
            });
            Row::new(cells).spacing(GAP)
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(GAP)
            .into()
    }
}

#[derive(PartialEq)]
struct Glow {
    pointer: Option<Offset>,
    /// The light, the card and its border.
    colors: [Color; 3],
}

fn draw(glow: &Glow, canvas: &mut Canvas, size: Size) {
    const CORNER: f32 = 16.0;
    const REACH: f32 = 220.0;
    let [light, card, border] = glow.colors;
    let shape = |inset: f32| RRect::uniform(bounds(size, inset), CORNER - inset);
    let lit = |at: Offset, strength: f32| {
        let colors = [fade(light, strength), fade(light, 0.0)];
        Paint::new().brush(RadialGradient::new(at, REACH, GradientStops::even(&colors)))
    };
    canvas.draw_rrect(shape(0.0), &Paint::new().color(border));
    if let Some(at) = glow.pointer {
        canvas.draw_rrect(shape(0.0), &lit(at, 1.0));
    }
    canvas.draw_rrect(shape(1.5), &Paint::new().color(card));
    if let Some(at) = glow.pointer {
        canvas.draw_rrect(shape(1.5), &lit(at, 0.3));
    }
}

impl From<GlowCardGrid> for Widget {
    fn from(value: GlowCardGrid) -> Self {
        Builder::new(move |context| {
            let (theme, value) = (Theme::of(context), value.clone());
            LayoutBuilder::new(move |_, room| {
                let (value, wide) = (value.clone(), room.max_width());
                following(move |pointer| value.build(pointer, wide, &theme))
            })
            .into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
