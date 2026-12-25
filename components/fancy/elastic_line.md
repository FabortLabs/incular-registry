# Elastic line

A dividing line that the pointer can pluck like a string.

```sh
cargo incular add fancy/elastic_line
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::fancy::elastic_line::ElasticLine;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(ElasticLine::new())
        .into()
}
```

## ui/fancy/elastic_line.rs

```rust
//! A dividing line that the pointer can pluck like a string.

use super::super::{
    drawing::{filling, stroke},
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{BuildContext, TweenAnimationBuilder},
};
use std::{cell::Cell, sync::Arc, time::Duration};

/// As wide as its parent, which must be bounded. The line sticks to the
/// pointer until it leaves the space around the line, and then swings back.
#[derive(Clone, Copy, Debug)]
pub struct ElasticLine {
    height: f32,
    width: f32,
}

/// What the pointer does to the line.
struct Local {
    /// Where the pointer holds the line, from the start of it and its middle.
    held: Signal<Option<Offset>>,
    /// Where it last did.
    last: Cell<Offset>,
}

impl Default for Local {
    fn default() -> Self {
        Self {
            held: Signal::new(None),
            last: Cell::default(),
        }
    }
}

impl Default for ElasticLine {
    fn default() -> Self {
        Self::new()
    }
}

impl ElasticLine {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            height: 100.0,
            width: 1.5,
        }
    }

    /// The space around the line, in which it can be pulled.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// How thick the line is.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn build(self, local: &Local, context: &BuildContext<'_>) -> Widget {
        /// How near the pointer must come to catch the line.
        const CATCH: f32 = 6.0;
        let (color, width) = (Theme::of(context).foreground, self.width);
        let line = move |at: Offset, bend: f32| {
            filling(
                Line {
                    at: at.x,
                    bend,
                    width,
                    color,
                },
                draw,
            )
        };
        let drawn = if let Some(at) = local.held.get() {
            local.last.set(at);
            line(at, at.y)
        } else {
            let last = local.last.get();
            TweenAnimationBuilder::new(0.0, Duration::from_millis(1200), move |_, bend, _| {
                line(last, bend)
            })
            .begin(last.y)
            .curve(Curve::EaseOutElastic)
            .into()
        };
        let area = SizedBox::new().height(self.height).child(drawn);
        if context.disable_animations() {
            return area.into();
        }
        let (hold, release) = (local.held.clone(), local.held.clone());
        let middle = self.height / 2.0;
        MouseRegion::new(area)
            .on_hover(move |event| {
                let at = Offset::new(event.local_position.x, event.local_position.y - middle);
                if hold.get_untracked().is_some() || at.y.abs() <= CATCH {
                    hold.set(Some(at));
                }
            })
            .on_exit(move |_| {
                release.set(None);
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Line {
    at: f32,
    bend: f32,
    width: f32,
    color: Color,
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    let middle = size.height / 2.0;
    let mut path = Path::builder();
    path.move_to(Offset::new(0.0, middle));
    // Twice as far, for the line itself to reach the pointer.
    let pull = Offset::new(line.at, line.bend.mul_add(2.0, middle));
    path.quadratic_to(pull, Offset::new(size.width, middle));
    let paint = stroke(line.color, line.width);
    canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
}

impl From<ElasticLine> for Widget {
    fn from(value: ElasticLine) -> Self {
        Self::with_mounted_value(Local::default, move |local, context| {
            value.build(local, context)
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
