# Certificate

A certificate, with its fine lines and its seal.

```sh
cargo incular add smoothui/certificate
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::smoothui::certificate::Certificate;
use incular::prelude::*;

pub fn preview() -> Widget {
    Certificate::new(
        "Certificate of completion",
        "Amara Osei",
        "Has finished the course in sailing by the stars",
    )
    .issued("Harbour School", "14 March 2026")
    .into()
}
```

## Examples

### Another colour

```rust
use crate::ui::smoothui::certificate::Certificate;
use incular::prelude::*;

pub fn color() -> Widget {
    Certificate::new("First place", "Jun Watanabe", "City run, ten kilometres")
        .issued("Riverside Club", "2 May 2026")
        .color(Color::rgba(17, 94, 89, 255))
        .into()
}
```

## ui/smoothui/certificate.rs

```rust
//! A certificate, with its fine lines and its seal.

use super::super::{
    drawing::{behind, bounds, center, drawing, fade, middles, stroke},
    letters::run,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule, text::FontStyle};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

/// The seal is pressed onto it when it appears.
#[derive(Clone, Debug)]
pub struct Certificate {
    title: String,
    name: String,
    note: String,
    issuer: String,
    date: String,
    color: Color,
}

impl Certificate {
    #[must_use]
    pub fn new(title: impl Into<String>, name: impl Into<String>, note: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            name: name.into(),
            note: note.into(),
            issuer: String::new(),
            date: String::new(),
            color: hex(0x00b4_5309),
        }
    }

    /// Who gave it and when.
    #[must_use]
    pub fn issued(mut self, issuer: impl Into<String>, date: impl Into<String>) -> Self {
        self.issuer = issuer.into();
        self.date = date.into();
        self
    }

    /// The colour of the lines and the seal.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

#[derive(PartialEq)]
struct Ink(Color);

/// Two waves around the paper that cross each other.
fn draw_lines(ink: &Ink, canvas: &mut Canvas, size: Size) {
    let line = stroke(fade(ink.0, 0.55), 0.8);
    let (wide, high) = (size.width - 24.0, size.height - 24.0);
    let around = (wide + high) * 2.0;
    let waves = (around / 14.0).round();
    let place = |along: f32| {
        let (x, y, out) = if along < wide {
            (along, 0.0, Offset::new(0.0, 1.0))
        } else if along < wide + high {
            (wide, along - wide, Offset::new(-1.0, 0.0))
        } else if along < 2.0_f32.mul_add(wide, high) {
            (
                2.0_f32.mul_add(wide, high) - along,
                high,
                Offset::new(0.0, -1.0),
            )
        } else {
            (0.0, around - along, Offset::new(1.0, 0.0))
        };
        (Offset::new(x + 12.0, y + 12.0), out)
    };
    for turn in [0.0, TAU / 4.0, TAU / 2.0, TAU * 0.75] {
        let mut points = Vec::new();
        for step in middles(around, 2.0) {
            let (at, out) = place(step);
            let wave = (step / around * waves).mul_add(TAU, turn).sin() * 4.0;
            points.push(Offset::new(
                out.x.mul_add(wave, at.x),
                out.y.mul_add(wave, at.y),
            ));
        }
        let mut path = Path::builder();
        path.add_polygon(&points, true);
        canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
    }
    canvas.draw_rect(bounds(size, 22.0), &stroke(fade(ink.0, 0.8), 1.0));
}

fn draw_seal(ink: &Ink, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let radius = size.width / 2.0;
    let place = |angle: f32, far: f32| {
        Offset::new(
            angle.cos().mul_add(far, middle.x),
            angle.sin().mul_add(far, middle.y),
        )
    };
    let edge: Vec<Offset> = (0..48_u16)
        .map(|step| {
            let far = if step % 2 == 0 { radius } else { radius * 0.92 };
            place(f32::from(step) / 48.0 * TAU, far)
        })
        .collect();
    let mut path = Path::builder();
    path.add_polygon(&edge, true);
    let fill = Paint::new().color(ink.0);
    canvas.draw_path(Arc::new(path.build()), &fill, FillRule::NonZero);
    let light = stroke(fade(Color::WHITE, 0.75), 1.2);
    canvas.draw_circle(middle, radius * 0.76, &light);
    let star: Vec<Offset> = (0..10_u16)
        .map(|step| {
            let far = if step % 2 == 0 { 0.5 } else { 0.21 };
            place(
                f32::from(step).mul_add(TAU / 10.0, -TAU / 4.0),
                radius * far,
            )
        })
        .collect();
    let mut path = Path::builder();
    path.add_polygon(&star, true);
    let white = Paint::new().color(fade(Color::WHITE, 0.9));
    canvas.draw_path(Arc::new(path.build()), &white, FillRule::NonZero);
}

impl From<Certificate> for Widget {
    fn from(value: Certificate) -> Self {
        // Paper stays light in a dark theme.
        let (ink, soft) = (hex(0x001c_1917), hex(0x0057_534e));
        let line = |text: &str, style: TextStyle| {
            Text::new(text.to_owned())
                .style(style)
                .align(TextAlign::Center)
        };
        let words = Column::new([
            line(&value.title, Theme::label(value.color)),
            line(
                &value.name,
                Theme::title(ink)
                    .font_size(28.0)
                    .line_height_absolute(36.0)
                    .font_style(FontStyle::Italic),
            ),
            line(&value.note, Theme::small(soft)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        let side = |text: &str, align| {
            let text = Text::new(text.to_owned()).style(Theme::small(soft));
            Expanded::new(text.align(align))
        };
        let color = value.color;
        let seal = run(1.0, Duration::from_millis(700), move |phase| {
            let down = ((phase - 0.4) / 0.6).clamp(0.0, 1.0);
            let seal = drawing(Size::new(56.0, 56.0), Ink(color), draw_seal);
            let seal = Transform::scale((1.0 - down).mul_add(0.9, 1.0), seal);
            Opacity::new((down * 2.0).min(1.0), seal).into()
        });
        let foot = Row::new([
            Self::from(side(&value.issuer, TextAlign::Start)),
            seal,
            side(&value.date, TextAlign::End).into(),
        ]);
        let all = Column::new([Self::from(Expanded::new(Center::new(words))), foot.into()]);
        let paper = behind(
            Padding::new(EdgeInsets::all(36.0), all),
            Ink(value.color),
            draw_lines,
        );
        Container::new()
            .width(400.0)
            .height(270.0)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x00ff_fbeb))
                    .box_shadow(Theme::elevation()),
            )
            .child(paper)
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
