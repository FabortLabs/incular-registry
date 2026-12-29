//! Light that uncovers a chart, or anything else, and wakes where the pointer
//! is.

use super::super::{
    drawing::{fade, filling, scatter},
    evilcharts::chart::color,
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::{
    painting::{ClipOp, GradientStop, GradientStops, LinearGradient, RadialGradient},
    prelude::*,
    widgets::ShaderMask,
};
use std::time::Duration;

/// `child` appears from the left, when it is first shown. Give it another key
/// to see it again. Who prefers less motion sees all of it at once.
#[derive(Clone)]
pub struct LightReveal {
    child: Widget,
    color: Option<Color>,
    duration: Duration,
}

impl LightReveal {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            color: None,
            duration: Duration::from_millis(1800),
        }
    }

    /// Of the light. Defaults to the first colour of the charts.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Defaults to 1.8 seconds.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let color = self.color.unwrap_or_else(|| color(theme, 0));
        let child = self.child.clone();
        let duration = self.duration;
        following(move |at| {
            let child = child.clone();
            let shown = glide(0.0, 1.0, duration, move |time: f32| {
                // Past the edge, so that nothing stays covered.
                let front = time * (1.0 + SOFT);
                let shade = move |area: Rect| mask(front, area.size).into();
                let light = filling(Beam { front, color }, beam);
                Stack::new([
                    Widget::from(
                        ShaderMask::new(shade, child.clone()).blend_mode(BlendMode::DstIn),
                    ),
                    Positioned::fill(IgnorePointer::new(light)).into(),
                ])
                .into()
            });
            let glow = at.map(|at| filling((at, color), glow));
            let glow = glow.map(|glow| Positioned::fill(IgnorePointer::new(glow)).into());
            Stack::new(std::iter::once(shown).chain(glow)).into()
        })
    }
}

/// How wide the soft edge is, as a part of the width.
const SOFT: f32 = 0.14;

/// Opaque up to the edge at `front`, and clear after it.
fn mask(front: f32, size: Size) -> LinearGradient {
    let stops = [
        (0.0, 1.0),
        (
            (front - SOFT).clamp(0.0, 1.0),
            (front / SOFT).clamp(0.0, 1.0),
        ),
        (
            front.clamp(0.0, 1.0),
            ((front - 1.0) / SOFT).clamp(0.0, 1.0),
        ),
    ];
    let stops = stops.map(|(offset, opacity)| GradientStop {
        offset,
        color: fade(Color::BLACK, opacity),
    });
    let across = Offset::new(size.width, 0.0);
    LinearGradient::new(Offset::ZERO, across, GradientStops::new(stops.to_vec()))
}

#[derive(PartialEq)]
struct Beam {
    front: f32,
    color: Color,
}

fn beam(beam: &Beam, canvas: &mut Canvas, size: Size) {
    if beam.front <= 0.0 || beam.front >= 1.0 + SOFT {
        return;
    }
    canvas.save();
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.clip_rect(all, ClipOp::Intersect, true);
    let middle = (beam.front - SOFT / 2.0) * size.width;
    let half = SOFT * size.width;
    // Weaker as it leaves.
    let light = ((1.0 + SOFT - beam.front) / 0.3).clamp(0.0, 1.0);
    let stops = [0.0, 0.32, 0.0].map(|opacity| fade(beam.color, opacity * light));
    let (from, to) = (
        Offset::new(middle - half, 0.0),
        Offset::new(middle + half, 0.0),
    );
    let paint = LinearGradient::new(from, to, GradientStops::even(&stops));
    let band = Rect::from_origin_size(from, Size::new(half * 2.0, size.height));
    canvas.draw_rect(band, &Paint::new().brush(paint));
    for spark in 0..120_u16 {
        let random = |salt: u16| scatter(spark.wrapping_mul(13) ^ salt);
        let x = (random(0x31) - 0.5).mul_add(half * 1.4, middle);
        let y = random(0x55) * size.height;
        let near = 1.0 - ((x - middle) / half).abs();
        let twinkle = random(0x2d).mul_add(6.3, beam.front * 60.0).sin().max(0.0);
        let paint = Paint::new().color(fade(beam.color, near * twinkle * light));
        canvas.draw_circle(Offset::new(x, y), random(0x7b).mul_add(1.2, 0.6), &paint);
    }
    canvas.restore();
}

/// A soft light around the pointer.
fn glow((at, color): &(Offset, Color), canvas: &mut Canvas, size: Size) {
    canvas.save();
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.clip_rect(all, ClipOp::Intersect, true);
    let radius = (size.width.min(size.height) * 0.45).min(110.0);
    let stops = GradientStops::even(&[fade(*color, 0.22), fade(*color, 0.0)]);
    let paint = Paint::new().brush(RadialGradient::new(*at, radius, stops));
    canvas.draw_circle(*at, radius, &paint);
    canvas.restore();
}

impl From<LightReveal> for Widget {
    fn from(value: LightReveal) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
