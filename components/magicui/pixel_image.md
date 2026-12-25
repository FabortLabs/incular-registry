# Pixel image

A picture that comes in square by square.

```sh
cargo incular add magicui/pixel_image
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::{magicui::pixel_image::PixelImage, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sunset = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 220.0),
        GradientStops::even(&[hex(0x31_2e_81), hex(0xdb_27_77), hex(0xfb_92_3c)]),
    );
    let picture = Container::new()
        .width(330.0)
        .height(220.0)
        .background(sunset);
    PixelImage::new(picture).into()
}
```

## ui/magicui/pixel_image.rs

```rust
//! A picture that comes in square by square.

use super::super::{
    drawing::{fade, over, scatter},
    letters::run,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone)]
pub struct PixelImage {
    picture: Widget,
    columns: u8,
    rows: u8,
    duration: Duration,
}

impl PixelImage {
    /// `picture` is an image, or anything else with a size of its own.
    #[must_use]
    pub fn new(picture: impl Into<Widget>) -> Self {
        Self {
            picture: picture.into(),
            columns: 8,
            rows: 6,
            duration: Duration::from_millis(1600),
        }
    }

    /// How many squares there are, at least one each way.
    #[must_use]
    pub fn grid(mut self, columns: u8, rows: u8) -> Self {
        self.columns = columns.max(1);
        self.rows = rows.max(1);
        self
    }

    /// How long all of it takes.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

#[derive(PartialEq)]
struct Cover {
    phase: f32,
    columns: u8,
    rows: u8,
    color: Color,
}

fn draw(cover: &Cover, canvas: &mut Canvas, size: Size) {
    /// The part of the time that one square takes.
    const OWN: f32 = 0.35;
    if cover.phase >= 1.0 {
        return;
    }
    let cell = Size::new(
        size.width / f32::from(cover.columns),
        size.height / f32::from(cover.rows),
    );
    let cells = (0..cover.rows).flat_map(|row| (0..cover.columns).map(move |column| (column, row)));
    for ((column, row), seed) in cells.zip((0_u16..=u16::MAX).cycle()) {
        let start = scatter(seed) * (1.0 - OWN);
        let left = 1.0 - ((cover.phase - start) / OWN).clamp(0.0, 1.0);
        let corner = Offset::new(f32::from(column) * cell.width, f32::from(row) * cell.height);
        // Half a pixel more, so that no line shows between two.
        let square = Rect::from_origin_size(corner, Size::new(cell.width + 0.5, cell.height + 0.5));
        canvas.draw_rect(square, &Paint::new().color(fade(cover.color, left)));
    }
}

impl From<PixelImage> for Widget {
    fn from(value: PixelImage) -> Self {
        Builder::new(move |context| {
            let color = Theme::of(context).background;
            let value = value.clone();
            run(1.0, value.duration, move |phase| {
                let cover = Cover {
                    phase,
                    columns: value.columns,
                    rows: value.rows,
                    color,
                };
                over(value.picture.clone(), cover, draw)
            })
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
