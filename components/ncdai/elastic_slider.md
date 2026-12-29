# Elastic slider

A chunky slider with its name and value inside, that stretches when it is pulled past an end.

```sh
cargo incular add ncdai/elastic_slider
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, theme

## Usage

```rust
use crate::ui::ncdai::elastic_slider::ElasticSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(40.0), Signal::new(1.5)),
        |(blur, scale), _| {
            let sliders = Column::new([
                ElasticSlider::new("Blur", blur.clone()).say(|value| format!("{value} px")),
                ElasticSlider::new("Scale", scale.clone())
                    .scale(0.5, 2.0, 0.1)
                    .say(|value| format!("{value}×")),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
            SizedBox::new().width(320.0).child(sliders).into()
        },
    )
}
```

## Examples

### Disabled

```rust
use crate::ui::ncdai::elastic_slider::ElasticSlider;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let slider = ElasticSlider::new("Contrast", Signal::new(60.0)).enabled(false);
    SizedBox::new().width(320.0).child(slider).into()
}
```

## ui/ncdai/elastic_slider.rs

```rust
//! A chunky slider with its name and value inside, that stretches when it is
//! pulled past an end.

use super::super::{
    drawing::behind,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior, TweenAnimationBuilder},
};
use std::{rc::Rc, time::Duration};

const HEIGHT: f32 = 40.0;

/// Bound to a signal you own. As wide as its parent, which must be bounded.
///
/// Arrow keys move it a step, and Home and End go to the ends.
#[derive(Clone)]
pub struct ElasticSlider {
    label: String,
    value: Signal<f32>,
    range: (f32, f32),
    step: f32,
    say: Rc<dyn Fn(f32) -> String>,
    enabled: bool,
}

