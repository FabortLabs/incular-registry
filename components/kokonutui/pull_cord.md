# Pull cord

A lamp with a cord to switch it.

```sh
cargo incular add kokonutui/pull_cord
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::pull_cord::PullCord;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(true)
}

fn example(on: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(on),
        |on, _| PullCord::new("Desk lamp", on.clone()).into(),
    )
}
```

## Examples

### Off

```rust
use crate::ui::kokonutui::pull_cord::PullCord;
use incular::prelude::*;

pub fn off() -> Widget {
    example(false)
}

fn example(on: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(on),
        |on, _| PullCord::new("Desk lamp", on.clone()).into(),
    )
}
```

## ui/kokonutui/pull_cord.rs

```rust
//! A lamp with a cord to switch it.

use super::super::{
    drawing::{fade, filling, stroke},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStop, GradientStops, RadialGradient},
    prelude::*,
    rendering::FillRule,
    widgets::HitTestBehavior,
};
use std::{sync::Arc, time::Duration};

/// Pull the cord down, or press it.
#[derive(Clone)]
pub struct PullCord {
    label: String,
    on: Signal<bool>,
}

const SIZE: Size = Size {
    width: 180.0,
    height: 230.0,
};
/// Where the cord hangs, and how long it is.
const CORD: f32 = 118.0;
const TOP: f32 = 84.0;
const LENGTH: f32 = 70.0;
/// How far it is pulled before the lamp switches.
const FAR: f32 = 26.0;

impl PullCord {
    #[must_use]
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
        }
    }

    fn build(&self, pulled: &Signal<Option<f32>>, theme: &Theme) -> Widget {
        let on = self.on.get();
        let light = if on { 1.0 } else { 0.0 };
        let (cord, metal) = (theme.muted_foreground, theme.foreground);
        let lamp = glide(light, light, Duration::from_millis(180), move |light| {
            filling(Lamp { light, metal }, draw_lamp)
        });
        let pull = pulled.get().unwrap_or(0.0);
        // It follows the hand at once, and springs back.
        let time = if pulled.get().is_some() { 1 } else { 250 };
        let cord = glide(pull, pull, Duration::from_millis(time), move |pull| {
            filling(Cord { pull, color: cord }, draw_cord)
        });
        let switch = self.on.clone();
        let handle = Pressable::new(self.label.clone(), move |_, _| {
            SizedBox::new().width(36.0).height(LENGTH + 24.0).into()
        })
        .radius(8.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Switch).toggled(on))
        .on_press(move || {
            switch.set(!on);
        });
        let (go, end, cancel) = (pulled.clone(), pulled.clone(), pulled.clone());
        let switch = self.on.clone();
        let handle = GestureDetector::new(handle)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_vertical_drag_update(move |event| {
                let pull = go.get_untracked().unwrap_or(0.0) + event.delta.y;
                go.set(Some(pull.clamp(0.0, 40.0)));
            })
            .on_vertical_drag_end(move |_| {
                if end.get_untracked().is_some_and(|pull| pull >= FAR) {
                    switch.update(|on| *on = !*on);
                }
                end.set(None);
            })
            .on_vertical_drag_cancel(move || {
                cancel.set(None);
            });
        SizedBox::new()
            .width(SIZE.width)
            .height(SIZE.height)
            .child(Stack::new([
                Positioned::fill(lamp),
                Positioned::fill(cord),
                Positioned::new(handle).left(CORD - 18.0).top(TOP),
            ]))
            .into()
    }
}

#[derive(PartialEq)]
struct Lamp {
    light: f32,
    metal: Color,
}

fn draw_lamp(lamp: &Lamp, canvas: &mut Canvas, size: Size) {
    let middle = size.width / 2.0;
    let bulb = Offset::new(middle, TOP - 4.0);
    let warm = hex(0x00fd_e047);
    let stops = [(0.0, 0.75), (0.5, 0.25), (1.0, 0.0)].map(|(offset, light)| GradientStop {
        offset,
        color: fade(warm, light * lamp.light),
    });
    let glow = RadialGradient::new(bulb, 90.0, GradientStops::new(stops.to_vec()));
    canvas.draw_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        &Paint::new().brush(glow),
    );
    // The foot and the pole.
    let pole = Rect::from_origin_size(Offset::new(middle - 2.5, TOP), Size::new(5.0, 126.0));
    let foot = Rect::from_origin_size(Offset::new(middle - 36.0, 208.0), Size::new(72.0, 10.0));
    let metal = Paint::new().color(lamp.metal);
    canvas.draw_rect(pole, &metal);
    canvas.draw_rrect(RRect::uniform(foot, 5.0), &metal);
    let shade = [
        Offset::new(middle - 34.0, 14.0),
        Offset::new(middle + 34.0, 14.0),
        Offset::new(middle + 60.0, TOP),
        Offset::new(middle - 60.0, TOP),
    ];
    let mut path = Path::builder();
    path.add_polygon(&shade, true);
    let cloth = hex(0x00a1_a1aa).lerp_unclamped(warm, lamp.light);
    canvas.draw_path(
        Arc::new(path.build()),
        &Paint::new().color(cloth),
        FillRule::NonZero,
    );
}

#[derive(PartialEq)]
struct Cord {
    pull: f32,
    color: Color,
}

fn draw_cord(cord: &Cord, canvas: &mut Canvas, _: Size) {
    let color = cord.color;
    let end = Offset::new(CORD, TOP + LENGTH + cord.pull);
    canvas.draw_line(Offset::new(CORD, TOP), end, &stroke(color, 1.5));
    let knob = Rect::from_origin_size(Offset::new(CORD - 4.0, end.y), Size::new(8.0, 14.0));
    canvas.draw_rrect(RRect::uniform(knob, 4.0), &Paint::new().color(color));
}

impl From<PullCord> for Widget {
    fn from(value: PullCord) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |pulled, context| value.build(pulled, &Theme::of(context)),
        )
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
