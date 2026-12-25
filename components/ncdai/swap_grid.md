# Swap grid

A row of places that take turns to show the next of many things.

```sh
cargo incular add ncdai/swap_grid
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{ncdai::swap_grid::SwapGrid, typography::Typography};
use incular::prelude::*;

pub fn preview() -> Widget {
    let topics = [
        "Maps", "Trains", "Letters", "Gardens", "Radio", "Tides", "Birds",
    ];
    SizedBox::new()
        .width(380.0)
        .child(SwapGrid::new(4, topics.map(Typography::lead)))
        .into()
}
```

## ui/ncdai/swap_grid.rs

```rust
//! A row of places that take turns to show the next of many things.

use super::super::{
    letters::position,
    motion::{Looping, step},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// For more partners, tools or topics than there is room for. Nothing shows
/// twice at the same time.
#[derive(Clone)]
pub struct SwapGrid {
    children: Rc<[Widget]>,
    places: usize,
    height: f32,
    every: Duration,
}

impl SwapGrid {
    /// Shows as many of `children` at once as there are `places`.
    #[must_use]
    pub fn new(places: usize, children: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        let children: Rc<[Widget]> = children.into_iter().map(Into::into).collect();
        Self {
            places: places.min(children.len()),
            children,
            height: 48.0,
            every: Duration::from_millis(1500),
        }
    }

    /// The height of the row.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The time between swaps.
    #[must_use]
    pub fn every(mut self, every: Duration) -> Self {
        self.every = every.max(Duration::from_millis(1));
        self
    }

    /// `place` when `part` of turn `turn` is over.
    fn place(&self, place: usize, turn: usize, part: f32) -> Widget {
        /// The part of its turn in which a place changes.
        const MOVE: f32 = 0.35;
        let count = self.children.len();
        let index = shown(place, turn, self.places, count);
        let child = |index: usize, moved: f32, opacity: f32| {
            let child = self.children.get(index).cloned();
            let child = child.unwrap_or_else(|| SizedBox::shrink().into());
            let moved = FractionalTranslation::new(Offset::new(0.0, moved), Center::new(child));
            Widget::from(Opacity::new(opacity, moved))
        };
        if turn % self.places != place || part >= MOVE {
            return child(index, 0.0, 1.0);
        }
        let part = Curve::EaseInOut.transform(part / MOVE);
        let old = (index + count - self.places) % count;
        ClipRect::new(Stack::new([
            Positioned::fill(child(old, -0.5 * part, 1.0 - part)),
            Positioned::fill(child(index, 0.5f32.mul_add(-part, 0.5), part)),
        ]))
        .into()
    }
}

/// Which of `count` things `place` shows in `turn`, in which one of the
/// `places` has just moved on.
#[must_use]
pub fn shown(place: usize, turn: usize, places: usize, count: usize) -> usize {
    let swaps = (turn + places - place) / places.max(1);
    (place + swaps * places) % count.max(1)
}

impl From<SwapGrid> for Widget {
    fn from(value: SwapGrid) -> Self {
        let row = |value: &SwapGrid, turn, part| {
            let places = 0..value.places;
            let places = places.map(|place| Expanded::new(value.place(place, turn, part)));
            SizedBox::new()
                .height(value.height)
                .child(Row::new(places).cross_axis_alignment(CrossAxisAlignment::Stretch))
                .into()
        };
        if value.places == 0 || value.places == value.children.len() {
            return row(&value, 0, 1.0);
        }
        // After this many turns every place is back where it began.
        let turns = value.places * value.children.len();
        let period = value.every.mul_f32(position(turns));
        Looping::new(period, move |phase| {
            let (turn, part) = step(phase, turns);
            row(&value, turn, part)
        })
        .still(0.9 / position(turns))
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
