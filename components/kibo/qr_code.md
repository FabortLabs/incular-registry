# Qr code

A QR code, drawn on the spot from any text.

```sh
cargo incular add kibo/qr_code
```

- Works with incular 0.1.6
- Also adds: drawing, kibo/qr_matrix, letters, theme

## Usage

```rust
use crate::ui::{alert::Alert, kibo::qr_code::QrCode};
use incular::prelude::*;

pub fn preview() -> Widget {
    match QrCode::new("https://incular.dev") {
        Ok(code) => code.label("Link to Incular").into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}
```

## Examples

### Dots in colour

```rust
use crate::ui::{alert::Alert, kibo::qr_code::QrCode};
use incular::prelude::*;

pub fn round() -> Widget {
    use crate::ui::theme::hex;
    match QrCode::new("https://incular.dev") {
        Ok(code) => code
            .round(true)
            .colors(hex(0x1e_3a_8a), hex(0xef_f6_ff))
            .into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}
```

### With a mark

More of the code is there to correct errors, so it can still be read.

```rust
use crate::ui::{alert::Alert, kibo::qr_code::QrCode};
use incular::prelude::*;

pub fn mark() -> Widget {
    use crate::ui::{icons::lucide, kibo::qr_code::Correction, vector::vector};
    match QrCode::with_correction("https://incular.dev", Correction::High) {
        Ok(code) => code
            .size(220.0)
            .middle(vector(lucide::ROCKET, 28.0, Color::BLACK))
            .into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}
```

Its icons: `cargo incular add icons/lucide/rocket`

## ui/kibo/qr_code.rs

```rust
//! A QR code, drawn on the spot from any text.

use super::super::{drawing::drawing, letters::position, theme::Theme};
use super::qr_matrix::QrMatrix;
use incular::prelude::*;
use std::rc::Rc;

pub use super::qr_matrix::{Correction, TooLong};

/// Phones read dark squares on a light ground best, so it is that in a dark
/// theme too, unless you give it colours.
#[derive(Clone)]
pub struct QrCode {
    label: String,
    matrix: Rc<QrMatrix>,
    size: f32,
    dark: Color,
    light: Color,
    round: bool,
    middle: Option<Widget>,
}

impl QrCode {
    /// A code that holds `text`, such as a link.
    ///
    /// # Errors
    ///
    /// [`TooLong`] when `text` has more than about 2,300 bytes.
    pub fn new(text: &str) -> Result<Self, TooLong> {
        Self::with_correction(text, Correction::default())
    }

    /// A code that can be read with more or less of it covered.
    ///
    /// # Errors
    ///
    /// [`TooLong`] when `text` has more than about 1,200 to 2,900 bytes, by
    /// correction.
    pub fn with_correction(text: &str, correction: Correction) -> Result<Self, TooLong> {
        Ok(Self {
            label: format!("QR code: {text}"),
            matrix: Rc::new(QrMatrix::new(text, correction)?),
            size: 180.0,
            dark: Color::BLACK,
            light: Color::WHITE,
            round: false,
            middle: None,
        })
    }

    /// What it is for, read out in place of its text.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The width and height, with the light edge.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colours of the squares and of the ground.
    #[must_use]
    pub fn colors(mut self, dark: Color, light: Color) -> Self {
        self.dark = dark;
        self.light = light;
        self
    }

    /// Draws dots in place of squares, but for those in the corners.
    #[must_use]
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// A mark over the middle, a fifth of the size. Use
    /// [`Correction::High`], so that the code can still be read.
    #[must_use]
    pub fn middle(mut self, middle: impl Into<Widget>) -> Self {
        self.middle = Some(middle.into());
        self
    }
}

#[derive(PartialEq)]
struct Drawn {
    matrix: Rc<QrMatrix>,
    dark: Color,
    round: bool,
}

/// How many squares wide the light edge is.
const EDGE: f32 = 3.0;

fn draw(code: &Drawn, canvas: &mut Canvas, size: Size) {
    let count = code.matrix.size();
    let each = size.width / 2.0_f32.mul_add(EDGE, position(count));
    let paint = Paint::new().color(code.dark);
    let place = |column: usize, row: usize| {
        Offset::new(
            (position(column) + EDGE) * each,
            (position(row) + EDGE) * each,
        )
    };
    for row in 0..count {
        let mut column = 0;
        while column < count {
            if !code.matrix.is_dark(column, row) {
                column += 1;
                continue;
            }
            let at = place(column, row);
            // The squares in the corners stay whole: readers look for them.
            let near = |at: usize| at < 8;
            let far = |at: usize| at + 8 >= count;
            let corner = near(row) && (near(column) || far(column)) || far(row) && near(column);
            if code.round && !corner {
                let middle = Offset::new(at.x + each / 2.0, at.y + each / 2.0);
                canvas.draw_circle(middle, each * 0.5, &paint);
                column += 1;
                continue;
            }
            // Squares beside each other are one, so that no line is between.
            let end = (column..count)
                .find(|column| !code.matrix.is_dark(*column, row))
                .unwrap_or(count);
            let wide = Size::new(position(end - column) * each, each + 0.25);
            canvas.draw_rect(Rect::from_origin_size(at, wide), &paint);
            column = end;
        }
    }
}

impl From<QrCode> for Widget {
    fn from(value: QrCode) -> Self {
        Builder::new(move |context| {
            let radius = Theme::of(context).radius;
            let drawn = Drawn {
                matrix: value.matrix.clone(),
                dark: value.dark,
                round: value.round,
            };
            let code = drawing(Size::new(value.size, value.size), drawn, draw);
            let middle = value.middle.clone().map(|middle| {
                let part = value.size / 5.0;
                let middle = Container::new()
                    .width(part)
                    .height(part)
                    .color(value.light)
                    .alignment(Alignment::CENTER)
                    .child(middle);
                Positioned::fill(Center::new(middle)).into()
            });
            let ground = BoxDecoration::new()
                .color(value.light)
                .border_radius(BorderRadius::circular(radius));
            let code = Stack::new(std::iter::once(code).chain(middle));
            Semantics::new(Container::new().decoration(ground).child(code))
                .role(SemanticRole::Image)
                .label(value.label.clone())
                .into()
        })
        .into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
