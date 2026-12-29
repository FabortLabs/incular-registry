# Dot grid spotlight

A grid of dots that light up around the pointer.

```sh
cargo incular add ncdai/dot_grid_spotlight
```

- Works with incular 0.1.6
- Also adds: drawing, pointer, theme

## Usage

```rust
use crate::ui::{ncdai::dot_grid_spotlight::DotGridSpotlight, theme::Theme};
use incular::prelude::*;

fn panel(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        let text = Center::new(Text::new(text).style(style));
        SizedBox::new().height(200.0).child(text).into()
    })
    .into()
}

pub fn preview() -> Widget {
    DotGridSpotlight::new(panel("Move the pointer here")).into()
}
```

## Examples

### In a colour

```rust
use crate::ui::{ncdai::dot_grid_spotlight::DotGridSpotlight, theme::Theme};
use incular::prelude::*;

fn panel(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        let text = Center::new(Text::new(text).style(style));
        SizedBox::new().height(200.0).child(text).into()
    })
    .into()
}

pub fn color() -> Widget {
    DotGridSpotlight::new(panel("In blue"))
        .light(Color::rgba(59, 130, 246, 255))
        .gap(16.0)
        .reach(180.0)
        .into()
}
```

## ui/ncdai/dot_grid_spotlight.rs

```rust
//! A grid of dots that light up around the pointer.

use super::super::{
    drawing::{behind, fade, middles},
    pointer::following,
    theme::Theme,
};
use incular::prelude::*;

/// The dots are behind `child`.
#[derive(Clone)]
pub struct DotGridSpotlight {
    child: Widget,
    gap: f32,
    reach: f32,
    light: Option<Color>,
}

impl DotGridSpotlight {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            gap: 12.0,
            reach: 128.0,
            light: None,
        }
    }

    /// From one dot to the next. Defaults to 12.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How far from the pointer dots light up. Defaults to 128.
    #[must_use]
    pub const fn reach(mut self, reach: f32) -> Self {
        self.reach = reach;
        self
    }

    /// The colour of the lit dots. Defaults to the theme's foreground.
    #[must_use]
    pub const fn light(mut self, light: Color) -> Self {
        self.light = Some(light);
        self
    }
}

#[derive(Clone, PartialEq)]
struct Dots {
    at: Option<Offset>,
    gap: f32,
    reach: f32,
    colors: [Color; 2],
}

fn draw(dots: &Dots, canvas: &mut Canvas, size: Size) {
    let [dim, light] = dots.colors;
    let gap = dots.gap.max(4.0);
    for x in middles(size.width, gap) {
        for y in middles(size.height, gap) {
            let near = dots.at.map_or(0.0, |at| {
                (1.0 - (at.x - x).hypot(at.y - y) / dots.reach.max(1.0)).max(0.0)
            });
            let color = if near > 0.0 {
                fade(light, near.mul_add(0.7, 0.3))
            } else {
                dim
            };
            canvas.draw_circle(Offset::new(x, y), near + 1.0, &Paint::new().color(color));
        }
    }
}

impl From<DotGridSpotlight> for Widget {
    fn from(value: DotGridSpotlight) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let value = value.clone();
            let light = value.light.unwrap_or(theme.foreground);
            following(move |at| {
                let dots = Dots {
                    at,
                    gap: value.gap,
                    reach: value.reach,
                    colors: [fade(theme.foreground, 0.16), light],
                };
                behind(value.child.clone(), dots, draw)
            })
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
