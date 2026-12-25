# Paper fan

Pictures held like a hand of cards.

```sh
cargo incular add smoothui/paper_fan
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, theme

## Usage

```rust
use crate::ui::{smoothui::paper_fan::PaperFan, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Colours in place of photos.
    let skies = [
        (0x0e_74_90, 0xa7_f3_d0),
        (0x7c_2d_12, 0xfd_ba_74),
        (0x31_2e_81, 0xf9_a8_d5),
        (0x14_53_2d, 0xfd_e0_47),
        (0x1e_3a_8a, 0xba_e6_fd),
    ];
    let pictures = skies.map(|(from, to)| {
        let colors = [hex(from), hex(to)];
        let colors = GradientStops::even(&colors);
        let sky = LinearGradient::new(Offset::ZERO, Offset::new(40.0, 104.0), colors);
        Container::new().background(sky)
    });
    PaperFan::new("Photos of the trip", pictures, Signal::new(true)).into()
}
```

## ui/smoothui/paper_fan.rs

```rust
//! Pictures held like a hand of cards.

use super::super::{letters::position, motion::glide, pressable::Pressable, theme::Theme};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// Pressing it opens and closes the fan, which is a signal you own.
#[derive(Clone)]
pub struct PaperFan {
    label: String,
    pictures: Rc<[Widget]>,
    open: Signal<bool>,
    spread: f32,
}

impl PaperFan {
    /// `label` says what the pictures are. More than seven get hard to see.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        pictures: impl IntoIterator<Item = impl Into<Widget>>,
        open: Signal<bool>,
    ) -> Self {
        Self {
            label: label.into(),
            pictures: pictures.into_iter().map(Into::into).collect(),
            open,
            spread: 100.0,
        }
    }

    /// The angle between the first and the last, in degrees. Defaults to 100.
    #[must_use]
    pub const fn spread(mut self, degrees: f32) -> Self {
        self.spread = degrees.clamp(0.0, 140.0);
        self
    }

    fn fan(&self, theme: &Theme, open: f32) -> Widget {
        let last = position(self.pictures.len().saturating_sub(1)).max(1.0);
        let mut layers: Vec<Widget> = vec![SizedBox::new().width(300.0).height(220.0).into()];
        for (index, picture) in self.pictures.iter().enumerate() {
            let share = position(index) / last - 0.5;
            // Closed, they still lie a little askew.
            let angle = (share * self.spread * open.mul_add(0.88, 0.12)).to_radians();
            let print = Container::new()
                .width(96.0)
                .height(128.0)
                .padding(EdgeInsets::only(6.0, 6.0, 6.0, 18.0))
                .decoration(
                    BoxDecoration::new()
                        .color(Color::WHITE)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(8.0))
                        .box_shadow(Theme::elevation()),
                )
                .child(ClipRRect::new(4.0, picture.clone()));
            let print = Transform::rotation(angle, print).alignment(Alignment::new(0.0, 0.9));
            layers.push(Positioned::new(print).left(102.0).top(24.0).into());
        }
        let pin = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(theme.muted_foreground)
                .border(Border::new(1.0, Color::WHITE))
                .border_radius(BorderRadius::circular(4.0)),
        );
        layers.push(Positioned::new(pin).left(146.0).top(141.0).into());
        Stack::new(layers).clip_behavior(Clip::None).into()
    }
}

impl From<PaperFan> for Widget {
    fn from(value: PaperFan) -> Self {
        Builder::new(move |_| {
            let on = value.open.get();
            let (drawn, signal) = (value.clone(), value.open.clone());
            Pressable::new(value.label.clone(), move |theme, _| {
                let (drawn, theme) = (drawn.clone(), *theme);
                let to = if on { 1.0 } else { 0.0 };
                glide(0.0, to, Duration::from_millis(450), move |open: f32| {
                    drawn.fan(&theme, open)
                })
            })
            .semantics(move |semantics| semantics.expanded(on))
            .on_press(move || {
                signal.set(!on);
            })
            .into()
        })
        .into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
