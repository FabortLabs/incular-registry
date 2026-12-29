# Scrub value

A number you change by dragging across it.

```sh
cargo incular add smoothui/scrub_value
```

- Works with incular 0.1.6
- Also adds: pressable, slider, theme

## Usage

```rust
use crate::ui::{slider::Scale, smoothui::scrub_value::ScrubValue};
use incular::prelude::*;

pub fn preview() -> Widget {
    let width = ScrubValue::new("Width", Signal::new(64.0), Scale::new(0.0, 100.0, 1.0)).unit("px");
    SizedBox::new().width(200.0).child(width).into()
}
```

## Examples

### Small steps

```rust
use crate::ui::{slider::Scale, smoothui::scrub_value::ScrubValue};
use incular::prelude::*;

pub fn decimals() -> Widget {
    let opacity = ScrubValue::new("Opacity", Signal::new(0.35), Scale::new(0.0, 1.0, 0.05));
    SizedBox::new().width(200.0).child(opacity).into()
}
```

## ui/smoothui/scrub_value.rs

```rust
//! A number you change by dragging across it.

use super::super::{pressable::Pressable, slider::Scale, theme::Theme};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::{cell::Cell, rc::Rc};

/// Good for tool panels, where many numbers need little room. The arrow keys
/// work too. The number is a signal you own.
#[derive(Clone)]
pub struct ScrubValue {
    label: String,
    unit: String,
    value: Signal<f64>,
    scale: Scale,
    /// How far the pointer moves for one step.
    distance: f32,
}

/// The state one mounted value keeps between builds.
#[derive(Clone, Default)]
struct Local {
    focus: FocusNode,
    /// Where a drag began, and the number then.
    start: Rc<Cell<(f32, f64)>>,
}

impl ScrubValue {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>, scale: Scale) -> Self {
        Self {
            label: label.into(),
            unit: String::new(),
            value,
            scale,
            distance: 4.0,
        }
    }

    /// Follows the number, such as `px`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// How far to drag for one step. The default is 4.
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance.max(1.0);
        self
    }

    fn set(&self, value: f64) {
        let value = self.scale.snap(value);
        if self.value.get_untracked().to_bits() != value.to_bits() {
            self.value.set(value);
        }
    }

    fn draw(&self, theme: &Theme, hovered: bool, value: f64, text: &str) -> Widget {
        let fraction = self.scale.fraction(value);
        let fill = Positioned::fill(
            FractionallySizedBox::new(Container::new().color(theme.accent))
                .alignment(Alignment::CENTER_LEFT)
                .width_factor(fraction),
        );
        let name = Text::new(self.label.clone())
            .style(Theme::text(theme.muted_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let line = Row::new([
            Widget::from(Expanded::new(name)),
            Text::new(text)
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .into(),
        ])
        .spacing(8.0);
        let edge = if hovered {
            theme.muted_foreground
        } else {
            theme.input
        };
        let frame = BoxDecoration::new()
            .border(Border::new(1.0, edge))
            .border_radius(BorderRadius::circular(theme.radius));
        Container::new()
            .height(40.0)
            .foreground_decoration(frame)
            .child(ClipRRect::new(
                theme.radius,
                Stack::new([
                    Widget::from(fill),
                    Center::new(Padding::new(EdgeInsets::symmetric(12.0, 0.0), line)).into(),
                ]),
            ))
            .into()
    }

    fn build(&self, local: &Local, text: TextDirection) -> Widget {
        let value = self.value.get();
        let mut spoken = self.scale.text(value);
        if !self.unit.is_empty() {
            spoken = format!("{spoken} {}", self.unit);
        }
        let (scale, shown, said) = (self.scale, spoken.clone(), spoken);
        let (drawn, keys, up, down) = (self.clone(), self.clone(), self.clone(), self.clone());
        let field = Pressable::new(self.label.clone(), move |theme, state| {
            drawn.draw(theme, state.hovered, value, &shown)
        })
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
                .value(said.clone())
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
                pressed
                    .start
                    .set((details.local_position.x, press.get_untracked()));
            })
            .on_pan_update(move |details| {
                let (from, value) = start.get();
                let steps = f64::from(((details.local_position.x - from) / drag.distance).round());
                drag.set(steps.mul_add(drag.scale.step(), value));
            })
            .into()
    }
}

impl From<ScrubValue> for Widget {
    fn from(value: ScrubValue) -> Self {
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
