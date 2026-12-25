# Sparkline

A small line that shows a trend next to a number.

```sh
cargo incular add bklit/sparkline
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::sparkline::Sparkline;
use incular::prelude::*;

pub fn preview() -> Widget {
    let visitors = [31.0, 34.0, 30.0, 39.0, 42.0, 48.0];
    Sparkline::new("Visitors this week", visitors)
        .size(160.0, 40.0)
        .into()
}
```

## Examples

### Colour

```rust
use crate::ui::{bklit::sparkline::Sparkline, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    let errors = [22.0, 25.0, 19.0, 17.0, 14.0, 12.0];
    Sparkline::new("Errors this week", errors)
        .size(160.0, 40.0)
        .color(hex(0xdc_26_26))
        .into()
}
```

### In a list

Beside the name and the latest value.

```rust
use crate::ui::{bklit::sparkline::Sparkline, theme::Theme};
use incular::prelude::*;

pub fn rows() -> Widget {
    let rows = [
        ("Visitors", "8,420", [31.0, 34.0, 30.0, 39.0, 42.0, 48.0]),
        ("Errors", "12", [22.0, 25.0, 19.0, 17.0, 14.0, 12.0]),
        ("Revenue", "€4,310", [38.0, 35.0, 40.0, 41.0, 39.0, 43.0]),
    ];
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let rows = rows.map(|(name, value, trend)| {
            let text = |text: &str, style| Text::new(text).style(style);
            Row::new([
                Widget::from(Expanded::new(text(
                    name,
                    Theme::text(theme.muted_foreground),
                ))),
                Sparkline::new(format!("{name} this week"), trend).into(),
                SizedBox::new()
                    .width(64.0)
                    .child(text(value, Theme::label(theme.foreground)).align(TextAlign::Right))
                    .into(),
            ])
            .spacing(16.0)
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

## ui/bklit/sparkline.rs

```rust
//! A small line that shows a trend next to a number.

use super::super::{
    drawing::{drawing, stroke},
    evilcharts::chart::{color, float, number},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Sparkline {
    label: String,
    values: Rc<[f32]>,
    size: Size,
    color: Option<Color>,
}

impl Sparkline {
    /// `label` says what the line shows, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            label: label.into(),
            values: values
                .into_iter()
                .filter(|value| value.is_finite())
                .collect(),
            size: Size::new(96.0, 28.0),
            color: None,
        }
    }

    /// Defaults to 96 by 28.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    /// The default is the first chart colour.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let line = Line {
            values: self.values.clone(),
            color: self.color.unwrap_or_else(|| color(theme, 0)),
        };
        let spoken = match (self.values.first(), self.values.last()) {
            (Some(first), Some(last)) => {
                format!("From {} to {}", number(*first), number(*last))
            }
            _ => "No values".into(),
        };
        Semantics::new(drawing(self.size, line, draw))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken)
            .into()
    }
}

#[derive(PartialEq)]
struct Line {
    values: Rc<[f32]>,
    color: Color,
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    /// The end gets a dot, which needs this much room.
    const DOT: f32 = 3.0;
    let (low, high) = line
        .values
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
    let steps = float(line.values.len().saturating_sub(1)).max(1.0);
    let room = Size::new(
        2.0f32.mul_add(-DOT, size.width),
        2.0f32.mul_add(-DOT, size.height),
    );
    let points: Vec<Offset> = line
        .values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let share = if high > low {
                (value - low) / (high - low)
            } else {
                0.5
            };
            Offset::new(
                (float(index) / steps).mul_add(room.width, DOT),
                (1.0 - share).mul_add(room.height, DOT),
            )
        })
        .collect();
    let mut path = Path::builder();
    path.add_polygon(&points, false);
    canvas.draw_path(
        path.build().into(),
        &stroke(line.color, 2.0),
        FillRule::NonZero,
    );
    if let Some(end) = points.last() {
        canvas.draw_circle(*end, DOT, &Paint::new().color(line.color));
    }
}

impl From<Sparkline> for Widget {
    fn from(value: Sparkline) -> Self {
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
