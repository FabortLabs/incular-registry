# Color swatch

A sample of a colour.

```sh
cargo incular add diceui/color_swatch
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{diceui::color_swatch::ColorSwatch, theme::hex};
use incular::prelude::*;

fn row(swatches: impl IntoIterator<Item = ColorSwatch>) -> Widget {
    Row::new(swatches)
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0)
        .into()
}

pub fn preview() -> Widget {
    let colors = [
        ("Red", 0xef_44_44),
        ("Amber", 0xf5_9e_0b),
        ("Green", 0x22_c5_5e),
        ("Blue", 0x3b_82_f6),
        ("Violet", 0x8b_5c_f6),
    ];
    row(colors.map(|(name, color)| ColorSwatch::new(name, Some(hex(color)))))
}
```

## Examples

### See-through

```rust
use crate::ui::diceui::color_swatch::ColorSwatch;
use incular::prelude::*;

fn row(swatches: impl IntoIterator<Item = ColorSwatch>) -> Widget {
    Row::new(swatches)
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0)
        .into()
}

pub fn see_through() -> Widget {
    let lights = [(255, "Whole"), (170, "Two thirds"), (85, "One third")];
    row(lights.map(|(light, name)| {
        ColorSwatch::new(
            format!("Blue, {name}"),
            Some(Color::rgba(59, 130, 246, light)),
        )
        .size(48.0)
    }))
}
```

### No colour

```rust
use crate::ui::diceui::color_swatch::ColorSwatch;
use incular::prelude::*;

pub fn none() -> Widget {
    ColorSwatch::new("No colour", None).size(48.0).into()
}
```

### Sizes

```rust
use crate::ui::{diceui::color_swatch::ColorSwatch, theme::hex};
use incular::prelude::*;

fn row(swatches: impl IntoIterator<Item = ColorSwatch>) -> Widget {
    Row::new(swatches)
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0)
        .into()
}

pub fn sizes() -> Widget {
    let sizes = [20.0, 32.0, 48.0, 64.0];
    row(sizes.map(|size| ColorSwatch::new("Violet", Some(hex(0x8b_5c_f6))).size(size)))
}
```

## ui/diceui/color_swatch.rs

```rust
//! A sample of a colour.

use super::super::{drawing::filling, theme::Theme};
use incular::prelude::*;

/// A colour that can be seen through is over a pattern of squares.
#[derive(Clone)]
pub struct ColorSwatch {
    label: String,
    color: Option<Color>,
    size: f32,
}

impl ColorSwatch {
    /// `label` is the name of the colour. Without a colour, a line crosses the
    /// swatch.
    #[must_use]
    pub fn new(label: impl Into<String>, color: Option<Color>) -> Self {
        Self {
            label: label.into(),
            color,
            size: 32.0,
        }
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

#[derive(PartialEq)]
struct Sample(Option<Color>);

fn draw(sample: &Sample, canvas: &mut Canvas, size: Size) {
    const SQUARE: f32 = 6.0;
    let whole = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(whole, &Paint::new().color(Color::WHITE));
    let Some(color) = sample.0 else {
        let red = Paint::new()
            .color(Color::rgba(220, 38, 38, 255))
            .stroke()
            .stroke_width(1.5);
        let (from, to) = (Offset::new(0.0, size.height), Offset::new(size.width, 0.0));
        canvas.draw_line(from, to, &red);
        return;
    };
    let grey = Paint::new().color(Color::rgba(200, 200, 200, 255));
    let places = |length: f32| {
        (0_u16..)
            .map(|index| (index, f32::from(index) * SQUARE))
            .take_while(move |(_, at)| *at < length)
    };
    for (row, y) in places(size.height) {
        for (_, x) in places(size.width).filter(|(column, _)| (column + row) % 2 == 0) {
            let square = Rect::from_origin_size(Offset::new(x, y), Size::new(SQUARE, SQUARE));
            canvas.draw_rect(square, &grey);
        }
    }
    canvas.draw_rect(whole, &Paint::new().color(color));
}

impl From<ColorSwatch> for Widget {
    fn from(value: ColorSwatch) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let radius = BorderRadius::circular((theme.radius - 2.0).min(value.size / 4.0));
            let swatch = Container::new()
                .width(value.size)
                .height(value.size)
                .foreground_decoration(
                    BoxDecoration::new()
                        .border(Border::new(1.0, theme.border))
                        .border_radius(radius),
                )
                .child(ClipRRect::new(radius, filling(Sample(value.color), draw)));
            Semantics::new(swatch)
                .role(SemanticRole::Image)
                .label(value.label.clone())
                .into()
        })
        .into()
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
```
