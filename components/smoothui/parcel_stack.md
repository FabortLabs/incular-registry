# Parcel stack

Parcels on a pile. A press pushes the top one off.

```sh
cargo incular add smoothui/parcel_stack
```

- Works with incular 0.1.6
- Also adds: drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::parcel_stack::ParcelStack,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(3_usize),
        |count, _| {
            let more = count.clone();
            let add = Button::new("One more")
                .variant(ButtonVariant::Outline)
                .enabled(count.get() < 4)
                .on_press(move || {
                    more.update(|count| *count += 1);
                });
            let pile = ParcelStack::new("Send the top parcel", count.clone(), 4);
            Column::new([Widget::from(pile), add.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
```

## ui/smoothui/parcel_stack.rs

```rust
//! Parcels on a pile. A press pushes the top one off.

use super::super::{
    drawing::{drawing, fade},
    letters::{position, run},
    pressable::Pressable,
    theme::{hex, mix},
};
use incular::{config::Clip, prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{sync::Arc, time::Duration};

/// `count` parcels are left on a pile that had room for `most`.
#[derive(Clone)]
pub struct ParcelStack {
    label: String,
    count: Signal<usize>,
    most: usize,
    color: Color,
}

const WIDE: f32 = 150.0;
/// How high the front of a parcel is, and how high its lid looks.
const HIGH: f32 = 44.0;
const LID: f32 = 58.0;

impl ParcelStack {
    #[must_use]
    pub fn new(label: impl Into<String>, count: Signal<usize>, most: usize) -> Self {
        Self {
            label: label.into(),
            count,
            most,
            color: hex(0x00d6_a676),
        }
    }

    /// The colour of the cardboard.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn build(&self, last: &Signal<Option<usize>>) -> Widget {
        let count = self.count.get();
        let height = position(self.most).mul_add(HIGH, LID);
        let place = move |index: usize| position(index + 1).mul_add(-HIGH, height - LID);
        let parcel = |index: usize| {
            // They do not stand quite straight.
            let size = Size::new(WIDE, HIGH + LID);
            let parcel = Parcel {
                color: self.color,
                stamped: index % 2 == 0,
            };
            let parcel = drawing(size, parcel, draw);
            let askew = if index % 2 == 0 { 4.0 } else { -4.0 };
            Transform::translation(Offset::new(askew, 0.0), parcel)
        };
        let mut pile: Vec<Widget> = (0..count)
            .map(|index| {
                let parcel = Positioned::new(parcel(index)).left(60.0).top(place(index));
                parcel.into()
            })
            .collect();
        // The one that was pushed falls to the side.
        if let Some(index) = last.get().filter(|index| *index >= count) {
            let falling = Widget::from(parcel(index));
            let falling = run(1.0, Duration::from_millis(600), move |phase| {
                let down = phase.mul_add(phase * 190.0, phase * -40.0);
                let at = Offset::new(phase * 190.0, down);
                let falling = Transform::rotation(phase * 0.9, falling.clone());
                let light = ((1.0 - phase) * 3.0).min(1.0);
                Transform::translation(at, Opacity::new(light, falling)).into()
            });
            pile.push(Positioned::new(falling).left(60.0).top(place(index)).into());
        }
        let pile = SizedBox::new()
            .width(WIDE + 120.0)
            .height(height)
            .child(Stack::new(pile).clip_behavior(Clip::None));
        let pile = Widget::from(ExcludeSemantics::new(pile));
        let (own, pushed) = (self.count.clone(), last.clone());
        let left = if count == 1 {
            "1 parcel".to_owned()
        } else {
            format!("{count} parcels")
        };
        Pressable::new(self.label.clone(), move |_, _| pile.clone())
            .radius(12.0)
            .enabled(count > 0)
            .semantics(move |semantics| semantics.value(left.clone()))
            .on_press(move || {
                if let Some(top) = own.get_untracked().checked_sub(1) {
                    pushed.set(Some(top));
                    own.set(top);
                }
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Parcel {
    color: Color,
    stamped: bool,
}

/// A box seen from above one of its edges.
fn draw(parcel: &Parcel, canvas: &mut Canvas, size: Size) {
    let (wide, half) = (size.width, size.width / 2.0);
    let lid = LID / 2.0;
    let mut face = |points: &[Offset], color: Color| {
        let mut path = Path::builder();
        path.add_polygon(points, true);
        let paint = Paint::new().color(color);
        canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
    };
    let at = Offset::new;
    let color = parcel.color;
    let (left, right) = (mix(color, Color::BLACK, 14), mix(color, Color::BLACK, 28));
    face(
        &[
            at(0.0, lid),
            at(half, LID),
            at(half, size.height),
            at(0.0, lid + HIGH),
        ],
        left,
    );
    face(
        &[
            at(wide, lid),
            at(half, LID),
            at(half, size.height),
            at(wide, lid + HIGH),
        ],
        right,
    );
    face(
        &[at(0.0, lid), at(half, 0.0), at(wide, lid), at(half, LID)],
        color,
    );
    // The tape over the lid and down the left side.
    let tape = fade(Color::WHITE, 0.45);
    let along = |share: f32| at(share * half, share.mul_add(lid, lid));
    let across = |share: f32| at(share.mul_add(half, half), share * lid);
    let (one, two) = (along(0.42), along(0.58));
    face(&[one, two, across(0.58), across(0.42)], tape);
    let down = |point: Offset| at(point.x, HIGH.mul_add(0.4, point.y));
    face(&[one, two, down(two), down(one)], fade(Color::WHITE, 0.35));
    if parcel.stamped {
        // A label on the right side.
        let side =
            |x: f32, y: f32| at(x.mul_add(half, half), y.mul_add(HIGH, x.mul_add(-lid, LID)));
        let label = [
            side(0.2, 0.25),
            side(0.7, 0.25),
            side(0.7, 0.75),
            side(0.2, 0.75),
        ];
        face(&label, fade(Color::WHITE, 0.85));
        for y in [0.38, 0.52] {
            let line = [
                side(0.27, y),
                side(0.6, y),
                side(0.6, y + 0.05),
                side(0.27, y + 0.05),
            ];
            face(&line, fade(Color::BLACK, 0.5));
        }
    }
}

impl From<ParcelStack> for Widget {
    fn from(value: ParcelStack) -> Self {
        Self::with_mounted_value(|| Signal::new(None), move |last, _| value.build(last))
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
