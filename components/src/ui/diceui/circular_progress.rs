//! How far something is, as a ring.

use super::super::{
    drawing::{center, drawing, square, stroke},
    motion::{Looping, glide},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

/// Without a value it turns until there is one.
#[derive(Clone, Debug)]
pub struct CircularProgress {
    label: String,
    share: Option<f32>,
    size: f32,
    thickness: f32,
    color: Option<Color>,
    text: bool,
}

impl CircularProgress {
    /// `label` is the accessible name. `share` is from 0 to 1.
    #[must_use]
    pub fn new(label: impl Into<String>, share: Option<f32>) -> Self {
        let share = share.filter(|share| !share.is_nan());
        Self {
            label: label.into(),
            share: share.map(|share| share.clamp(0.0, 1.0)),
            size: 48.0,
            thickness: 4.0,
            color: None,
            text: true,
        }
    }

    /// Defaults to 48.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Defaults to 4.
    #[must_use]
    pub const fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Defaults to the primary color.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Without the percentage in the middle.
    #[must_use]
    pub const fn bare(mut self) -> Self {
        self.text = false;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (size, thickness) = (self.size, self.thickness);
        let colors = [self.color.unwrap_or(theme.primary), theme.muted];
        let ring = move |start: f32, share: f32| {
            let ring = Ring {
                start,
                share,
                thickness,
                colors,
            };
            drawing(Size::new(size, size), ring, draw)
        };
        let semantics = |ring: Widget| {
            Semantics::new(ExcludeSemantics::new(ring))
                .role(SemanticRole::ProgressBar)
                .label(self.label.clone())
        };
        let Some(share) = self.share else {
            let turning = Looping::new(Duration::from_secs(1), move |phase| ring(phase, 0.25));
            return semantics(turning.into()).into();
        };
        let ring = glide(0.0, share, Duration::from_millis(400), move |share| {
            ring(0.0, share)
        });
        let percent = (share * 100.0).round();
        let mut layers = vec![ring];
        if self.text {
            let style = Theme::label(theme.foreground)
                .font_size(size * 0.24)
                .line_height_multiplier(1.0);
            layers.push(Text::new(format!("{percent}%")).style(style).into());
        }
        let ring = Stack::new(layers).alignment(Alignment::CENTER);
        semantics(ring.into())
            .value(format!("{percent}%"))
            .numeric_range(0.0, 100.0)
            .numeric_value(percent.into())
            .into()
    }
}

#[derive(PartialEq)]
struct Ring {
    /// Both as shares of a turn, from the top.
    start: f32,
    share: f32,
    thickness: f32,
    /// The filled part, then the rest.
    colors: [Color; 2],
}

fn draw(ring: &Ring, canvas: &mut Canvas, size: Size) {
    let oval = square(center(size), (size.width - ring.thickness) / 2.0);
    let [color, rest] = ring.colors;
    canvas.draw_oval(oval, &stroke(rest, ring.thickness));
    if ring.share > 0.0 {
        let start = ring.start.mul_add(TAU, -FRAC_PI_2);
        let ink = stroke(color, ring.thickness);
        canvas.draw_arc(oval, start, ring.share * TAU, false, &ink);
    }
}

impl From<CircularProgress> for Widget {
    fn from(value: CircularProgress) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
