//! Glass with ribs, through which a picture is seen in strips.

use super::super::{
    drawing::{fade, filling},
    letters::position,
};
use incular::{
    core,
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
    widgets::{ExcludeSemantics, OverflowBox},
};

/// It draws `child` once for each rib, so use it for what stands still, and
/// not for what is pressed. Its parent must bound it.
#[derive(Clone)]
pub struct FlutedGlass {
    child: Widget,
    ribs: usize,
    bend: f32,
}

impl FlutedGlass {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            ribs: 14,
            bend: 0.5,
        }
    }

    /// How many ribs there are, up to 60. Defaults to 14.
    #[must_use]
    pub fn ribs(mut self, ribs: usize) -> Self {
        self.ribs = ribs.clamp(1, 60);
        self
    }

    /// How much more than its own width a rib shows, from 0 to 1. Defaults to
    /// 0.5.
    #[must_use]
    pub const fn bend(mut self, bend: f32) -> Self {
        self.bend = bend.clamp(0.0, 1.0);
        self
    }
}

impl From<FlutedGlass> for Widget {
    fn from(value: FlutedGlass) -> Self {
        LayoutBuilder::new(move |_, room| {
            let (width, height) = (room.max_width(), room.max_height());
            let ribs = position(value.ribs);
            let rib = width / ribs;
            // Each rib squeezes more than its own width into itself.
            let squeeze = 1.0 / value.bend.mul_add(2.0, 1.0);
            let whole = SizedBox::new()
                .width(width)
                .height(height)
                .child(value.child.clone());
            let whole = Self::from(whole);
            let strips = (0..value.ribs).map(|index| {
                let middle = (position(index) + 0.5) * rib;
                // The middle of the rib shows what is behind it, but nothing
                // from outside of the picture.
                let half = rib / squeeze / 2.0;
                let behind = middle.min(width - half).max(half);
                let moved = core::Transform::from_coefficients([
                    f64::from(squeeze),
                    0.0,
                    0.0,
                    1.0,
                    f64::from(behind.mul_add(-squeeze, rib / 2.0)),
                    0.0,
                ]);
                let moved = Transform::new(moved, whole.clone()).alignment(Alignment::TOP_LEFT);
                let strip = OverflowBox::new(moved)
                    .alignment(Alignment::TOP_LEFT)
                    .max_width(width);
                let strip = ExcludeSemantics::new(ClipRect::new(strip));
                Positioned::new(strip)
                    .left(position(index) * rib)
                    .top(0.0)
                    .width(rib)
                    .height(height)
                    .into()
            });
            let light = Positioned::fill(IgnorePointer::new(filling(
                value.ribs,
                |ribs, canvas, size| shine(*ribs, canvas, size),
            )));
            // The strips are only a picture: this is what is really there.
            let real = Opacity::new(0.0, whole.clone()).always_include_semantics(true);
            let real = Self::from(IgnorePointer::new(real));
            let layers = std::iter::once(real).chain(strips).chain([light.into()]);
            Stack::new(layers).into()
        })
        .into()
    }
}

/// The light on one side of each rib, and the shadow on the other.
fn shine(ribs: usize, canvas: &mut Canvas, size: Size) {
    let rib = size.width / position(ribs);
    let stops = [
        (0.0, fade(Color::WHITE, 0.3)),
        (0.25, fade(Color::WHITE, 0.06)),
        (0.7, fade(Color::BLACK, 0.0)),
        (1.0, fade(Color::BLACK, 0.26)),
    ];
    let stops = stops.map(|(offset, color)| GradientStop { offset, color });
    for index in 0..ribs {
        let from = Offset::new(position(index) * rib, 0.0);
        let to = Offset::new(from.x + rib, 0.0);
        let light = LinearGradient::new(from, to, GradientStops::new(stops.to_vec()));
        let strip = Rect::from_origin_size(from, Size::new(rib, size.height));
        canvas.draw_rect(strip, &Paint::new().brush(light));
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
