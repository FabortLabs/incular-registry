# Mixing rail

A slider like the fader of a mixing desk.

```sh
cargo incular add smoothui/mixing_rail
```

- Works with incular 0.1.6
- Also adds: bare_slider, drawing, slider, theme

## Usage

```rust
use crate::ui::smoothui::mixing_rail::MixingRail;
use incular::prelude::*;

pub fn preview() -> Widget {
    let rail = MixingRail::new("Voice", Signal::new(64.0));
    SizedBox::new().width(320.0).child(rail).into()
}
```

## ui/smoothui/mixing_rail.rs

```rust
//! A slider like the fader of a mixing desk.

use super::super::{
    bare_slider::BareSlider,
    drawing::fade,
    slider::Scale,
    theme::{Theme, hex},
};
use incular::prelude::*;

const THUMB: f32 = 44.0;

/// Bound to a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct MixingRail {
    label: String,
    value: Signal<f64>,
    scale: Scale,
}

impl MixingRail {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(0.0, 100.0, 1.0),
        }
    }

    /// Defaults to 0 to 100, in steps of 1.
    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }
}

fn draw(theme: &Theme, share: f32) -> Widget {
    let ticks = (0..31_u8).map(|tick| {
        let long = if tick % 5 == 0 { 8.0 } else { 4.0 };
        Container::new()
            .width(1.0)
            .height(long)
            .color(fade(theme.foreground, 0.4))
    });
    let ticks = Row::new(ticks)
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Start);
    let full = Container::new().color(hex(0x0022_c55e));
    let full = FractionallySizedBox::new(full)
        .alignment(Alignment::CENTER_LEFT)
        .width_factor(share);
    let groove = Container::new().color(hex(0x27_27_2a)).child(full);
    let groove = SizedBox::new()
        .height(8.0)
        .child(ClipRRect::new(4.0, groove));
    let middle = THUMB / 2.0;
    let shade = [theme.muted, theme.card, theme.muted];
    let shade = LinearGradient::new(
        Offset::ZERO,
        Offset::new(THUMB, 0.0),
        GradientStops::even(&shade),
    );
    let line = Container::new().width(4.0).height(44.0).decoration(
        BoxDecoration::new()
            .color(theme.primary)
            .border_radius(BorderRadius::circular(2.0)),
    );
    let grip = Container::new().background(shade).child(Center::new(line));
    let thumb = Container::new()
        .width(THUMB)
        .height(64.0)
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border_radius(BorderRadius::circular(8.0))
                .box_shadow(Theme::elevation()),
        )
        .foreground_decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, theme.input))
                .border_radius(BorderRadius::circular(8.0)),
        )
        .child(ClipRRect::new(8.0, grip));
    let thumb = Align::new(Alignment::new(share.mul_add(2.0, -1.0), 0.0), thumb);
    let rail = Stack::new([
        Widget::from(Positioned::new(ticks).left(middle).right(middle).top(12.0)),
        Positioned::new(groove)
            .left(middle)
            .right(middle)
            .top(44.0)
            .into(),
        Positioned::fill(thumb).into(),
    ]);
    Container::new()
        .height(96.0)
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius * 1.5)),
        )
        .child(rail)
        .into()
}

impl From<MixingRail> for Widget {
    fn from(value: MixingRail) -> Self {
        BareSlider::new(value.label, value.value, THUMB, draw)
            .scale(value.scale)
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
