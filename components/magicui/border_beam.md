# Border beam

A beam of light that travels around the border of its child.

```sh
cargo incular add magicui/border_beam
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{card::Card, magicui::border_beam::BorderBeam};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Now playing")
        .description("The light goes around as long as the music does.");
    SizedBox::new()
        .width(320.0)
        .child(BorderBeam::new(card).length(200.0))
        .into()
}
```

## Examples

### Colours

```rust
use crate::ui::{card::Card, magicui::border_beam::BorderBeam, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    let card = Card::new()
        .title("Uploading")
        .description("The other way around, in two colours.");
    let beam = BorderBeam::new(card)
        .colors(hex(0x22_d3_ee), hex(0x25_63_eb))
        .reverse(true);
    SizedBox::new().width(320.0).child(beam).into()
}
```

## ui/magicui/border_beam.rs

```rust
//! A beam of light that travels around the border of its child.

use super::super::{
    drawing::{bounds, fade, over, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct BorderBeam {
    child: Widget,
    length: f32,
    width: f32,
    period: Duration,
    colors: [Color; 2],
    radius: Option<f32>,
    reverse: bool,
}

impl BorderBeam {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            length: 80.0,
            width: 2.0,
            period: Duration::from_secs(6),
            colors: [hex(0xff_aa_40), hex(0x9c_40_ff)],
            radius: None,
            reverse: false,
        }
    }

    /// How long the beam is, in logical pixels.
    #[must_use]
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How long one trip around takes.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The colours of the beam's head and tail.
    #[must_use]
    pub fn colors(mut self, head: Color, tail: Color) -> Self {
        self.colors = [head, tail];
        self
    }

    /// The corner radius of the child. The default is that of a card.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let value = self.clone();
        let radius = self.radius.unwrap_or(theme.radius + 4.0);
        Looping::new(self.period, move |phase| {
            let beam = Beam {
                phase,
                length: value.length,
                width: value.width,
                colors: value.colors,
                radius,
                reverse: value.reverse,
            };
            over(value.child.clone(), beam, draw)
        })
        .into()
    }
}

#[derive(PartialEq)]
struct Beam {
    phase: f32,
    length: f32,
    width: f32,
    colors: [Color; 2],
    radius: f32,
    reverse: bool,
}

fn draw(beam: &Beam, canvas: &mut Canvas, size: Size) {
    /// The beam fades out in this many pieces.
    const PIECES: u8 = 24;
    let mut outline = Path::builder();
    outline.add_rrect(RRect::uniform(bounds(size, beam.width / 2.0), beam.radius));
    let Some(outline) = outline.build().compute_metrics(true).next() else {
        return;
    };
    let total = outline.length();
    let piece = beam.length.min(total) / f32::from(PIECES);
    for index in 0..PIECES {
        let share = f32::from(index) / f32::from(PIECES);
        // Piece 0 is the tail; the last one is the head.
        let along = f32::from(index).mul_add(piece, beam.phase * total) % total;
        let color = beam.colors[1].lerp_unclamped(beam.colors[0], share);
        let paint = stroke(fade(color, share), beam.width);
        let end = along + piece;
        for (from, to) in [(along, end.min(total)), (0.0, end - total)] {
            if to > from {
                let (from, to) = if beam.reverse {
                    (total - to, total - from)
                } else {
                    (from, to)
                };
                let path = Arc::new(outline.extract_path(from, to, true));
                canvas.draw_path(path, &paint, FillRule::NonZero);
            }
        }
    }
}

impl From<BorderBeam> for Widget {
    fn from(value: BorderBeam) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
```
