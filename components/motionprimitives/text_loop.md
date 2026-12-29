# Text loop

Things that take turns in one place, each pushing the last one out.

```sh
cargo incular add motionprimitives/text_loop
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{motionprimitives::text_loop::TextLoop, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    sentence(|words| words)
}

fn sentence(change: fn(TextLoop) -> TextLoop) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(20.0);
        let words = ["walkers", "sailors", "climbers", "cyclists"];
        let words = words.map(|word| Text::new(word).style(style.clone()));
        let start = Text::new("Maps for").style(style);
        Row::new([Widget::from(start), change(TextLoop::new(words)).into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    })
    .into()
}
```

## Examples

### Turning

```rust
use crate::ui::{motionprimitives::text_loop::TextLoop, theme::Theme};
use incular::prelude::*;

pub fn turning() -> Widget {
    sentence(TextLoop::turning)
}

fn sentence(change: fn(TextLoop) -> TextLoop) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(20.0);
        let words = ["walkers", "sailors", "climbers", "cyclists"];
        let words = words.map(|word| Text::new(word).style(style.clone()));
        let start = Text::new("Maps for").style(style);
        Row::new([Widget::from(start), change(TextLoop::new(words)).into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    })
    .into()
}
```

## ui/motionprimitives/text_loop.rs

```rust
//! Things that take turns in one place, each pushing the last one out.

use super::super::motion::{Looping, step};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// As large as the largest one, so that nothing beside it moves.
#[derive(Clone)]
pub struct TextLoop {
    children: Rc<[Widget]>,
    each: Duration,
    paused: bool,
    turning: bool,
}

impl TextLoop {
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            children: children.into_iter().map(Into::into).collect(),
            each: Duration::from_secs(2),
            paused: false,
            turning: false,
        }
    }

    /// How long each one stays.
    #[must_use]
    pub fn each(mut self, each: Duration) -> Self {
        self.each = each.max(Duration::from_millis(1));
        self
    }

    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// They turn over, as the leaves of a calendar, instead of sliding.
    #[must_use]
    pub const fn turning(mut self) -> Self {
        self.turning = true;
        self
    }
}

/// The part of its turn that one takes to come and to go.
const MOVE: f32 = 0.15;

/// `child` on its way from 1 below its place over 0 to -1 above it.
fn moved(child: &Widget, way: f32, turning: bool) -> Widget {
    let eased = way * way.abs();
    let child = if turning {
        super::super::motion::turned(child.clone(), 0.0, eased * std::f32::consts::FRAC_PI_2)
    } else {
        child.clone()
    };
    let child = FractionalTranslation::new(Offset::new(0.0, eased), child);
    Opacity::new(1.0 - way.abs(), child).into()
}

impl From<TextLoop> for Widget {
    fn from(value: TextLoop) -> Self {
        let TextLoop {
            children,
            each,
            paused,
            turning,
        } = value;
        let count = children.len().max(1);
        let rounds = u32::try_from(count).unwrap_or(u32::MAX);
        let room = children.iter().map(|child| {
            let child = Opacity::new(0.0, child.clone());
            Self::from(ExcludeSemantics::new(child))
        });
        let mut layers: Vec<Self> = room.collect();
        let shown = Looping::new(each.saturating_mul(rounds), move |phase| {
            let (place, turn) = step(phase, count);
            let Some(child) = children.get(place) else {
                return SizedBox::shrink().into();
            };
            let leaving = ((turn - 1.0) / MOVE + 1.0).max(0.0);
            let Some(next) = children.get((place + 1) % count).filter(|_| count > 1) else {
                return child.clone();
            };
            if leaving <= 0.0 {
                return child.clone();
            }
            Stack::new([
                moved(child, -leaving, turning),
                moved(next, 1.0 - leaving, turning),
            ])
            .into()
        })
        .paused(paused);
        layers.push(shown.into());
        Stack::new(layers).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
