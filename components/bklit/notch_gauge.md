# Notch gauge

A dial of notches that fill up to a value.

```sh
cargo incular add bklit/notch_gauge
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::bklit::notch_gauge::NotchGauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    NotchGauge::new("Storage used", 72.0, 100.0)
        .unit("%")
        .size(240.0)
        .into()
}
```

## Examples

### Small

Fewer notches suit a smaller gauge.

```rust
use crate::ui::bklit::notch_gauge::NotchGauge;
use incular::prelude::*;

pub fn small() -> Widget {
    NotchGauge::new("Fuel", 18.0, 60.0)
        .unit(" l")
        .notches(24)
        .size(160.0)
        .into()
}
```

## ui/bklit/notch_gauge.rs

```rust
//! A dial of notches that fill up to a value.

use super::super::{
    drawing::{center, drawing, stroke},
    evilcharts::chart::{color, number},
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::PI, time::Duration};

#[derive(Clone, Debug)]
pub struct NotchGauge {
    label: String,
    value: f32,
    max: f32,
    unit: String,
    notches: u16,
    size: f32,
}

impl NotchGauge {
    /// `value` is clamped to 0 to `max`.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f32, max: f32) -> Self {
        let max = if max > 0.0 { max } else { 1.0 };
        Self {
            label: label.into(),
            value: if value.is_nan() {
                0.0
            } else {
                value.clamp(0.0, max)
            },
            max,
            unit: String::new(),
            notches: 40,
            size: 200.0,
        }
    }

    /// What follows the number, such as "%".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    #[must_use]
    pub fn notches(mut self, count: u16) -> Self {
        self.notches = count.max(2);
        self
    }

    /// The width. Defaults to 200.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (size, notches) = (self.size, self.notches);
        let colors = [color(theme, 0), theme.border];
        let share = self.value / self.max;
        let dial = glide(0.0, share, Duration::from_millis(700), move |share| {
            let dial = Dial {
                share,
                notches,
                colors,
            };
            drawing(Size::new(size, size * 0.8), dial, draw)
        });
        let value = format!("{}{}", number(self.value), self.unit);
        let text = Column::new([
            Text::new(value.clone()).style(
                Theme::title(theme.foreground)
                    .font_size(size * 0.16)
                    .line_height_multiplier(1.1),
            ),
            Text::new(self.label.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let gauge = Stack::new([dial, text.into()]).alignment(Alignment::CENTER);
        Semantics::new(ExcludeSemantics::new(gauge))
            .role(SemanticRole::Meter)
            .label(self.label.clone())
            .value(value)
            .numeric_range(0.0, self.max.into())
            .numeric_value(self.value.into())
            .into()
    }
}

#[derive(PartialEq)]
struct Dial {
    share: f32,
    notches: u16,
    /// Of the notches up to the value, and of the rest.
    colors: [Color; 2],
}

fn draw(dial: &Dial, canvas: &mut Canvas, size: Size) {
    /// The dial runs from lower left to lower right.
    const START: f32 = PI * 0.8;
    const SWEEP: f32 = PI * 1.4;
    let radius = size.width / 2.0;
    let middle = center(Size::new(size.width, size.width));
    let steps = f32::from(dial.notches - 1);
    let width = (radius * SWEEP / f32::from(dial.notches) * 0.5).clamp(1.0, 6.0);
    let ends = [radius * 0.76, radius - width / 2.0];
    for notch in 0..dial.notches {
        let place = f32::from(notch) / steps;
        let (sin, cos) = place.mul_add(SWEEP, START).sin_cos();
        let filled = dial.share > 0.0 && place <= dial.share + 0.5 / steps;
        let [from, to] = ends
            .map(|reach| Offset::new(cos.mul_add(reach, middle.x), sin.mul_add(reach, middle.y)));
        let color = dial.colors[usize::from(!filled)];
        canvas.draw_line(from, to, &stroke(color, width));
    }
}

impl From<NotchGauge> for Widget {
    fn from(value: NotchGauge) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
