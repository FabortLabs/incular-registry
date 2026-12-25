# Marquee along path

Things that travel along a path one after the other, round and round.

```sh
cargo incular add fancy/marquee_along_path
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{badge::Badge, fancy::marquee_along_path::MarqueeAlongPath};
use incular::prelude::*;

pub fn preview() -> Widget {
    let mut path = Path::builder();
    path.move_to(Offset::new(-60.0, 120.0)).cubic_to(
        Offset::new(140.0, -120.0),
        Offset::new(240.0, 340.0),
        Offset::new(480.0, 60.0),
    );
    let stops = ["Lisbon", "Madrid", "Lyon", "Turin", "Vienna", "Prague"];
    MarqueeAlongPath::new(
        Size::new(420.0, 220.0),
        &path.build(),
        stops.map(Badge::new),
    )
    .into()
}
```

## ui/fancy/marquee_along_path.rs

```rust
//! Things that travel along a path one after the other, round and round.

use super::super::{letters::position, motion::Looping};
use incular::{config::Clip, prelude::*, rendering::PathMetric};
use std::{rc::Rc, time::Duration};

/// They are spread evenly along the path. The path itself is not
/// drawn.
#[derive(Clone)]
pub struct MarqueeAlongPath {
    size: Size,
    metric: Option<Rc<PathMetric>>,
    children: Vec<Widget>,
    period: Duration,
    upright: bool,
}

impl MarqueeAlongPath {
    /// `path` lies in a box of `size`. Only its first line counts.
    #[must_use]
    pub fn new(
        size: Size,
        path: &Path,
        children: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            size,
            metric: path.compute_metrics(false).next().map(Rc::new),
            children: children.into_iter().map(Into::into).collect(),
            period: Duration::from_secs(20),
            upright: false,
        }
    }

    /// How long one trip takes.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// Keeps the children level instead of turning them with the path.
    #[must_use]
    pub fn upright(mut self) -> Self {
        self.upright = true;
        self
    }

    fn frame(&self, phase: f32) -> Widget {
        let share = 1.0 / position(self.children.len().max(1));
        let placed = self
            .children
            .iter()
            .enumerate()
            .filter_map(|(index, child)| {
                let metric = self.metric.as_ref()?;
                let along = position(index).mul_add(share, phase).fract();
                let at = metric.tangent_for_offset(along * metric.length())?;
                let turn = if self.upright {
                    0.0
                } else {
                    at.vector.y.atan2(at.vector.x)
                };
                let turned = Transform::rotation(turn, child.clone());
                Some(
                    Positioned::new(FractionalTranslation::new(Offset::new(-0.5, -0.5), turned))
                        .left(at.position.x)
                        .top(at.position.y),
                )
            });
        SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(Stack::new(placed).clip_behavior(Clip::None))
            .into()
    }
}

impl From<MarqueeAlongPath> for Widget {
    fn from(value: MarqueeAlongPath) -> Self {
        Looping::new(value.period, move |phase| value.frame(phase)).into()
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
