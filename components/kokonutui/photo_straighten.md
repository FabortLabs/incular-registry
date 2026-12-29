# Photo straighten

Turns a crooked photo until it is level, under a grid.

```sh
cargo incular add kokonutui/photo_straighten
```

- Works with incular 0.1.6
- Also adds: button, drawing, pressable, theme

## Usage

```rust
use crate::ui::{
    drawing::filling, kokonutui::photo_straighten::PhotoStraighten, theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*, rendering::FillRule,
};
use std::sync::Arc;

pub fn preview() -> Widget {
    example(0.0)
}

fn example(degrees: f32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(degrees),
        |degrees, _| PhotoStraighten::new(hills(), Size::new(360.0, 230.0), degrees.clone()).into(),
    )
}

/// Hills by the sea, photographed at a slant.
fn hills() -> Widget {
    filling((), |(), canvas, size| {
        let all = Rect::from_origin_size(Offset::ZERO, size);
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            GradientStops::even(&[hex(0x0060_a5fa), hex(0x00fd_e68a)]),
        );
        canvas.draw_rect(all, &Paint::new().brush(sky));
        let mut shape = |points: &[(f32, f32)], color: Color| {
            let points: Vec<Offset> = points
                .iter()
                .map(|(x, y)| Offset::new(x * size.width, y * size.height))
                .collect();
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            let paint = Paint::new().color(color);
            canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
        };
        let hills = [
            (0.0, 0.7),
            (0.2, 0.42),
            (0.38, 0.6),
            (0.62, 0.3),
            (1.0, 0.6),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        shape(&hills, hex(0x0033_4155));
        shape(
            &[(0.0, 0.68), (1.0, 0.52), (1.0, 1.0), (0.0, 1.0)],
            hex(0x000e_7490),
        );
    })
}
```

## Examples

### Turned

```rust
use crate::ui::{
    drawing::filling, kokonutui::photo_straighten::PhotoStraighten, theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*, rendering::FillRule,
};
use std::sync::Arc;

pub fn turned() -> Widget {
    example(5.8)
}

fn example(degrees: f32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(degrees),
        |degrees, _| PhotoStraighten::new(hills(), Size::new(360.0, 230.0), degrees.clone()).into(),
    )
}

/// Hills by the sea, photographed at a slant.
fn hills() -> Widget {
    filling((), |(), canvas, size| {
        let all = Rect::from_origin_size(Offset::ZERO, size);
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            GradientStops::even(&[hex(0x0060_a5fa), hex(0x00fd_e68a)]),
        );
        canvas.draw_rect(all, &Paint::new().brush(sky));
        let mut shape = |points: &[(f32, f32)], color: Color| {
            let points: Vec<Offset> = points
                .iter()
                .map(|(x, y)| Offset::new(x * size.width, y * size.height))
                .collect();
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            let paint = Paint::new().color(color);
            canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
        };
        let hills = [
            (0.0, 0.7),
            (0.2, 0.42),
            (0.38, 0.6),
            (0.62, 0.3),
            (1.0, 0.6),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        shape(&hills, hex(0x0033_4155));
        shape(
            &[(0.0, 0.68), (1.0, 0.52), (1.0, 1.0), (0.0, 1.0)],
            hex(0x000e_7490),
        );
    })
}
```

## ui/kokonutui/photo_straighten.rs

