//! The initials of somebody who works on the same thing, in their own colour.

use super::super::{avatar::initials, drawing::fade, motion::glide, theme::Theme};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    widgets::ExcludeSemantics,
};
use std::time::Duration;

/// Give each person the colour of their cursor and their selection.
#[derive(Clone, Debug)]
pub struct CollabAvatar {
    name: String,
    color: Color,
    size: f32,
}

impl CollabAvatar {
    #[must_use]
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        Self {
            name: name.into(),
            color,
            size: 32.0,
        }
    }

    /// The width and height. Defaults to 32.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (size, color) = (self.size, self.color);
        let round = BorderRadius::circular(size / 2.0);
        let tint = [0.12, 0.26].map(|light| fade(color, light));
        let wash = LinearGradient::new(
            Offset::ZERO,
            Offset::new(size, size),
            GradientStops::even(&tint),
        );
        // Dark enough to read on its own tint, and light enough in the dark.
        let ink = color.lerp_unclamped(theme.foreground, 0.35);
        let text = Text::new(initials(&self.name)).style(
            Theme::small(ink)
                .font_size(size * 0.38)
                .font_weight(FontWeight::SEMI_BOLD)
                .line_height(Some(1.0)),
        );
        let disc = Container::new()
            .width(size)
            .height(size)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .gradient(wash)
                    .border(Border::new(1.0, fade(color, 0.4)))
                    .border_radius(round),
            )
            .child(text);
        let disc = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border_radius(round),
            )
            .child(disc);
        let disc = Widget::from(disc);
        let coming = glide(0.0, 1.0, Duration::from_millis(220), move |there: f32| {
            let disc = Transform::scale(there.mul_add(0.08, 0.92), disc.clone());
            Opacity::new(there.clamp(0.0, 1.0), disc).into()
        });
        Semantics::new(ExcludeSemantics::new(coming))
            .role(SemanticRole::Image)
            .label(self.name.clone())
            .into()
    }
}

impl From<CollabAvatar> for Widget {
    fn from(value: CollabAvatar) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
