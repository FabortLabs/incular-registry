# Window light

Sunlight on a wall, through the slats of a blind.

```sh
cargo incular add smoothui/window_light
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{button::Button, smoothui::window_light::WindowLight, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    Builder::new(move |_| {
        let (on, signal) = (open.get(), open.clone());
        let title = Text::new("Late afternoon").style(
            Theme::label(Color::WHITE)
                .font_size(26.0)
                .line_height(Some(1.2)),
        );
        let button = Button::new(if on {
            "Close the blind"
        } else {
            "Open the blind"
        });
        let button = button.on_press(move || {
            signal.set(!on);
        });
        let inside = Column::new([Widget::from(title), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        WindowLight::new(inside)
            .open(if on { 0.6 } else { 0.0 })
            .into()
    })
    .into()
}
```

## ui/smoothui/window_light.rs

```rust
//! Sunlight on a wall, through the slats of a blind.

use super::super::{
    drawing::{center, fade, filling, stroke},
    motion::glide,
    pointer::leaning,
    theme::hex,
};
use incular::prelude::*;
use std::time::Duration;

/// The light moves a little with the pointer. It fills its parent, which must
/// be bounded. Text on it should be white.
#[derive(Clone)]
pub struct WindowLight {
    child: Widget,
    angle: f32,
    open: f32,
}

#[derive(PartialEq)]
struct Light {
    /// In radians.
    angle: f32,
    open: f32,
    lean: Offset,
}

impl WindowLight {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            angle: 27.0,
            open: 0.6,
        }
    }

    /// How much the light falls to one side, in degrees. Defaults to 27.
    #[must_use]
    pub const fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// How far open the slats are, from 0 to 1. Changes are animated.
    /// Defaults to 0.6.
    #[must_use]
    pub const fn open(mut self, open: f32) -> Self {
        self.open = open.clamp(0.0, 1.0);
        self
    }
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let long = size.width.max(size.height);
    let pool = Offset::new(
        light.lean.x.mul_add(20.0, size.width * 0.7),
        light.lean.y.mul_add(20.0, size.height * 0.6),
    );
    let wall = [hex(0xa3_6a_4b), hex(0x6b_43_35), hex(0x42_2f_2c)];
    let wall = RadialGradient::new(pool, long * 0.8, GradientStops::even(&wall));
    canvas.draw_rect(all, &Paint::new().shader(wall));
    if light.open < 0.01 {
        return;
    }
    let gap = size.height / 5.0;
    let middle = center(size);
    let (sin, cos) = light.angle.sin_cos();
    // Bands of light lie one gap apart, across the direction of the fall.
    for band in -7..=7_i8 {
        let away = f32::from(band).mul_add(gap, light.lean.y * 14.0);
        let at = Offset::new(sin.mul_add(away, middle.x), cos.mul_add(away, middle.y));
        // Many faint strokes make a soft edge.
        for soft in 0..8_u8 {
            let wide = f32::from(soft).mul_add(-0.07, 1.0) * gap * 0.86 * light.open;
            let reach = Offset::new(cos * long, -sin * long);
            let (from, to) = (at - reach, at + reach);
            let paint = stroke(fade(hex(0xff_e2_b0), 0.08), wide.max(0.5));
            canvas.draw_line(from, to, &paint);
        }
    }
    // The light is weaker away from the window.
    let dusk = [fade(hex(0x2c_1d_1b), 0.0), fade(hex(0x2c_1d_1b), 0.6)];
    let dusk = RadialGradient::new(pool, long * 0.8, GradientStops::even(&dusk));
    canvas.draw_rect(all, &Paint::new().shader(dusk));
    // The frame of the window.
    let post = light.lean.x.mul_add(10.0, size.width * 0.36);
    let (from, to) = (
        Offset::new(sin.mul_add(-long, post), -cos * 20.0),
        Offset::new(sin.mul_add(long * 0.2, post), size.height + 20.0),
    );
    for soft in 0..5_u8 {
        let paint = stroke(
            fade(hex(0x42_2f_2c), 0.16),
            f32::from(soft).mul_add(4.0, 8.0),
        );
        canvas.draw_line(from, to, &paint);
    }
}

impl From<WindowLight> for Widget {
    fn from(value: WindowLight) -> Self {
        let WindowLight { child, angle, open } = value;
        let angle = angle.to_radians();
        leaning(move |pointed| {
            let lean = pointed.map_or(Offset::ZERO, |pointed| pointed.share());
            let light = glide(open, open, Duration::from_millis(500), move |open: f32| {
                filling(Light { angle, open, lean }, draw)
            });
            Stack::new([
                Self::from(Positioned::fill(ClipRRect::new(0.0, light))),
                Center::new(child.clone()).into(),
            ])
            .into()
        })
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
