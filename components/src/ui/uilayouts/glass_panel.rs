//! Frosted glass: what is behind it shows through, blurred.

use super::super::drawing::{bounds, fade, over, stroke};
use incular::{painting::CornerRadii, prelude::*, widgets::BackdropFilter};

/// It is as large as its child. Put it over a picture or a colour.
#[derive(Clone)]
pub struct GlassPanel {
    child: Widget,
    blur: f32,
    tint: Color,
    radius: f32,
}

impl GlassPanel {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            blur: 12.0,
            tint: Color::rgba(255, 255, 255, 40),
            radius: 20.0,
        }
    }

    /// How much is blurred. Defaults to 12.
    #[must_use]
    pub const fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// The colour of the glass, which should let most light through.
    #[must_use]
    pub const fn tint(mut self, tint: Color) -> Self {
        self.tint = tint;
        self
    }

    /// Defaults to 20.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl From<GlassPanel> for Widget {
    fn from(value: GlassPanel) -> Self {
        // Light falls on it from the top left.
        let shine = LinearGradient::new(
            Offset::ZERO,
            Offset::new(160.0, 160.0),
            GradientStops::even(&[fade(Color::WHITE, 0.25), fade(Color::WHITE, 0.0)]),
        );
        let shine = Container::new().background(shine).child(value.child);
        let glass = Container::new().color(value.tint).child(shine);
        let glass = ClipRRect::new(value.radius, BackdropFilter::blur(value.blur, glass));
        over(glass, value.radius, |radius, canvas, size| {
            let edge = bounds(size, 0.5);
            let light = LinearGradient::new(
                Offset::ZERO,
                Offset::new(size.width, size.height),
                GradientStops::even(&[
                    fade(Color::WHITE, 0.7),
                    fade(Color::WHITE, 0.1),
                    fade(Color::WHITE, 0.35),
                ]),
            );
            let paint = stroke(Color::WHITE, 1.0).shader(light);
            canvas.draw_rrect(RRect::new(edge, CornerRadii::uniform(*radius)), &paint);
        })
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
