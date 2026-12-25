# Pixel trail

Squares that light up under the pointer and fade out behind it.

```sh
cargo incular add fancy/pixel_trail
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/trail, theme

## Usage

```rust
use crate::ui::{fancy::pixel_trail::PixelTrail, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    PixelTrail::new(area("Draw with the pointer")).into()
}

fn area(words: &'static str) -> Widget {
    Builder::new(move |context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        Container::new()
            .width(384.0)
            .height(192.0)
            .alignment(Alignment::CENTER)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(Text::new(words).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}
```

## Examples

### Dots

```rust
use crate::ui::{fancy::pixel_trail::PixelTrail, theme::{Theme, hex}};
use incular::{prelude::*, widgets::BuildContext};
use std::time::Duration;

pub fn dots() -> Widget {
    PixelTrail::new(area("Large and slow"))
        .size(40.0)
        .round(true)
        .color(hex(0x00f9_7316))
        .life(Duration::from_millis(1500))
        .into()
}

fn area(words: &'static str) -> Widget {
    Builder::new(move |context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        Container::new()
            .width(384.0)
            .height(192.0)
            .alignment(Alignment::CENTER)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(Text::new(words).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}
```

## ui/fancy/pixel_trail.rs

```rust
//! Squares that light up under the pointer and fade out behind it.

use super::{
    super::{drawing::fade, theme::Theme},
    trail::trail,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone)]
pub struct PixelTrail {
    area: Widget,
    size: f32,
    color: Option<Color>,
    life: Duration,
    round: bool,
}

impl PixelTrail {
    #[must_use]
    pub fn new(area: impl Into<Widget>) -> Self {
        Self {
            area: area.into(),
            size: 24.0,
            color: None,
            life: Duration::from_millis(700),
            round: false,
        }
    }

    /// The size of a square. Defaults to 24.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// Defaults to the primary colour.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How long a square takes to fade. Defaults to 700 ms.
    #[must_use]
    pub fn life(mut self, life: Duration) -> Self {
        self.life = life;
        self
    }

    /// Whether they are dots instead of squares.
    #[must_use]
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }
}

impl From<PixelTrail> for Widget {
    fn from(value: PixelTrail) -> Self {
        Builder::new(move |context| {
            let size = value.size;
            let color = value.color.unwrap_or_else(|| Theme::of(context).primary);
            let radius = if value.round { size / 2.0 } else { 0.0 };
            trail(
                value.area.clone(),
                value.life,
                move |last, at| {
                    let cell = |at: f32| (at / size).floor() * size;
                    let place = Offset::new(cell(at.x), cell(at.y));
                    (last != Some(place)).then_some(place)
                },
                move |_, phase| {
                    Container::new()
                        .width(size)
                        .height(size)
                        .decoration(
                            BoxDecoration::new()
                                .color(fade(color, 1.0 - phase))
                                .border_radius(BorderRadius::circular(radius)),
                        )
                        .into()
                },
            )
        })
        .into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