```rust
//! Turns a crooked photo until it is level, under a grid.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{fade, filling, middles, stroke},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};

/// The photo grows as it turns, so that no corner is ever empty.
#[derive(Clone)]
pub struct PhotoStraighten {
    photo: Widget,
    size: Size,
    degrees: Signal<f32>,
    most: f32,
}

/// The width of a degree on the scale.
const DEGREE: f32 = 9.0;

/// How much larger a photo must be when it is turned.
#[must_use]
pub fn cover(size: Size, degrees: f32) -> f32 {
    let (sin, cos) = degrees.to_radians().abs().sin_cos();
    let wide = (size.height / size.width).mul_add(sin, cos);
    let high = (size.width / size.height).mul_add(sin, cos);
    wide.max(high)
}

impl PhotoStraighten {
    /// `photo` fills the `size`.
    #[must_use]
    pub fn new(photo: impl Into<Widget>, size: Size, degrees: Signal<f32>) -> Self {
        Self {
            photo: photo.into(),
            size,
            degrees,
            most: 20.0,
        }
    }

    /// How far it can be turned either way. Defaults to 20 degrees.
    #[must_use]
    pub const fn most(mut self, most: f32) -> Self {
        self.most = most;
        self
    }

    fn turn(&self, by: f32) {
        let most = self.most;
        self.degrees
            .update(|at| *at = (*at + by).clamp(-most, most));
    }

    fn scale(&self, theme: &Theme) -> Widget {
        let degrees = self.degrees.get();
        let (keys, more, less, drag) = (self.clone(), self.clone(), self.clone(), self.clone());
        let ticks = Ticks {
            degrees,
            most: self.most,
            color: theme.foreground,
        };
        let value = format!("{degrees:.1} degrees");
        let scale = Pressable::new("Angle", move |_, _| filling(ticks, draw))
            .radius(theme.radius)
            .semantics(move |semantics| {
                let (more, less) = (more.clone(), less.clone());
                semantics
                    .role(SemanticRole::Slider)
                    .value(value.clone())
                    .on_increase(move || more.turn(0.5))
                    .on_decrease(move || less.turn(-0.5))
            })
            .on_key(move |event| {
                let by = match event.code {
                    Code::ArrowLeft | Code::ArrowDown => -0.5,
                    Code::ArrowRight | Code::ArrowUp => 0.5,
                    Code::PageDown => -5.0,
                    Code::PageUp => 5.0,
                    _ => return false,
                };
                keys.turn(by);
                true
            });
        let scale = GestureDetector::new(scale)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_update(move |event| drag.turn(-event.delta.x / DEGREE));
        SizedBox::new()
            .width(self.size.width)
            .height(40.0)
            .child(scale)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let degrees = self.degrees.get();
        let photo = Transform::scale(cover(self.size, degrees), self.photo.clone());
        let photo = Transform::rotation(degrees.to_radians(), photo);
        let grid = filling((), |(), canvas, size| {
            let line = stroke(Color::rgba(255, 255, 255, 130), 1.0);
            for x in middles(size.width, size.width / 6.0) {
                canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &line);
            }
            for y in middles(size.height, size.height / 4.0) {
                canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &line);
            }
        });
        let photo = Stack::new([
            Positioned::fill(photo),
            Positioned::fill(IgnorePointer::new(grid)),
        ]);
        let photo = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(ClipRRect::new(BorderRadius::circular(theme.radius), photo));
        let reset = self.degrees.clone();
        let reset = Button::new("Level")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .enabled(degrees.abs() > 0.01)
            .on_press(move || {
                reset.set(0.0);
            });
        let said = Text::new(format!("{degrees:.1}°")).style(Theme::label(theme.foreground));
        let foot = Row::new([
            Widget::from(Expanded::new(ExcludeSemantics::new(said))),
            reset.into(),
        ]);
        let foot = SizedBox::new().width(self.size.width).child(foot);
        Column::new([Widget::from(photo), self.scale(theme), foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0)
            .into()
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Ticks {
    degrees: f32,
    most: f32,
    color: Color,
}

fn draw(ticks: &Ticks, canvas: &mut Canvas, size: Size) {
    let middle = size.width / 2.0;
    for x in middles(ticks.most.mul_add(2.0, 1.0), 1.0) {
        let degree = x - 0.5 - ticks.most;
        let at = (degree - ticks.degrees).mul_add(DEGREE, middle);
        let away = ((at - middle) / middle).abs();
        if away >= 1.0 {
            continue;
        }
        let long = if degree.rem_euclid(5.0) < 0.5 {
            16.0
        } else {
            9.0
        };
        let color = fade(ticks.color, (1.0 - away) * 0.7);
        let line = stroke(color, 1.2);
        canvas.draw_line(Offset::new(at, 6.0), Offset::new(at, 6.0 + long), &line);
    }
    let here = stroke(ticks.color, 2.5);
    canvas.draw_line(Offset::new(middle, 3.0), Offset::new(middle, 30.0), &here);
}

impl From<PhotoStraighten> for Widget {
    fn from(value: PhotoStraighten) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
