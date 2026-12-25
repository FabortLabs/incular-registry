# Neon card

A card in a tube of neon light.

```sh
cargo incular add magicui/neon_card
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{magicui::neon_card::NeonCard, theme::Theme};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

pub fn preview() -> Widget {
    NeonCard::new(text("Open all night")).padding(40.0).into()
}
```

## Examples

### Colours

```rust
use crate::ui::{magicui::neon_card::NeonCard, theme::{Theme, hex}};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

pub fn colors() -> Widget {
    NeonCard::new(text("Fresh fruit"))
        .colors(hex(0xfa_cc_15), hex(0x22_c5_5e))
        .padding(40.0)
        .into()
}
```

## ui/magicui/neon_card.rs

```rust
//! A card in a tube of neon light.

use super::super::{
    drawing::{bounds, filling},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{
    config::Clip,
    painting::{GradientStops, SweepGradient},
    prelude::*,
    widgets::ImageFiltered,
};
use std::{f32::consts::TAU, time::Duration};

#[derive(Clone)]
pub struct NeonCard {
    child: Widget,
    colors: [Color; 2],
    padding: f32,
    period: Duration,
}

impl NeonCard {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            colors: [hex(0xff_00_aa), hex(0x00_ff_f1)],
            padding: 24.0,
            period: Duration::from_secs(8),
        }
    }

    #[must_use]
    pub fn colors(mut self, first: Color, second: Color) -> Self {
        self.colors = [first, second];
        self
    }

    /// The space around the child.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// How long the light takes to go around.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

const WIDTH: f32 = 2.0;

#[derive(PartialEq)]
struct Tube {
    phase: f32,
    colors: [Color; 2],
    corner: f32,
}

fn draw(tube: &Tube, canvas: &mut Canvas, size: Size) {
    let [first, second] = tube.colors;
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    let mut light = SweepGradient::new(middle, 0.0, GradientStops::even(&[first, second, first]));
    light.rotation = tube.phase * TAU;
    canvas.draw_rrect(
        RRect::uniform(bounds(size, 0.0), tube.corner),
        &Paint::new().brush(light),
    );
}

impl From<NeonCard> for Widget {
    fn from(value: NeonCard) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let corner = theme.radius + 8.0;
            let card: Self = Container::new()
                .padding(EdgeInsets::all(value.padding))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border_radius(BorderRadius::circular(corner - WIDTH)),
                )
                .child(value.child.clone())
                .into();
            let colors = value.colors;
            Looping::new(value.period, move |phase| {
                let tube = || {
                    let tube = Tube {
                        phase,
                        colors,
                        corner,
                    };
                    Positioned::fill(filling(tube, draw)).into()
                };
                let glow = Opacity::new(
                    0.55,
                    ImageFiltered::blur(
                        18.0,
                        filling(
                            Tube {
                                phase,
                                colors,
                                corner,
                            },
                            draw,
                        ),
                    ),
                );
                Stack::new([
                    Self::from(Positioned::fill(glow)),
                    tube(),
                    Padding::new(EdgeInsets::all(WIDTH), card.clone()).into(),
                ])
                .clip_behavior(Clip::None)
                .into()
            })
            .into()
        })
        .into()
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
