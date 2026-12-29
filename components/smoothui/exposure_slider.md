# Exposure slider

A strip of notches that is pulled under a marker, with a ring that shows how far from zero it is, as in photo editors.

```sh
cargo incular add smoothui/exposure_slider
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, slider, theme

## Usage

```rust
use crate::ui::smoothui::exposure_slider::ExposureSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    let slider = ExposureSlider::new("Exposure", Signal::new(18.0));
    SizedBox::new().width(360.0).child(slider).into()
}
```

## ui/smoothui/exposure_slider.rs

```rust
//! A strip of notches that is pulled under a marker, with a ring that shows
//! how far from zero it is, as in photo editors.

use super::super::{
    drawing::{center, drawing, fade, filling, square, stroke},
    motion::glide,
    pressable::Pressable,
    slider::Scale,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::{cell::Cell, f32::consts::TAU, rc::Rc, time::Duration};

/// How far apart notches are; each is one step.
const NOTCH: f32 = 13.0;

/// Bound to a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ExposureSlider {
    label: String,
    value: Signal<f64>,
    scale: Scale,
}

#[derive(Clone, Default)]
struct Local {
    focus: FocusNode,
    /// Where a drag began, and the value then.
    start: Rc<Cell<(f32, f64)>>,
}

impl ExposureSlider {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(-50.0, 50.0, 1.0),
        }
    }

    /// Defaults to -50 to 50, in steps of 1.
    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    fn set(&self, value: f64) {
        self.value.set(self.scale.snap(value));
    }

    /// How far `value` is to the end on its side of zero, from -1 to 1.
    fn share(&self, value: f64) -> f32 {
        let zero = self.scale.fraction(0.0);
        let at = self.scale.fraction(value);
        let whole = if at < zero { zero } else { 1.0 - zero };
        if whole > 0.0 {
            (at - zero) / whole
        } else {
            0.0
        }
    }

    fn draw(&self, theme: &Theme, value: f64) -> Widget {
        let share = self.share(value);
        let accent = hex(0xd9_77_06);
        let ink = if share.abs() > 0.001 {
            accent
        } else {
            theme.foreground
        };
        let number =
            Text::new(self.scale.text(value)).style(Theme::mono(Theme::label(ink)).font_size(15.0));
        let line = theme.foreground;
        let ring = drawing(
            Size::new(64.0, 64.0),
            (share, accent, line),
            |&(share, accent, line), canvas, size| {
                let middle = center(size);
                canvas.draw_circle(middle, 30.0, &Paint::new().color(fade(line, 0.06)));
                canvas.draw_circle(middle, 30.0, &stroke(fade(line, 0.25), 2.0));
                if share.abs() > 0.001 {
                    let around = square(middle, 30.0);
                    canvas.draw_arc(around, -TAU / 4.0, share * TAU, false, &stroke(accent, 2.0));
                }
            },
        );
        let ring = Stack::new([ring, Positioned::fill(Center::new(number)).into()]);
        let steps = self.scale.max() - self.scale.min();
        let count = self.scale.fraction(value) * short(steps / self.scale.step());
        let last = short(steps / self.scale.step());
        let zero = self.scale.fraction(0.0) * last;
        let strip = glide(count, count, Duration::from_millis(120), move |at: f32| {
            let value = (at, last, zero, accent, line);
            filling(value, |&(at, last, zero, accent, line), canvas, size| {
                let middle = size.width / 2.0;
                let mut notch = 0.0;
                for _ in 0..1_000 {
                    if notch > last {
                        break;
                    }
                    let x = (notch - at).mul_add(NOTCH, middle);
                    let far = (notch - at).abs();
                    let edge = 1.0 - ((x - middle).abs() / middle.max(1.0)).powi(3);
                    if edge > 0.0 {
                        let tall = 20.0_f32.mul_add((1.0 - far / 2.0).max(0.0), 20.0);
                        let color = if far < 0.5 { accent } else { line };
                        let light = f32::mul_add(far, -0.3, 1.0).max(0.35) * edge;
                        let paint = stroke(fade(color, light), 3.0);
                        let foot = size.height - 6.0;
                        canvas.draw_line(Offset::new(x, foot), Offset::new(x, foot - tall), &paint);
                        if (notch - zero).abs() < 0.5 {
                            let dot = Paint::new().color(fade(line, 0.6 * edge));
                            canvas.draw_circle(Offset::new(x, 6.0), 2.0, &dot);
                        }
                    }
                    notch += 1.0;
                }
            })
        });
        let strip = SizedBox::new()
            .width(f32::INFINITY)
            .height(60.0)
            .child(strip);
        Column::new([Widget::from(ring), strip.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    }

    fn build(&self, local: &Local, text: TextDirection) -> Widget {
        let value = self.value.get();
        let scale = self.scale;
        let (drawn, keys, up, down) = (self.clone(), self.clone(), self.clone(), self.clone());
        let field = Pressable::new(self.label.clone(), move |theme, _| drawn.draw(theme, value))
            .focus_node(local.focus.clone())
            .on_key(move |event| {
                let next = scale.key(event.code, value, text);
                if let Some(next) = next {
                    keys.set(next);
                }
                next.is_some()
            })
            .semantics(move |semantics| {
                let (up, down) = (up.clone(), down.clone());
                semantics
                    .role(SemanticRole::Slider)
                    .value(scale.text(value))
                    .numeric_range(scale.min(), scale.max())
                    .numeric_value(value)
                    .numeric_step(scale.step())
                    .on_increase(move || up.set(value + scale.step()))
                    .on_decrease(move || down.set(value - scale.step()))
            });
        let (press, pressed) = (self.value.clone(), local.clone());
        let (drag, start) = (self.clone(), local.start.clone());
        GestureDetector::new(field)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |details| {
                pressed.focus.request_focus();
                let from = (details.local_position.x, press.get_untracked());
                pressed.start.set(from);
            })
            .on_pan_update(move |details| {
                let (from, value) = start.get();
                // The strip goes along with the pointer.
                let steps = f64::from(((from - details.local_position.x) / NOTCH).round());
                drag.set(steps.mul_add(drag.scale.step(), value));
            })
            .into()
    }
}

/// How many steps a scale has, which is never more than a thousand here.
fn short(steps: f64) -> f32 {
    (0..=1_000_u16)
        .rev()
        .map(f32::from)
        .find(|count| f64::from(*count) <= steps + 0.001)
        .unwrap_or(0.0)
}

impl From<ExposureSlider> for Widget {
    fn from(value: ExposureSlider) -> Self {
        Self::with_mounted_value(Local::default, move |local, context| {
            let text = Directionality::maybe_of(context).unwrap_or_default();
            value.build(local, text)
        })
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
