# Trail

Remembers where the pointer was over an area, and shows something there for a while.

```sh
cargo incular add fancy/trail
```

- Works with incular 0.1.6
- Also adds: letters

## ui/fancy/trail.rs

```rust
//! Remembers where the pointer was over an area, and shows something there
//! for a while.

use super::super::letters::run;
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// How many things are there at a time.
const MOST: usize = 48;

/// Shows `drop`, given the number of the thing and how much of its `life` is
/// over, from 0 to 1, at each place that `next` gives. That is told where the
/// last one is and where the pointer is.
#[must_use]
pub fn trail(
    area: impl Into<Widget>,
    life: Duration,
    next: impl Fn(Option<Offset>, Offset) -> Option<Offset> + 'static,
    drop: impl Fn(u32, f32) -> Widget + 'static,
) -> Widget {
    let (area, next, drop) = (area.into(), Rc::new(next), Rc::new(drop));
    Widget::with_mounted_value(
        || Signal::new(Vec::<(u32, Offset)>::new()),
        move |dropped, context| {
            let mut layers = vec![area.clone()];
            // It is only there to be looked at.
            if !context.disable_animations() {
                let drops = dropped.get().into_iter().map(|(number, at)| {
                    let drop = drop.clone();
                    let shown = run(1.0, life, move |phase| {
                        if phase < 1.0 {
                            drop(number, phase)
                        } else {
                            SizedBox::shrink().into()
                        }
                    });
                    let shown = Positioned::new(shown).left(at.x).top(at.y);
                    KeyedSubtree::new(ValueKey::new(number), shown)
                });
                let drops = Stack::new(drops).clip_behavior(Clip::HardEdge);
                let drops = IgnorePointer::new(ExcludeSemantics::new(drops));
                layers.push(Positioned::fill(drops).into());
            }
            let (dropped, next) = (dropped.clone(), next.clone());
            MouseRegion::new(Stack::new(layers))
                .on_hover(move |event| {
                    let last = dropped.get_untracked().last().copied();
                    let place = next(last.map(|(_, at)| at), event.local_position);
                    if let Some(place) = place {
                        let number = last.map_or(0, |(number, _)| number.wrapping_add(1));
                        dropped.update(|dropped| {
                            dropped.push((number, place));
                            let over = dropped.len().saturating_sub(MOST);
                            dropped.drain(..over);
                        });
                    }
                })
                .into()
        },
    )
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
