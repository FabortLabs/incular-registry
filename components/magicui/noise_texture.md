# Noise texture

Fine grain, like that of film or paper.

```sh
cargo incular add magicui/noise_texture
```

- Works with incular 0.1.6
- Also adds: drawing

## Usage

```rust
use crate::ui::{magicui::noise_texture::NoiseTexture, theme::hex};
use incular::{
    config::StackFit, painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = Container::new().background(LinearGradient::new(
        Offset::ZERO,
        Offset::new(480.0, 300.0),
        GradientStops::even(&[hex(0xf9_73_15), hex(0x7c_3a_ed)]),
    ));
    Stack::new([Widget::from(sky), NoiseTexture::new().opacity(0.5).into()])
        .fit(StackFit::Expand)
        .into()
}
```

## ui/magicui/noise_texture.rs

```rust
//! Fine grain, like that of film or paper.

use super::super::drawing::filling;
use incular::{image::ImageHandle, painting::CanvasImagePaint, prelude::*};
use std::rc::Rc;

/// Fills its parent, which must bound it. Put it over a picture or a gradient
/// in a `Stack`; it lets the pointer through.
#[derive(Clone, Copy, Debug)]
pub struct NoiseTexture {
    opacity: f32,
    color: Color,
}

impl Default for NoiseTexture {
    fn default() -> Self {
        Self::new()
    }
}

impl NoiseTexture {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            opacity: 0.2,
            color: Color::rgba(128, 128, 128, 255),
        }
    }

    /// From 0, which shows nothing, to 1.
    #[must_use]
    pub const fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// The colour of the grain.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

/// The width and height of the piece that repeats.
const TILE: u32 = 128;

/// Grain that has no pattern to see. The same every time.
fn grain(color: Color) -> Option<ImageHandle> {
    let mut state = 0x9e37_79b9_u32;
    let pixels: Rc<[u8]> = (0..TILE * TILE)
        .flat_map(|_| {
            // Xorshift, by George Marsaglia.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let [alpha, ..] = state.to_be_bytes();
            [color.red, color.green, color.blue, alpha]
        })
        .collect();
    ImageHandle::from_rgba8(TILE, TILE, pixels.to_vec()).ok()
}

#[derive(PartialEq)]
struct Grain {
    tile: Option<ImageHandle>,
    opacity: f32,
}

fn draw(grain: &Grain, canvas: &mut Canvas, size: Size) {
    let Some(tile) = &grain.tile else { return };
    let places = |end: f32| {
        (0_u16..)
            .map(|index| f32::from(index) * 128.0)
            .take_while(move |place| *place < end)
    };
    for y in places(size.height) {
        for x in places(size.width) {
            let paint = CanvasImagePaint {
                opacity: grain.opacity,
                ..CanvasImagePaint::default()
            };
            canvas.draw_image(tile.clone(), Offset::new(x, y), paint);
        }
    }
}

impl From<NoiseTexture> for Widget {
    fn from(value: NoiseTexture) -> Self {
        Self::with_mounted_value(
            move || grain(value.color),
            move |tile, _| {
                let grain = Grain {
                    tile: tile.clone(),
                    opacity: value.opacity,
                };
                IgnorePointer::new(ClipRect::new(filling(grain, draw))).into()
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
