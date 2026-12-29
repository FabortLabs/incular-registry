# Folding atlas

A picture that folds up like a map.

```sh
cargo incular add smoothui/folding_atlas
```

- Works with incular 0.1.6
- Also adds: motion, pressable

## Usage

```rust
use crate::ui::{smoothui::folding_atlas::FoldingAtlas, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    atlas(true)
}

fn atlas(open: bool) -> Widget {
    FoldingAtlas::new("Map of the bay", map(), Signal::new(open)).into()
}

/// A bay with an island, some depths and a route.
fn map() -> Widget {
    use crate::ui::drawing::{dashes, filling, stroke};
    filling((), |(), canvas, size| {
        let at = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().color(hex(0xdc_ef_f5)));
        for depth in 1..=5_u8 {
            let deep = f32::from(depth);
            let line = stroke(hex(0x9c_c9_da), 1.0);
            canvas.draw_circle(at(0.62, 0.45), deep.mul_add(24.0, 26.0), &line);
        }
        let land = Paint::new().color(hex(0xe9_dc_b4));
        let shore = stroke(hex(0xa3_8f_55), 1.5);
        for (x, y, radius) in [(0.02, 1.0, 110.0), (0.62, 0.45, 34.0), (0.95, 0.0, 60.0)] {
            canvas.draw_circle(at(x, y), radius, &land);
            canvas.draw_circle(at(x, y), radius, &shore);
        }
        let route = [at(0.2, 0.6), at(0.38, 0.3), at(0.7, 0.2), at(0.82, 0.24)];
        for [from, to] in dashes(&route, 7.0, 5.0) {
            canvas.draw_line(from, to, &stroke(hex(0xb9_1c_1c), 2.0));
        }
    })
}
```

## Examples

### Folded

```rust
use crate::ui::{smoothui::folding_atlas::FoldingAtlas, theme::hex};
use incular::prelude::*;

pub fn folded() -> Widget {
    atlas(false)
}

fn atlas(open: bool) -> Widget {
    FoldingAtlas::new("Map of the bay", map(), Signal::new(open)).into()
}

/// A bay with an island, some depths and a route.
fn map() -> Widget {
    use crate::ui::drawing::{dashes, filling, stroke};
    filling((), |(), canvas, size| {
        let at = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().color(hex(0xdc_ef_f5)));
        for depth in 1..=5_u8 {
            let deep = f32::from(depth);
            let line = stroke(hex(0x9c_c9_da), 1.0);
            canvas.draw_circle(at(0.62, 0.45), deep.mul_add(24.0, 26.0), &line);
        }
        let land = Paint::new().color(hex(0xe9_dc_b4));
        let shore = stroke(hex(0xa3_8f_55), 1.5);
        for (x, y, radius) in [(0.02, 1.0, 110.0), (0.62, 0.45, 34.0), (0.95, 0.0, 60.0)] {
            canvas.draw_circle(at(x, y), radius, &land);
            canvas.draw_circle(at(x, y), radius, &shore);
        }
        let route = [at(0.2, 0.6), at(0.38, 0.3), at(0.7, 0.2), at(0.82, 0.24)];
        for [from, to] in dashes(&route, 7.0, 5.0) {
            canvas.draw_line(from, to, &stroke(hex(0xb9_1c_1c), 2.0));
        }
    })
}
```

## ui/smoothui/folding_atlas.rs

```rust
//! A picture that folds up like a map.

use super::super::{motion::glide, pressable::Pressable};
use incular::{
    config::Clip,
    core,
    prelude::*,
    widgets::{ClipRect, OverflowBox},
};
use std::time::Duration;

const LEAVES: u8 = 4;

/// Whether it is open is a signal you own. Pressing it opens and closes it.
#[derive(Clone)]
pub struct FoldingAtlas {
    label: String,
    picture: Widget,
    size: Size,
    open: Signal<bool>,
}

impl FoldingAtlas {
    /// `label` says what the picture shows. It fills the size of the atlas.
    #[must_use]
    pub fn new(label: impl Into<String>, picture: impl Into<Widget>, open: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            picture: picture.into(),
            size: Size::new(360.0, 230.0),
            open,
        }
    }

    /// Defaults to 360 by 230.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The leaves, `open` from 0 to 1.
    fn draw(&self, open: f32) -> Widget {
        let leaf = self.size.width / f32::from(LEAVES);
        let angle = (1.0 - open) * 76.0_f32.to_radians();
        let across = leaf * angle.cos();
        // The far end of a leaf is smaller, so its edges go up or down.
        let lean = angle.sin() * 0.34;
        let start = across.mul_add(f32::from(LEAVES), -self.size.width) / -2.0;
        let leaves = (0..LEAVES).map(|index| {
            let part = f32::from(index);
            let away = index % 2 == 0;
            let picture = SizedBox::new()
                .width(self.size.width)
                .height(self.size.height)
                .child(self.picture.clone());
            let picture = Transform::translation(Offset::new(-part * leaf, 0.0), picture);
            let picture = OverflowBox::new(picture)
                .alignment(Alignment::TOP_LEFT)
                .max_width(self.size.width);
            let dark = (1.0 - open) * if away { 0.12 } else { 0.4 };
            let shade = Opacity::new(dark, Container::new().color(Color::BLACK));
            let face = SizedBox::new()
                .width(leaf)
                .height(self.size.height)
                .child(ClipRect::new(Stack::new([
                    Widget::from(Positioned::fill(picture)),
                    Positioned::fill(shade).into(),
                ])));
            let (slope, top) = if away {
                (lean, 0.0)
            } else {
                (-lean, lean * leaf)
            };
            let turn = core::Transform::from_coefficients([
                f64::from(angle.cos()),
                f64::from(slope),
                0.0,
                1.0,
                f64::from(part.mul_add(across, start)),
                f64::from(top),
            ]);
            let face = Transform::new(turn, face).alignment(Alignment::TOP_LEFT);
            Positioned::new(face).left(0.0).top(0.0)
        });
        SizedBox::new()
            .width(self.size.width)
            .height(leaf.mul_add(0.34, self.size.height))
            .child(Stack::new(leaves).clip_behavior(Clip::None))
            .into()
    }
}

impl From<FoldingAtlas> for Widget {
    fn from(value: FoldingAtlas) -> Self {
        Builder::new(move |_| {
            let on = value.open.get();
            let (drawn, signal) = (value.clone(), value.open.clone());
            Pressable::new(value.label.clone(), move |_, _| {
                let drawn = drawn.clone();
                let to = if on { 1.0 } else { 0.0 };
                glide(to, to, Duration::from_millis(520), move |open: f32| {
                    drawn.draw(open)
                })
            })
            .semantics(move |semantics| semantics.expanded(on))
            .on_press(move || {
                signal.set(!on);
            })
            .into()
        })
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
