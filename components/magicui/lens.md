# Lens

A magnifying glass that follows the pointer over a picture.

```sh
cargo incular add magicui/lens
```

- Works with incular 0.1.6
- Also adds: pointer, theme

## Usage

```rust
use crate::ui::{
    magicui::{dotted_map::DottedMap, lens::Lens},
    theme::Theme,
};
use incular::prelude::*;

fn map() -> Widget {
    Builder::new(|context| {
        let map = Center::new(DottedMap::new([]));
        Container::new()
            .color(Theme::of(context).card)
            .child(map)
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Lens::new(Size::new(420.0, 180.0), map)
        .zoom(2.5)
        .radius(56.0)
        .at(Offset::new(215.0, 70.0))
        .into()
}
```

## ui/magicui/lens.rs

```rust
//! A magnifying glass that follows the pointer over a picture.

use super::super::{pointer::following, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone)]
pub struct Lens {
    size: Size,
    child: Rc<dyn Fn() -> Widget>,
    zoom: f32,
    radius: f32,
    at: Option<Offset>,
}

impl Lens {
    /// `child` builds something of `size`. It is drawn a second time inside
    /// of the glass.
    #[must_use]
    pub fn new(size: Size, child: impl Fn() -> Widget + 'static) -> Self {
        Self {
            size,
            child: Rc::new(child),
            zoom: 1.6,
            radius: 80.0,
            at: None,
        }
    }

    #[must_use]
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom;
        self
    }

    /// The radius of the glass.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Where the glass is while the pointer is elsewhere. By default there is
    /// none then.
    #[must_use]
    pub fn at(mut self, place: Offset) -> Self {
        self.at = Some(place);
        self
    }

    fn glass(&self, at: Offset, theme: &Theme) -> Widget {
        let (zoom, radius) = (self.zoom, self.radius);
        let magnified = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child((self.child)());
        // Scaled around its middle, so that `at` stays below the pointer.
        let shift = |at: f32, whole: f32| {
            let scaled = (at - whole / 2.0).mul_add(zoom, whole / 2.0);
            radius - scaled
        };
        let inside = Stack::new([Positioned::new(Transform::scale(zoom, magnified))
            .left(shift(at.x, self.size.width))
            .top(shift(at.y, self.size.height))]);
        let round = BorderRadius::circular(radius);
        let glass = Container::new()
            .width(radius * 2.0)
            .height(radius * 2.0)
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(round),
            )
            .child(ClipRRect::new(round, inside));
        Positioned::new(IgnorePointer::new(ExcludeSemantics::new(glass)))
            .left(at.x - radius)
            .top(at.y - radius)
            .into()
    }
}

impl From<Lens> for Widget {
    fn from(value: Lens) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let value = value.clone();
            let size = value.size;
            let shown = following(move |at| {
                let glass = at.or(value.at).map(|at| value.glass(at, &theme));
                Stack::new(std::iter::once((value.child)()).chain(glass)).into()
            });
            SizedBox::new()
                .width(size.width)
                .height(size.height)
                .child(shown)
                .into()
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
