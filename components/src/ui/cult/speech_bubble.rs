//! What someone says, with a tail towards them.

use super::super::{
    drawing::behind,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::sync::Arc;

/// Who says it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Speaker {
    #[default]
    Them,
    /// At the right, in colour.
    You,
}

/// No wider than 260. Put it at the side of whoever speaks.
#[derive(Clone, Debug)]
pub struct SpeechBubble {
    text: String,
    speaker: Speaker,
    tail: bool,
}

impl SpeechBubble {
    #[must_use]
    pub fn new(text: impl Into<String>, speaker: Speaker) -> Self {
        Self {
            text: text.into(),
            speaker,
            tail: true,
        }
    }

    /// Whether it has a tail, which only the last of several needs.
    #[must_use]
    pub fn tail(mut self, tail: bool) -> Self {
        self.tail = tail;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (color, text) = match self.speaker {
            Speaker::Them => (theme.muted, theme.foreground),
            Speaker::You => (hex(0x25_63_eb), Color::WHITE),
        };
        let shape = Shape {
            color,
            right: self.speaker == Speaker::You,
            tail: self.tail,
        };
        let text = Padding::new(
            EdgeInsets::symmetric(14.0, 8.0),
            Text::new(self.text.clone()).style(Theme::text(text)),
        );
        let bubble = ConstrainedBox::new(
            Constraints::new(0.0, 260.0, 0.0, f32::INFINITY),
            behind(text, shape, draw),
        );
        // The room for the tail.
        Padding::new(EdgeInsets::symmetric(TAIL, 0.0), bubble).into()
    }
}

/// How far the tail goes past the side.
const TAIL: f32 = 6.0;

#[derive(PartialEq)]
struct Shape {
    color: Color,
    right: bool,
    tail: bool,
}

fn draw(shape: &Shape, canvas: &mut Canvas, size: Size) {
    let paint = Paint::new().color(shape.color);
    let radius = 18.0_f32.min(size.height / 2.0);
    let bubble = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rrect(RRect::uniform(bubble, radius), &paint);
    if !shape.tail {
        return;
    }
    // Drawn for the right side, and turned over for the left one.
    let place = |x: f32, y: f32| {
        let x = if shape.right { size.width + x } else { -x };
        Offset::new(x, size.height + y)
    };
    let mut tail = Path::builder();
    tail.move_to(place(0.0, -radius));
    tail.quadratic_to(place(-0.5, -3.0), place(TAIL, 0.0));
    tail.line_to(place(-radius, 0.0));
    tail.close();
    canvas.draw_path(Arc::new(tail.build()), &paint, FillRule::NonZero);
}

impl From<SpeechBubble> for Widget {
    fn from(value: SpeechBubble) -> Self {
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
