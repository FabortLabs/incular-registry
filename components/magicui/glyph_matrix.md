# Glyph matrix

A field of characters that change, here and there.

```sh
cargo incular add magicui/glyph_matrix
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme, timer

## Usage

```rust
use crate::ui::magicui::glyph_matrix::GlyphMatrix;
use incular::prelude::*;

pub fn preview() -> Widget {
    GlyphMatrix::new().into()
}
```

## Examples

### Zeros and ones

```rust
use crate::ui::{magicui::glyph_matrix::GlyphMatrix, theme::hex};
use incular::prelude::*;

pub fn binary() -> Widget {
    GlyphMatrix::new()
        .glyphs("01")
        .color(hex(0x22_c5_5e))
        .fades(false)
        .into()
}
```

## ui/magicui/glyph_matrix.rs

```rust
//! A field of characters that change, here and there.

use super::super::{
    drawing::{fade, scatter},
    letters::letters,
    motion::step,
    theme::Theme,
    timer::every,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
    widgets::{ExcludeSemantics, LayoutBuilder, OverflowBox},
};
use std::{rc::Rc, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Debug)]
pub struct GlyphMatrix {
    glyphs: String,
    color: Option<Color>,
    period: Duration,
    fades: bool,
}

impl Default for GlyphMatrix {
    fn default() -> Self {
        Self::new()
    }
}

impl GlyphMatrix {
    #[must_use]
    pub fn new() -> Self {
        Self {
            glyphs: "01+-*/=<>#%&$@".into(),
            color: None,
            period: Duration::from_millis(120),
            fades: true,
        }
    }

    /// The characters to pick from.
    #[must_use]
    pub fn glyphs(mut self, glyphs: impl Into<String>) -> Self {
        self.glyphs = glyphs.into();
        self
    }

    /// The default is the colour of quiet text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The time from change to change.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// Whether the lower rows are fainter.
    #[must_use]
    pub const fn fades(mut self, fades: bool) -> Self {
        self.fades = fades;
        self
    }
}

const CELL: Size = Size {
    width: 12.0,
    height: 18.0,
};

fn cells(end: f32, each: f32) -> impl Iterator<Item = u16> {
    (0_u16..).take_while(move |index| f32::from(*index) * each < end)
}

fn field(glyphs: &Rc<[String]>, color: Color, fades: bool, turn: u16, size: Size) -> Widget {
    let rows = cells(size.height, CELL.height).map(|row| {
        let depth = f32::from(row) * CELL.height / size.height.max(1.0);
        let light = if fades { 1.0 - depth } else { 1.0 };
        let glyphs = cells(size.width, CELL.width).map(|column| {
            let seed = row.wrapping_mul(251).wrapping_add(column);
            // Each one changes at its own turns, one in ten at a time.
            let own = turn.wrapping_add(seed.wrapping_mul(7)) / 10;
            let (picked, _) = step(scatter(seed ^ own.wrapping_mul(97)), glyphs.len());
            let glyph = glyphs.get(picked).cloned().unwrap_or_default();
            let color = fade(
                color,
                light * scatter(seed ^ own ^ 0x5a5a).mul_add(0.8, 0.1),
            );
            TextSpan::new(glyph).style(style(color))
        });
        RichText::new(TextSpan::empty().style(style(color)).children(glyphs))
            .max_lines(Some(1))
            .into()
    });
    Column::new(rows.collect::<Vec<Widget>>())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .main_axis_size(MainAxisSize::Min)
        .into()
}

fn style(color: Color) -> TextStyle {
    let text = Theme::mono(Theme::small(color))
        .font_size(13.0)
        .height(Some(CELL.height / 13.0));
    // As wide as a cell, whatever the font is.
    text.letter_spacing(13.0f32.mul_add(-0.6, CELL.width))
}

impl From<GlyphMatrix> for Widget {
    fn from(value: GlyphMatrix) -> Self {
        let glyphs: Rc<[String]> = letters(&value.glyphs).into();
        Self::with_mounted_value(
            || (Signal::new(0_u16), Signal::new(true)),
            move |(turn, running), context| {
                let color = value
                    .color
                    .unwrap_or_else(|| Theme::of(context).muted_foreground);
                let (shown, glyphs, fades) = (turn.clone(), glyphs.clone(), value.fades);
                let matrix = LayoutBuilder::new(move |_, constraints| {
                    let (glyphs, shown, size) =
                        (glyphs.clone(), shown.clone(), constraints.biggest());
                    let rows =
                        Builder::new(move |_| field(&glyphs, color, fades, shown.get(), size));
                    let loose = OverflowBox::new(rows)
                        .alignment(Alignment::TOP_LEFT)
                        .max_width(f32::INFINITY)
                        .max_height(f32::INFINITY);
                    ClipRect::new(loose).into()
                });
                let matrix: Self = ExcludeSemantics::new(matrix).into();
                if context.disable_animations() {
                    return matrix;
                }
                let next = turn.clone();
                let tick = move || next.update(|turn| *turn = turn.wrapping_add(1));
                every(value.period, running.clone(), tick, matrix)
            },
        )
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
