# Halo

A rim of light around something that is busy or in use.

```sh
cargo incular add cult/halo
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{cult::halo::Halo, input::Input, switch::Switch};
use incular::prelude::*;

pub fn preview() -> Widget {
    let on = Signal::new(true);
    let shown = on.clone();
    let field = Builder::new(move |_| {
        let field = Input::new("Prompt", TextEditingController::with_text("A quiet harbor"));
        Halo::new(shown.get(), field).into()
    });
    Column::new([Widget::from(field), Switch::new("Halo", on).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(20.0)
        .into()
}
```

## Examples

### Around a card

```rust
use crate::ui::{cult::halo::Halo, progress::Progress, theme::Theme};
use incular::prelude::*;

pub fn card() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let title = Text::new("Building your site").style(Theme::label(theme.foreground));
        let card = Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(
                Column::new([Widget::from(title), Progress::new("Build", 0.6).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            );
        Halo::new(true, card).radius(14.0).into()
    })
    .into()
}
```

### Colors

```rust
use crate::ui::{cult::halo::Halo, input::Input, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    let field = Input::new("Search", TextEditingController::new()).placeholder("Search");
    let colors = [0x22_c5_5e, 0xa3_e6_35, 0x14_b8_a6].map(hex);
    Halo::new(true, field).colors(colors).into()
}
```

## ui/cult/halo.rs

```rust
//! A rim of light around something that is busy or in use.

use super::super::{
    drawing::{bounds, center, filling},
    motion::{Looping, glide},
    theme::hex,
};
use incular::{
    painting::{GradientStops, SweepGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Its colors turn around `child` while `on` is true, such as while a field has
/// the focus or a task runs.
#[derive(Clone)]
pub struct Halo {
    child: Widget,
    on: bool,
    radius: f32,
    colors: Rc<[Color]>,
}

impl Halo {
    #[must_use]
    pub fn new(on: bool, child: impl Into<Widget>) -> Self {
        let colors = [0x0038_bdf8, 0xa7_8b_fa, 0xf4_72_b6, 0xfb_bf_24];
        Self {
            child: child.into(),
            on,
            radius: 8.0,
            colors: colors.map(hex).into(),
        }
    }

    /// Of the corners of `child`. Defaults to 8.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }
}

#[derive(PartialEq)]
struct Rim {
    colors: Rc<[Color]>,
    phase: f32,
    radius: f32,
    width: f32,
}

fn draw(rim: &Rim, canvas: &mut Canvas, size: Size) {
    let Some(first) = rim.colors.first() else {
        return;
    };
    // Ends where it starts, so that there is no seam.
    let colors: Vec<Color> = rim.colors.iter().chain([first]).copied().collect();
    let mut sweep = SweepGradient::new(center(size), 0.0, GradientStops::even(&colors));
    sweep.rotation = rim.phase * TAU;
    let area = bounds(size, rim.width / 2.0);
    let shape = RRect::uniform(area, (rim.radius - rim.width / 2.0).max(0.0));
    let paint = Paint::new().brush(sweep).stroke().stroke_width(rim.width);
    canvas.draw_rrect(shape, &paint);
}

impl From<Halo> for Widget {
    fn from(value: Halo) -> Self {
        let Halo {
            child,
            on,
            radius,
            colors,
        } = value;
        let shown = if on { 1.0 } else { 0.0 };
        // One lies behind the child and one around it.
        let layer = |width: f32, blur: f32, opacity: f32| {
            let colors = colors.clone();
            let layer = glide(0.0, shown, Duration::from_millis(300), move |shown| {
                if shown <= 0.0 {
                    return SizedBox::shrink().into();
                }
                let colors = colors.clone();
                let rim = Looping::new(Duration::from_secs(4), move |phase| {
                    let rim = Rim {
                        colors: colors.clone(),
                        phase,
                        radius,
                        width,
                    };
                    let rim = filling(rim, draw);
                    if blur > 0.0 {
                        ImageFiltered::blur(blur, rim).into()
                    } else {
                        rim
                    }
                });
                IgnorePointer::new(Opacity::new(shown * opacity, rim)).into()
            });
            Self::from(Positioned::fill(layer))
        };
        Stack::new([layer(5.0, 7.0, 0.7), child, layer(1.5, 0.0, 1.0)])
            .clip_behavior(incular::config::Clip::None)
            .into()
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
```
