# Gradient heading

Large text that is lighter towards the bottom.

```sh
cargo incular add cult/gradient_heading
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::cult::gradient_heading::GradientHeading;
use incular::prelude::*;

pub fn preview() -> Widget {
    GradientHeading::new("Copy it. Own it.").into()
}
```

## Examples

### Colours

```rust
use crate::ui::cult::gradient_heading::{GradientHeading, HeadingColor};
use incular::prelude::*;

pub fn colors() -> Widget {
    let colors = [HeadingColor::Pink, HeadingColor::Blue, HeadingColor::Sunset];
    let words = ["Written in Rust", "Drawn natively", "Yours to change"];
    let lines = colors.into_iter().zip(words);
    let lines = lines.map(|(color, text)| GradientHeading::new(text).color(color).size(32.0));
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}

/// Size
pub fn size() -> Widget {
    let sizes = [24.0, 36.0, 52.0];
    let lines = sizes.map(|size| GradientHeading::new("Heading").size(size));
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}
```

### Size

```rust
use crate::ui::cult::gradient_heading::GradientHeading;
use incular::prelude::*;

pub fn size() -> Widget {
    let sizes = [24.0, 36.0, 52.0];
    let lines = sizes.map(|size| GradientHeading::new("Heading").size(size));
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}
```

## ui/cult/gradient_heading.rs

```rust
//! Large text that is lighter towards the bottom.

use super::super::theme::{Theme, hex, mix};
use incular::{
    painting::{BlendMode, GradientStop, GradientStops, LinearGradient},
    prelude::*,
    widgets::ShaderMask,
};

/// The colours, from top to bottom.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HeadingColor {
    /// The text colour of the theme.
    #[default]
    Text,
    Pink,
    Blue,
    Sunset,
}

impl HeadingColor {
    fn colors(self, theme: &Theme) -> [Color; 2] {
        let end = mix(theme.foreground, theme.background, 45);
        match self {
            Self::Text => [theme.foreground, end],
            Self::Pink => [hex(0xdb_27_77), hex(0x9c_40_ff)],
            Self::Blue => [hex(0x25_63_eb), hex(0x08_91_b2)],
            Self::Sunset => [hex(0xdc_26_26), hex(0xd9_77_06)],
        }
    }
}

#[derive(Clone, Debug)]
pub struct GradientHeading {
    text: String,
    size: f32,
    color: HeadingColor,
    weight: FontWeight,
}

impl GradientHeading {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            color: HeadingColor::default(),
            weight: FontWeight::BOLD,
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn color(mut self, color: HeadingColor) -> Self {
        self.color = color;
        self
    }

    /// Defaults to bold.
    #[must_use]
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let colors = self.color.colors(theme);
        let style = Theme::title(Color::WHITE)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.25)
            .font_weight(self.weight);
        let text = Text::new(self.text.clone()).style(style);
        let shaded = ShaderMask::new(
            move |bounds: Rect| {
                let stops = [(0.3, colors[0]), (1.0, colors[1])];
                let stops = stops.map(|(offset, color)| GradientStop { offset, color });
                LinearGradient::new(
                    Offset::ZERO,
                    Offset::new(0.0, bounds.size.height),
                    GradientStops::new(stops.to_vec()),
                )
                .into()
            },
            text,
        )
        .blend_mode(BlendMode::SrcIn);
        Semantics::new(shaded).role(SemanticRole::Heading).into()
    }
}

impl From<GradientHeading> for Widget {
    fn from(value: GradientHeading) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
