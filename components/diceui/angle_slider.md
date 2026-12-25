# Angle slider

An angle picked on a ring.

```sh
cargo incular add diceui/angle_slider
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, theme

## Usage

```rust
use crate::ui::diceui::angle_slider::AngleSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    AngleSlider::new("Rotation", Signal::new(45)).into()
}
```

## Examples

### Steps

Only every 45 degrees can be picked.

```rust
use crate::ui::diceui::angle_slider::AngleSlider;
use incular::prelude::*;

pub fn steps() -> Widget {
    AngleSlider::new("Direction", Signal::new(135))
        .step(45)
        .into()
}
```

### Sizes

```rust
use crate::ui::diceui::angle_slider::AngleSlider;
use incular::prelude::*;

pub fn sizes() -> Widget {
    let sizes = [80.0, 120.0, 160.0];
    let sliders = sizes
        .map(|size| AngleSlider::new(format!("Angle, {size} wide"), Signal::new(200)).size(size));
    Row::new(sliders)
        .main_axis_size(MainAxisSize::Min)
        .spacing(20.0)
        .into()
}
```

### Disabled

```rust
use crate::ui::diceui::angle_slider::AngleSlider;
use incular::prelude::*;

pub fn disabled() -> Widget {
    AngleSlider::new("Rotation", Signal::new(90))
        .enabled(false)
        .into()
}
```

## ui/diceui/angle_slider.rs

```rust
//! An angle picked on a ring.

use super::super::{
    drawing::{center, drawing, square, stroke},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::{f32::consts::TAU, rc::Rc, sync::Arc};

type OnChange = Rc<dyn Fn(u16)>;

/// Whole degrees, clockwise from the top. Drag around the ring, or use the
/// arrow keys; Page Up and Page Down go further.
#[derive(Clone)]
pub struct AngleSlider {
    label: String,
    angle: Signal<u16>,
    step: u16,
    size: f32,
    enabled: bool,
    on_change: Option<OnChange>,
}

impl AngleSlider {
    #[must_use]
    pub fn new(label: impl Into<String>, angle: Signal<u16>) -> Self {
        Self {
            label: label.into(),
            angle,
            step: 1,
            size: 120.0,
            enabled: true,
            on_change: None,
        }
    }

    /// Only multiples of `step` degrees can be picked.
    #[must_use]
    pub fn step(mut self, step: u16) -> Self {
        self.step = step.clamp(1, 180);
        self
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(u16) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn set(&self, angle: u16) {
        let angle = angle % 360;
        if self.enabled
            && self.angle.set(angle)
            && let Some(on_change) = &self.on_change
        {
            on_change(angle);
        }
    }

    /// By `steps`, forwards or back, around and around.
    fn turn(&self, steps: u16, forward: bool) {
        let by = self.step * steps % 360;
        let angle = self.angle.get_untracked();
        self.set(if forward {
            angle + by
        } else {
            angle + 360 - by
        });
    }

    /// The step nearest to where `at` is, seen from the middle.
    fn point(&self, at: Offset) {
        let middle = self.size / 2.0;
        let (x, y) = (at.x - middle, at.y - middle);
        let part = (x.atan2(-y) / TAU).rem_euclid(1.0);
        let nearest = (0..360).step_by(usize::from(self.step));
        let away = |angle: &u16| {
            let away = (f32::from(*angle) / 360.0 - part).abs();
            away.min(1.0 - away)
        };
        let nearest = nearest.min_by(|a, b| away(a).total_cmp(&away(b)));
        self.set(nearest.unwrap_or_default());
    }

    fn ring(&self) -> Pressable {
        let angle = self.angle.get();
        let (size, enabled) = (self.size, self.enabled);
        let (keys, up, down) = (self.clone(), self.clone(), self.clone());
        Pressable::new(self.label.clone(), move |theme, state| {
            let ring = Ring {
                angle,
                empty: theme.muted,
                full: theme.primary,
                knob: theme.background,
                active: state.hovered || state.pressed,
            };
            let text = Text::new(format!("{angle}°")).style(Theme::title(theme.foreground));
            let ring = drawing(Size::new(size, size), ring, draw);
            let ring = Stack::new([ring, Positioned::fill(Center::new(text)).into()]);
            Opacity::new(if state.enabled { 1.0 } else { 0.5 }, ring).into()
        })
        .enabled(self.enabled)
        .radius(size / 2.0)
        .on_key(move |event| {
            match event.code {
                Code::ArrowUp | Code::ArrowRight => keys.turn(1, true),
                Code::ArrowDown | Code::ArrowLeft => keys.turn(1, false),
                Code::PageUp => keys.turn(10, true),
                Code::PageDown => keys.turn(10, false),
                Code::Home => keys.set(0),
                Code::End => keys.set((359 / keys.step) * keys.step),
                _ => return false,
            }
            true
        })
        .semantics(move |semantics| {
            let semantics = semantics
                .role(SemanticRole::Slider)
                .value(format!("{angle}°"))
                .numeric_range(0.0, 359.0)
                .numeric_value(angle.into());
            if !enabled {
                return semantics;
            }
            let (up, down) = (up.clone(), down.clone());
            semantics
                .on_increase(move || up.turn(1, true))
                .on_decrease(move || down.turn(1, false))
        })
    }
}

#[derive(PartialEq)]
struct Ring {
    angle: u16,
    empty: Color,
    full: Color,
    knob: Color,
    active: bool,
}

fn draw(ring: &Ring, canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 8.0;
    let middle = center(size);
    let radius = size.width / 2.0 - WIDTH;
    canvas.draw_circle(middle, radius, &stroke(ring.empty, WIDTH));
    let turned = f32::from(ring.angle) / 360.0 * TAU;
    if ring.angle > 0 {
        let mut arc = Path::builder();
        arc.arc_to(square(middle, radius), -TAU / 4.0, turned, true);
        let full = stroke(ring.full, WIDTH);
        canvas.draw_path(Arc::new(arc.build()), &full, FillRule::NonZero);
    }
    let (sin, cos) = turned.sin_cos();
    let knob = Offset::new(
        sin.mul_add(radius, middle.x),
        (-cos).mul_add(radius, middle.y),
    );
    let large = if ring.active { 8.0 } else { 7.0 };
    canvas.draw_circle(knob, large, &Paint::new().color(ring.knob));
    canvas.draw_circle(knob, large, &stroke(ring.full, 2.0));
}

impl From<AngleSlider> for Widget {
    fn from(value: AngleSlider) -> Self {
        Builder::new(move |_| {
            let ring = value.ring();
            if !value.enabled {
                return ring.into();
            }
            let (down, slide) = (value.clone(), value.clone());
            GestureDetector::new(ring)
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true)
                .on_pan_down(move |at| down.point(at.local_position))
                .on_pan_update(move |drag| slide.point(drag.local_position))
                .into()
        })
        .into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
