# Peelable sticker

A sticker that is peeled off its ground from a corner.

```sh
cargo incular add smoothui/peelable_sticker
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{smoothui::peelable_sticker::PeelableSticker, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |peeled, context| {
            let theme = Theme::of(context);
            let front = Container::new()
                .color(Color::rgba(249, 115, 22, 255))
                .alignment(Alignment::CENTER)
                .child(
                    Text::new("20% off")
                        .style(Theme::title(Color::rgba(67, 20, 7, 255)).font_size(38.0)),
                );
            let under = Container::new()
                .color(theme.muted)
                .alignment(Alignment::CENTER)
                .child(Text::new("PEEL-20-NOW").style(Theme::title(theme.foreground)));
            let size = Size::new(240.0, 170.0);
            PeelableSticker::new("the sticker", front, size, under, peeled.clone()).into()
        },
    )
}
```

## ui/smoothui/peelable_sticker.rs

```rust
//! A sticker that is peeled off its ground from a corner.

use super::super::{
    drawing::{fade, filling},
    motion::glide,
    pressable::Pressable,
    theme::hex,
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{sync::Arc, time::Duration};

/// Drag its lower right corner over it. Beyond the middle it comes off, or
/// else it sticks again. A press peels it off too.
#[derive(Clone)]
pub struct PeelableSticker {
    label: String,
    front: Widget,
    size: Size,
    under: Widget,
    peeled: Signal<bool>,
}

impl PeelableSticker {
    /// `front` fills the `size`, and `under` is what is seen below it.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        front: impl Into<Widget>,
        size: Size,
        under: impl Into<Widget>,
        peeled: Signal<bool>,
    ) -> Self {
        Self {
            label: label.into(),
            front: front.into(),
            size,
            under: under.into(),
            peeled,
        }
    }

    fn build(&self, held: &Signal<Option<f32>>) -> Widget {
        let (size, off) = (self.size, self.peeled.get());
        let drag = held.get();
        // The fold runs at a slant, and has gone over all of it at 1.
        let goal = drag.unwrap_or(if off { 1.0 } else { 0.06 });
        let time = Duration::from_millis(if drag.is_some() { 0 } else { 380 });
        let front = self.front.clone();
        let sticker = glide(0.06, goal, time, move |peeled: f32| {
            if peeled >= 0.995 {
                return SizedBox::shrink().into();
            }
            let fold = Fold::new(size, peeled);
            let front = ClipPath::new(fold.kept(), front.clone());
            let back = IgnorePointer::new(filling(fold, draw));
            Stack::new([
                Widget::from(Positioned::fill(front)),
                Positioned::fill(back).into(),
            ])
            .into()
        });
        let under = ClipRRect::new(BorderRadius::circular(12.0), self.under.clone());
        let under = ExcludeSemantics::new(under).excluding(!off && drag.is_none());
        let layers = [
            Widget::from(Positioned::fill(under)),
            Positioned::fill(IgnorePointer::new(ExcludeSemantics::new(sticker))).into(),
        ];
        let stage = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(Stack::new(layers));
        let label = if off {
            format!("Stick {} on again", self.label)
        } else {
            format!("Peel {} off", self.label)
        };
        let toggle = self.peeled.clone();
        let press = Pressable::new(label, move |_, _| stage.clone().into())
            .radius(12.0)
            .on_press(move || {
                toggle.update(|peeled| *peeled = !*peeled);
            });
        if off {
            return press.into();
        }
        let (moved, end, cancel) = (held.clone(), held.clone(), held.clone());
        let peeled = self.peeled.clone();
        GestureDetector::new(press)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                // The corner follows the pointer: the fold is half as far.
                let at = event.local_position;
                let across = (size.width - at.x) / size.width;
                let up = (size.height - at.y) / size.height;
                let far = f32::midpoint(across, up) / 1.6;
                moved.set(Some(far.clamp(0.02, 0.97)));
            })
            .on_pan_end(move |_| {
                let far = end.get_untracked();
                end.set(None);
                if far.is_some_and(|far| far > 0.45) {
                    peeled.set(true);
                }
            })
            .on_pan_cancel(move || {
                cancel.set(None);
            })
            .into()
    }
}

/// A line over the sticker, from its right edge to its lower one, along which
/// it is folded back.
#[derive(Clone, PartialEq)]
struct Fold {
    size: Size,
    /// A point of the line, and the direction away from the loose corner.
    at: Offset,
    away: Offset,
}

impl Fold {
    fn new(size: Size, peeled: f32) -> Self {
        let long = size.width.hypot(size.height);
        let away = Offset::new(-size.height / long, -size.width / long);
        // How far the opposite corner is, square to the line.
        let far = size.height.mul_add(-away.y, -size.width * away.x);
        let gone = peeled * far;
        Self {
            size,
            at: Offset::new(
                away.x.mul_add(gone, size.width),
                away.y.mul_add(gone, size.height),
            ),
            away,
        }
    }

    /// How far a point is on the side that still sticks.
    fn depth(&self, point: Offset) -> f32 {
        let from = point - self.at;
        from.x.mul_add(self.away.x, from.y * self.away.y)
    }

    /// The part of the sticker on one side of the line.
    fn side(&self, sticks: bool) -> Vec<Offset> {
        let (width, height) = (self.size.width, self.size.height);
        let corners = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]
            .map(|(x, y)| Offset::new(x, y));
        clip(&corners, self, sticks)
    }

    fn kept(&self) -> Path {
        let mut path = Path::builder();
        path.add_polygon(&self.side(true), true);
        path.build()
    }

    /// The loose part, turned over the line.
    fn turned(&self) -> Vec<Offset> {
        let loose = self.side(false).into_iter();
        loose
            .map(|point| {
                let twice = -2.0 * self.depth(point);
                Offset::new(
                    self.away.x.mul_add(twice, point.x),
                    self.away.y.mul_add(twice, point.y),
                )
            })
            .collect()
    }
}

fn draw(fold: &Fold, canvas: &mut Canvas, _: Size) {
    let turned = fold.turned();
    if turned.len() < 3 {
        return;
    }
    let path = |points: &[Offset]| {
        let mut path = Path::builder();
        path.add_polygon(points, true);
        Arc::new(path.build())
    };
    let shade = Paint::new().color(Color::rgba(0, 0, 0, 22));
    for far in [2.0, 5.0, 9.0] {
        let shadow: Vec<Offset> = turned
            .iter()
            .map(|point| {
                let down = Offset::new(far * 0.3, far * 0.6);
                *point + down
            })
            .collect();
        canvas.draw_path(path(&shadow), &shade, FillRule::NonZero);
    }
    let back = Paint::new().color(hex(0x00f4_f4f5));
    canvas.draw_path(path(&turned), &back, FillRule::NonZero);
    // The paper is round at the fold: bright beside it and dark on it.
    let deep = turned
        .iter()
        .map(|point| fold.depth(*point))
        .fold(0.0, f32::max);
    for (from, to, color) in [
        (0.0, 0.12, fade(Color::BLACK, 0.16)),
        (0.12, 0.3, fade(Color::WHITE, 0.8)),
        (0.8, 1.0, fade(Color::BLACK, 0.05)),
    ] {
        let part = |far: f32| Fold {
            at: Offset::new(
                fold.away.x.mul_add(far * deep, fold.at.x),
                fold.away.y.mul_add(far * deep, fold.at.y),
            ),
            ..fold.clone()
        };
        let band = clip(&clip(&turned, &part(from), true), &part(to), false);
        if band.len() > 2 {
            canvas.draw_path(path(&band), &Paint::new().color(color), FillRule::NonZero);
        }
    }
}

/// The part of a shape on one side of a fold.
fn clip(shape: &[Offset], fold: &Fold, beyond: bool) -> Vec<Offset> {
    let mut part = Vec::new();
    for (index, corner) in shape.iter().enumerate() {
        let next = shape[(index + 1) % shape.len()];
        let (one, two) = (fold.depth(*corner), fold.depth(next));
        if (one >= 0.0) == beyond {
            part.push(*corner);
        }
        if (one >= 0.0) != (two >= 0.0) {
            let share = one / (one - two);
            part.push(Offset::new(
                (next.x - corner.x).mul_add(share, corner.x),
                (next.y - corner.y).mul_add(share, corner.y),
            ));
        }
    }
    part
}

impl From<PeelableSticker> for Widget {
    fn from(value: PeelableSticker) -> Self {
        Self::with_mounted_value(|| Signal::new(None), move |held, _| value.build(held))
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
