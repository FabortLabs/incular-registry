# Ink background

Drops of ink that push each other aside on water, as when paper is marbled.

```sh
cargo incular add kokonutui/ink_background
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme, timer

## Usage

```rust
use crate::ui::kokonutui::ink_background::InkBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(432.0)
        .height(280.0)
        .child(InkBackground::new(SizedBox::shrink()))
        .into()
}
```

## ui/kokonutui/ink_background.rs

```rust
//! Drops of ink that push each other aside on water, as when paper is
//! marbled.

use super::super::{
    drawing::{filling, scatter},
    letters::position,
    motion::glide,
    theme::{Theme, hex},
    timer::every,
};
use incular::{prelude::*, rendering::FillRule, widgets::HitTestBehavior};
use std::{rc::Rc, sync::Arc, time::Duration};

/// Press it to let a drop fall. It drops by itself until it is full.
#[derive(Clone)]
pub struct InkBackground {
    child: Widget,
    colors: Rc<[Color]>,
    drops: usize,
}

impl InkBackground {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            colors: Rc::new([
                hex(0x001e_3a8a),
                hex(0x00c7_d2fe),
                hex(0x000e_7490),
                hex(0x00fb_bf24),
                hex(0x00be_123c),
            ]),
            drops: 14,
        }
    }

    /// The inks, in turn.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// How many drops there are at most: then the oldest goes. Defaults to 14.
    #[must_use]
    pub const fn drops(mut self, drops: usize) -> Self {
        self.drops = drops;
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Drop {
    /// As a share of the size.
    at: Offset,
    radius: f32,
    color: Color,
}

#[derive(PartialEq)]
struct Ink {
    drops: Vec<Drop>,
    /// How large the last drop is by now, from 0 to 1.
    last: f32,
}

fn draw(ink: &Ink, canvas: &mut Canvas, size: Size) {
    const POINTS: usize = 90;
    let count = ink.drops.len();
    let place = |drop: &Drop| Offset::new(drop.at.x * size.width, drop.at.y * size.height);
    let radius = |index: usize| {
        let grown = if index + 1 == count { ink.last } else { 1.0 };
        ink.drops[index].radius * grown
    };
    for (index, drop) in ink.drops.iter().enumerate() {
        let (middle, wide) = (place(drop), radius(index));
        let edge = (0..POINTS).map(|point| {
            let angle = position(point) / position(POINTS) * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            let start = Offset::new(cos.mul_add(wide, middle.x), sin.mul_add(wide, middle.y));
            // Each later drop pushes it away, so that its area stays the same.
            (index + 1..count).fold(start, |at, later| {
                let from = place(&ink.drops[later]);
                let away = at - from;
                let far = away.x.mul_add(away.x, away.y * away.y).max(0.01);
                let push = (radius(later) * radius(later) / far + 1.0).sqrt();
                Offset::new(away.x.mul_add(push, from.x), away.y.mul_add(push, from.y))
            })
        });
        let edge: Vec<Offset> = edge.collect();
        let mut path = Path::builder();
        path.add_polygon(&edge, true);
        let paint = Paint::new().color(drop.color);
        canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
    }
}

impl InkBackground {
    fn drop(&self, number: u16, at: Option<Offset>) -> Drop {
        let random = |salt: u16| scatter(number.wrapping_mul(29) ^ salt);
        let color = self
            .colors
            .get(usize::from(number) % self.colors.len().max(1));
        Drop {
            at: at.unwrap_or_else(|| Offset::new(random(0x13), random(0x6d))),
            radius: random(0x47).mul_add(50.0, 40.0),
            color: color.copied().unwrap_or(Color::BLACK),
        }
    }

    fn build(&self, local: &(Signal<(u16, Vec<Drop>)>, Signal<bool>), theme: &Theme) -> Widget {
        let (drops, falling) = local;
        let (number, shown) = drops.get();
        let grown = f32::from(number);
        let ink = glide(grown, grown, Duration::from_millis(900), move |phase| {
            let last = (phase - grown + 1.0).clamp(0.0, 1.0);
            let drops = shown.clone();
            filling(Ink { drops, last }, draw)
        });
        let (own, most) = (self.clone(), self.drops);
        let fall = {
            let drops = drops.clone();
            move |at: Option<Offset>| {
                drops.update(|(number, drops)| {
                    *number = number.wrapping_add(1);
                    drops.push(own.drop(*number, at));
                    if drops.len() > most {
                        drops.remove(0);
                    }
                });
            }
        };
        let (rain, stop, press) = (fall.clone(), falling.clone(), fall);
        let (all, full) = (drops.clone(), most);
        let (paper, child) = (theme.background, self.child.clone());
        let water = LayoutBuilder::new(move |_, room| {
            let press = press.clone();
            let size = Size::new(room.max_width(), room.max_height());
            let layers = [
                Widget::from(Positioned::fill(Container::new().color(paper))),
                Positioned::fill(ClipRect::new(ink.clone())).into(),
                Positioned::fill(Center::new(child.clone())).into(),
            ];
            GestureDetector::new(Stack::new(layers))
                .behavior(HitTestBehavior::Translucent)
                .exclude_from_semantics(true)
                .on_tap_up(move |event| {
                    let at = event.local_position;
                    press(Some(Offset::new(at.x / size.width, at.y / size.height)));
                })
                .into()
        });
        let period = Duration::from_millis(1200);
        let tick = move || {
            rain(None);
            if all.get_untracked().1.len() >= full {
                stop.set(false);
            }
        };
        every(period, falling.clone(), tick, water)
    }
}

impl From<InkBackground> for Widget {
    fn from(value: InkBackground) -> Self {
        let start = value.clone();
        let first = move || {
            let drops = (1..=6).map(|number| start.drop(number, None)).collect();
            (Signal::new((6, drops)), Signal::new(true))
        };
        Self::with_mounted_value(first, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
