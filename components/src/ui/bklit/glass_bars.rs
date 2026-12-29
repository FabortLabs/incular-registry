//! Bars of glass, seen from in front of the middle one.

use super::super::{
    drawing::{fade, filling},
    evilcharts::{
        chart::{HEIGHT, color, float},
        single_bars::Bars,
    },
    motion::{Looping, glide},
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// Values below 0 count as 0. As large as its parent allows; in a page that
/// scrolls it is 240 high unless you say otherwise.
#[derive(Clone, Debug)]
pub struct GlassBars {
    bars: Bars,
    color: Option<Color>,
    live: Option<usize>,
}

impl GlassBars {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        bars: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            bars: Bars::new(label.into(), bars),
            color: None,
            live: None,
        }
    }

    /// Defaults to the first colour of the charts.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Light runs up this bar, for a value that still changes.
    #[must_use]
    pub const fn live(mut self, index: usize) -> Self {
        self.live = Some(index);
        self
    }

    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let (at, shares, live) = (hovered.get(), self.bars.shares(), self.live);
        let color = self.color.unwrap_or_else(|| color(&theme, 0));
        let row = glide(0.0, 1.0, Duration::from_millis(900), move |grown| {
            let row = Rc::new(Glass {
                shares: shares.clone(),
                hovered: at,
                color,
                grown,
            });
            let bars = filling(Rc::clone(&row), |row, canvas, size| draw(row, canvas, size));
            let Some(live) = live else {
                return bars;
            };
            let light = Looping::new(Duration::from_millis(2200), move |phase| {
                filling((Rc::clone(&row), live, phase), light)
            });
            Stack::new([bars, light.into()]).into()
        });
        LimitedBox::new(self.bars.told(self.bars.framed(&theme, row, hovered)))
            .max_height(HEIGHT)
            .into()
    }
}

#[derive(PartialEq)]
struct Glass {
    shares: Rc<[f32]>,
    hovered: Option<usize>,
    color: Color,
    grown: f32,
}

/// The room for the lids.
const LID: f32 = 8.0;

impl Glass {
    /// The front of a bar, and how far its back is to the side: to the right
    /// for bars left of the middle, and to the left for the others.
    fn front(&self, place: usize, size: Size) -> Option<(Rect, f32)> {
        let count = float(self.shares.len().max(1));
        let band = size.width / count;
        let width = band * 0.64;
        let deep = (width * 0.34).min(band - width - 1.0).clamp(0.0, 14.0);
        // Each starts a little after the one before it.
        let late = float(place) / count * 0.5;
        let grown = ((self.grown - late) * 2.0).clamp(0.0, 1.0);
        let height = self.shares.get(place)? * (size.height - LID) * grown;
        let middle = (float(place) + 0.5) * band;
        let half = size.width / 2.0;
        let shift = ((half - middle) / half * deep).clamp(-height, height);
        let from = Offset::new(middle - width / 2.0, size.height - height);
        (height >= 1.0).then(|| {
            (
                Rect::from_origin_size(from, Size::new(width, height)),
                shift,
            )
        })
    }
}

/// White at the first of the three opacities, clear, and black at the last.
fn sheen(from: Offset, to: Offset, stops: [(f32, Color); 3]) -> Paint {
    let stops = stops.map(|(offset, color)| GradientStop { offset, color });
    Paint::new().brush(LinearGradient::new(
        from,
        to,
        GradientStops::new(stops.to_vec()),
    ))
}

fn draw(glass: &Glass, canvas: &mut Canvas, size: Size) {
    let mut face = |points: [Offset; 4], paints: &[Paint]| {
        let mut path = Path::builder();
        path.add_polygon(&points, true);
        let path = Arc::new(path.build());
        for paint in paints {
            canvas.draw_path(path.clone(), paint, FillRule::NonZero);
        }
    };
    let (white, black) = (Color::WHITE, Color::BLACK);
    for place in 0..glass.shares.len() {
        let Some((front, shift)) = glass.front(place, size) else {
            continue;
        };
        let dim = glass.hovered.is_some_and(|hovered| hovered != place);
        let color = fade(glass.color, if dim { 0.45 } else { 1.0 });
        let solid = Paint::new().color(color);
        let (left, top) = (front.origin.x, front.origin.y);
        let (right, bottom) = (left + front.size.width, size.height);
        let up = shift.abs() * 0.45;
        let at = Offset::new;
        if shift.abs() >= 0.5 {
            let edge = if shift > 0.0 { right } else { left };
            let shade = sheen(
                at(edge, top),
                at(edge + shift, top),
                [
                    (0.0, fade(black, 0.18)),
                    (0.5, fade(black, 0.3)),
                    (1.0, fade(black, 0.45)),
                ],
            );
            let side = [
                at(edge, top),
                at(edge + shift, top - up),
                at(edge + shift, bottom - up),
                at(edge, bottom),
            ];
            face(side, &[solid.clone(), shade]);
            let light = sheen(
                at(left, top),
                at(left, top - up),
                [
                    (0.0, fade(white, 0.7)),
                    (0.4, fade(white, 0.45)),
                    (1.0, fade(white, 0.3)),
                ],
            );
            let lid = [
                at(left, top),
                at(right, top),
                at(right + shift, top - up),
                at(left + shift, top - up),
            ];
            face(lid, &[solid.clone(), light]);
        }
        let gloss = sheen(
            at(left, top),
            at(left, bottom),
            [
                (0.0, fade(white, 0.42)),
                (0.3, fade(white, 0.0)),
                (1.0, fade(black, 0.16)),
            ],
        );
        let shape = [
            at(left, top),
            at(right, top),
            at(right, bottom),
            at(left, bottom),
        ];
        face(shape, &[solid, gloss]);
    }
}

/// A band of light that goes up the front of one bar.
fn light((glass, place, phase): &(Rc<Glass>, usize, f32), canvas: &mut Canvas, size: Size) {
    let Some((front, _)) = glass.front(*place, size) else {
        return;
    };
    let tall = (front.size.height * 0.5).min(60.0);
    let far = front.size.height + tall;
    let y = phase.mul_add(-far, size.height + tall / 2.0);
    let (from, to) = (
        Offset::new(0.0, y - tall / 2.0),
        Offset::new(0.0, y + tall / 2.0),
    );
    let clear = fade(Color::WHITE, 0.0);
    let paint = sheen(
        from,
        to,
        [(0.0, clear), (0.4, fade(Color::WHITE, 0.55)), (1.0, clear)],
    );
    canvas.draw_rect(front, &paint);
}

impl From<GlassBars> for Widget {
    fn from(value: GlassBars) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        )
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
