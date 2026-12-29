# Parallax floating

Things at different depths that shift as the pointer moves.

```sh
cargo incular add fancy/parallax_floating
```

- Works with incular 0.1.6
- Also adds: motion, pointer

## Usage

```rust
use crate::ui::{fancy::parallax_floating::ParallaxFloating, theme::{Theme, hex}};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let square = |x: f32, y: f32, depth: f32, color: u32| {
            let side = depth.mul_add(48.0, 32.0);
            let square = Container::new().width(side).height(side).decoration(
                BoxDecoration::new()
                    .color(hex(color))
                    .border_radius(BorderRadius::circular(side / 5.0)),
            );
            (Offset::new(x, y), depth, square.into())
        };
        let title = Container::new()
            .width(400.0)
            .alignment(Alignment::CENTER)
            .child(Text::new("Far and near").style(Theme::title(theme.foreground)));
        ParallaxFloating::new(
            Size::new(400.0, 240.0),
            [
                square(40.0, 30.0, 0.3, 0x0093_c5fd),
                square(300.0, 20.0, 1.0, 0x00fb_7185),
                square(20.0, 150.0, 0.8, 0x00fb_bf24),
                square(320.0, 170.0, 0.4, 0x0086_efac),
                square(180.0, 180.0, 0.15, 0x00c4_b5fd),
                (Offset::new(0.0, 100.0), -0.3, title.into()),
            ],
        )
        .into()
    })
    .into()
}
```

## ui/fancy/parallax_floating.rs

```rust
//! Things at different depths that shift as the pointer moves.

use super::super::{motion::glide, pointer::leaning};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// What is nearer moves further.
#[derive(Clone)]
pub struct ParallaxFloating {
    size: Size,
    things: Rc<[(Offset, f32, Widget)]>,
    strength: f32,
}

impl ParallaxFloating {
    /// Each thing has a place from the top left, and a depth: 0 stays where
    /// it is, 1 moves by the whole strength, and less than 0 the other way.
    #[must_use]
    pub fn new(size: Size, things: impl IntoIterator<Item = (Offset, f32, Widget)>) -> Self {
        Self {
            size,
            things: things.into_iter().collect(),
            strength: 24.0,
        }
    }

    /// How far the nearest things move. Defaults to 24.
    #[must_use]
    pub const fn strength(mut self, distance: f32) -> Self {
        self.strength = distance;
        self
    }
}

impl From<ParallaxFloating> for Widget {
    fn from(value: ParallaxFloating) -> Self {
        leaning(move |pointed| {
            let goal = pointed.map_or(Offset::ZERO, |pointed| pointed.share());
            let (own, size) = (value.clone(), value.size);
            glide(goal, goal, Duration::from_millis(400), move |at: Offset| {
                let things = own.things.iter().map(|(place, depth, thing)| {
                    let far = depth * -own.strength;
                    Positioned::new(thing.clone())
                        .left(at.x.mul_add(far, place.x))
                        .top(at.y.mul_add(far, place.y))
                });
                SizedBox::new()
                    .width(size.width)
                    .height(size.height)
                    .child(Stack::new(things).clip_behavior(Clip::None))
                    .into()
            })
        })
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
