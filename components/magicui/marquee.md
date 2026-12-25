# Marquee

Content that scrolls past in an endless band.

```sh
cargo incular add magicui/marquee
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{card::Card, magicui::marquee::Marquee};
use incular::prelude::*;

pub fn preview() -> Widget {
    let review = |name: &str, text: &str| {
        let card = Card::new().title(name).description(text);
        SizedBox::new().width(220.0).child(card)
    };
    Marquee::new([
        review("Jack", "I've never seen anything like this before."),
        review("Jill", "I don't know what to say. I'm speechless."),
        review("John", "I'm at a loss for words. This is amazing."),
    ])
    .pause_on_hover(true)
    .into()
}
```

## Examples

### Reverse

```rust
use crate::ui::{badge::Badge, magicui::marquee::Marquee};
use incular::prelude::*;

pub fn reverse() -> Widget {
    let words = ["Fast", "Native", "Small", "Yours"];
    Marquee::new(words.map(Badge::new)).reverse(true).into()
}
```

### Vertical

```rust
use crate::ui::{badge::Badge, magicui::marquee::Marquee};
use incular::prelude::*;

pub fn vertical() -> Widget {
    let words = ["Fast", "Native", "Small", "Yours", "Open"];
    let marquee = Marquee::new(words.map(Badge::new)).vertical();
    SizedBox::new()
        .width(120.0)
        .height(160.0)
        .child(marquee)
        .into()
}
```

## ui/magicui/marquee.rs

```rust
//! Content that scrolls past in an endless band.

use super::super::motion::Looping;
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, OverflowBoxFit},
};
use std::time::Duration;

/// Assistive technology reads the content once, however often it repeats.
#[derive(Clone)]
pub struct Marquee {
    children: Vec<Widget>,
    axis: Axis,
    reverse: bool,
    pause_on_hover: bool,
    period: Duration,
    gap: f32,
    repeat: usize,
}

impl Marquee {
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            children: children.into_iter().map(Into::into).collect(),
            axis: Axis::Horizontal,
            reverse: false,
            pause_on_hover: false,
            period: Duration::from_secs(40),
            gap: 16.0,
            repeat: 4,
        }
    }

    /// Scrolls upwards. The parent must bound the height.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    #[must_use]
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// How long the content takes to move by its own length.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The space between children.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How many copies are laid end to end. Together, all but one of them
    /// must cover the band.
    #[must_use]
    pub fn repeat(mut self, copies: usize) -> Self {
        self.repeat = copies.max(2);
        self
    }

    fn band(&self) -> Widget {
        // The gap after the last child makes every copy a whole period long.
        let padding = match self.axis {
            Axis::Horizontal => EdgeInsets::only(0.0, 0.0, self.gap, 0.0),
            Axis::Vertical => EdgeInsets::only(0.0, 0.0, 0.0, self.gap),
        };
        let spaced = self
            .children
            .iter()
            .map(|child| Widget::from(Padding::new(padding, child.clone())));
        line(self.axis, spaced.collect())
    }

    fn build(&self, hovered: &Signal<bool>) -> Widget {
        let copies: Vec<Widget> = (0..self.repeat)
            .map(|copy| {
                ExcludeSemantics::new(self.band())
                    .excluding(copy > 0)
                    .into()
            })
            .collect();
        let (axis, reverse) = (self.axis, self.reverse);
        let share = 1.0 / f32::from(u16::try_from(self.repeat).unwrap_or(u16::MAX));
        let strip = line(axis, copies);
        let moving = Looping::new(self.period, move |phase| {
            let phase = if reverse { 1.0 - phase } else { phase };
            let moved = -phase * share;
            let offset = match axis {
                Axis::Horizontal => Offset::new(moved, 0.0),
                Axis::Vertical => Offset::new(0.0, moved),
            };
            FractionalTranslation::new(offset, strip.clone()).into()
        })
        .paused(self.pause_on_hover && hovered.get());
        let overflowing = OverflowBox::new(moving).fit(OverflowBoxFit::DeferToChild);
        let overflowing = match axis {
            Axis::Horizontal => overflowing
                .alignment(Alignment::CENTER_LEFT)
                .min_width(0.0)
                .max_width(f32::INFINITY),
            Axis::Vertical => overflowing
                .alignment(Alignment::TOP_CENTER)
                .min_height(0.0)
                .max_height(f32::INFINITY),
        };
        let (enter, exit) = (hovered.clone(), hovered.clone());
        MouseRegion::new(ClipRect::new(overflowing))
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            })
            .into()
    }
}

fn line(axis: Axis, children: Vec<Widget>) -> Widget {
    match axis {
        Axis::Horizontal => Row::new(children).main_axis_size(MainAxisSize::Min).into(),
        Axis::Vertical => Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .into(),
    }
}

impl From<Marquee> for Widget {
    fn from(value: Marquee) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |hovered, _| value.build(hovered),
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