impl ElasticSlider {
    /// The range is 0 to 100 in steps of 1.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f32>) -> Self {
        Self {
            label: label.into(),
            value,
            range: (0.0, 100.0),
            step: 1.0,
            say: Rc::new(|value| value.to_string()),
            enabled: true,
        }
    }

    #[must_use]
    pub fn scale(mut self, min: f32, max: f32, step: f32) -> Self {
        self.range = (min, max.max(min));
        self.step = step.max(f32::EPSILON);
        self
    }

    /// How the value is written, such as "40%".
    #[must_use]
    pub fn say(mut self, say: impl Fn(f32) -> String + 'static) -> Self {
        self.say = Rc::new(say);
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The nearest step to `value` within the range.
    #[must_use]
    pub fn snap(&self, value: f32) -> f32 {
        let (min, max) = self.range;
        let steps = ((value - min) / self.step).round();
        // Steps such as 0.1 leave dust after the last digit that counts.
        let snapped = (steps.mul_add(self.step, min) * 1e4).round() / 1e4;
        snapped.clamp(min, max)
    }

    /// How far beyond an end `part` is, in pixels; the pull grows ever harder.
    #[must_use]
    pub fn stretch(part: f32, width: f32) -> f32 {
        /// The farthest it goes.
        const MOST: f32 = 12.0;
        let beyond = (part - part.clamp(0.0, 1.0)) * width;
        MOST * beyond / (beyond.abs() + 60.0)
    }

    fn set(&self, value: f32) {
        self.value.set(self.snap(value));
    }

    fn control(&self, pull: f32, mirrored: bool) -> Widget {
        let value = self.value.get();
        let (min, max) = self.range;
        let part = if max > min {
            ((value - min) / (max - min)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (drawn, spoken) = (self.clone(), (self.say)(value));
        let (key, up, down) = (self.clone(), self.clone(), self.clone());
        let (step, shown, enabled) = (self.step, spoken.clone(), self.enabled);
        Pressable::new(self.label.clone(), move |theme, state| {
            let bar = Bar {
                part,
                pull,
                mirrored,
                grip: state.hovered || state.pressed || state.focus_visible,
                empty: theme.muted,
                full: mix(theme.muted, theme.foreground, 14),
                ink: theme.foreground,
                radius: theme.radius,
            };
            let text = |text: &str, color| {
                Text::new(text)
                    .style(Theme::label(color))
                    .max_lines(Some(1))
            };
            let row = Row::new([
                Widget::from(Expanded::new(text(&drawn.label, theme.foreground))),
                text(&shown, theme.foreground).into(),
            ])
            .spacing(12.0);
            let row = Padding::new(EdgeInsets::symmetric(16.0, 0.0), row);
            behind(SizedBox::new().height(HEIGHT).child(row), bar, draw)
        })
        .enabled(self.enabled)
        .on_key(move |event| {
            let (more, less) = if mirrored {
                (Code::ArrowLeft, Code::ArrowRight)
            } else {
                (Code::ArrowRight, Code::ArrowLeft)
            };
            let next = match event.code {
                Code::Home => min,
                Code::End => max,
                Code::ArrowUp => value + step,
                Code::ArrowDown => value - step,
                code if code == more => value + step,
                code if code == less => value - step,
                _ => return false,
            };
            key.set(next);
            true
        })
        .semantics(move |semantics| {
            let semantics = semantics
                .role(SemanticRole::Slider)
                .value(spoken.clone())
                .numeric_range(min.into(), max.into())
                .numeric_value(value.into())
                .numeric_step(step.into());
            if !enabled {
                return semantics;
            }
            let (up, down) = (up.clone(), down.clone());
            semantics
                .on_increase(move || up.set(value + step))
                .on_decrease(move || down.set(value - step))
        })
        .into()
    }

    fn build(&self, pulled: &Signal<Option<f32>>, context: &BuildContext<'_>) -> Widget {
        let mirrored = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let (slider, pulled) = (self.clone(), pulled.clone());
        let area = LayoutBuilder::new(move |_, constraints| {
            slider.gestures(&pulled, constraints.max_width(), mirrored)
        });
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, area).into()
    }

    fn gestures(&self, pulled: &Signal<Option<f32>>, width: f32, mirrored: bool) -> Widget {
        let (slider, pull) = (self.clone(), pulled.clone());
        let shown = Builder::new(move |_| {
            let (slider, held) = (slider.clone(), pull.get());
            let (time, curve) = if held.is_some() {
                (0, Curve::Linear)
            } else {
                (500, Curve::EaseOutBack)
            };
            TweenAnimationBuilder::new(
                held.unwrap_or(0.0),
                Duration::from_millis(time),
                move |_, pull, _| slider.control(pull, mirrored),
            )
            .curve(curve)
            .into()
        });
        if !self.enabled {
            return shown.into();
        }
        let place = {
            let slider = self.clone();
            move |x: f32| {
                let part = x / width.max(1.0);
                let part = if mirrored { 1.0 - part } else { part };
                let (min, max) = slider.range;
                slider.set((max - min).mul_add(part.clamp(0.0, 1.0), min));
                part
            }
        };
        let (down, slide) = (place.clone(), pulled.clone());
        let (up, cancel) = (pulled.clone(), pulled.clone());
        GestureDetector::new(shown)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_down(move |details| {
                down(details.local_position.x);
            })
            .on_horizontal_drag_update(move |details| {
                let part = place(details.local_position.x);
                slide.set(Some(Self::stretch(part, width)));
            })
            .on_horizontal_drag_end(move |_| {
                up.set(None);
            })
            .on_horizontal_drag_cancel(move || {
                cancel.set(None);
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Bar {
    part: f32,
    /// How far it is pulled beyond its end, or before its start.
    pull: f32,
    mirrored: bool,
    /// Whether the line at the value stands out.
    grip: bool,
    empty: Color,
    full: Color,
    ink: Color,
    radius: f32,
}

fn draw(bar: &Bar, canvas: &mut Canvas, size: Size) {
    let along = |from: f32, to: f32| {
        let start = if bar.mirrored { size.width - to } else { from };
        // It gets a little thinner as it stretches.
        let thin = bar.pull.abs() / 6.0;
        Rect::from_origin_size(
            Offset::new(start, thin),
            Size::new((to - from).max(0.0), thin.mul_add(-2.0, size.height)),
        )
    };
    let (start, end) = (bar.pull.min(0.0), size.width + bar.pull.max(0.0));
    let shape = RRect::uniform(along(start, end), bar.radius);
    canvas.draw_rrect(shape, &Paint::new().color(bar.empty));
    let value = bar.part.mul_add(end - start, start);
    canvas.save();
    canvas.clip_rect(along(start, value), ClipOp::Intersect, true);
    canvas.draw_rrect(shape, &Paint::new().color(bar.full));
    canvas.restore();
    let (width, inset) = if bar.grip { (3.0, 9.0) } else { (2.0, 12.0) };
    let middle = value.clamp(start + 6.0, end - 6.0);
    let mut line = along(middle - width / 2.0, middle + width / 2.0);
    line.origin.y += inset;
    line.size.height = (line.size.height - inset - inset).max(0.0);
    let paint = Paint::new().color(bar.ink);
    canvas.draw_rrect(RRect::uniform(line, width / 2.0), &paint);
}

impl From<ElasticSlider> for Widget {
    fn from(value: ElasticSlider) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |pulled, context| value.build(pulled, context),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
