# Flip countdown

Days, hours, minutes and seconds left, on cards that flip.

```sh
cargo incular add uilayouts/flip_countdown
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{date::Date, now::now, uilayouts::flip_countdown::FlipCountdown};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    now(|now| {
        let today = now.date();
        let new_year = Date::new(today.year() + 1, 1, 1).unwrap_or(today);
        let midnight = i64::from(today.days_until(new_year)) * 86_400;
        let left = midnight - now.local().rem_euclid(86_400);
        let left = Duration::from_secs(u64::try_from(left).unwrap_or(0));
        FlipCountdown::new("New year", left).into()
    })
}
```

## ui/uilayouts/flip_countdown.rs

```rust
//! Days, hours, minutes and seconds left, on cards that flip.

use super::super::{
    drawing::over,
    motion::glide,
    theme::{Theme, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// Build it again every second with the time that is left.
#[derive(Clone, Debug)]
pub struct FlipCountdown {
    label: String,
    left: Duration,
}

impl FlipCountdown {
    /// `label` says what is awaited, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, left: Duration) -> Self {
        Self {
            label: label.into(),
            left,
        }
    }

    /// Days, hours, minutes and seconds.
    fn parts(&self) -> [(u64, &'static str); 4] {
        let seconds = self.left.as_secs();
        [
            (seconds / 86_400, "days"),
            (seconds / 3600 % 24, "hours"),
            (seconds / 60 % 60, "minutes"),
            (seconds % 60, "seconds"),
        ]
    }

    fn build(&self, theme: &Theme) -> Widget {
        let parts = self.parts();
        let cards = Wrap::new(parts.map(|(count, unit)| part(theme, count, unit)))
            .spacing(12.0)
            .run_spacing(12.0);
        // Read without the seconds, which would be old before they are heard.
        let spoken: Vec<String> = parts[..3]
            .iter()
            .map(|(count, unit)| format!("{count} {unit}"))
            .collect();
        Semantics::new(ExcludeSemantics::new(cards))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken.join(", "))
            .into()
    }
}

fn part(theme: &Theme, count: u64, unit: &str) -> Widget {
    Column::new([
        card(theme, count),
        Text::new(unit)
            .style(Theme::small(theme.muted_foreground))
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}

fn card(theme: &Theme, count: u64) -> Widget {
    const WIDTH: f32 = 72.0;
    const HEIGHT: f32 = 76.0;
    let digits = Text::new(format!("{count:02}")).style(Theme::mono(
        Theme::title(theme.card_foreground)
            .font_size(34.0)
            .line_height_absolute(40.0),
    ));
    let face = Container::new()
        .width(WIDTH)
        .height(HEIGHT)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(mix(theme.card, theme.foreground, 5))
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(10.0)),
        )
        .child(digits);
    let face: Widget = over(face, theme.background, |line, canvas, size| {
        let middle = size.height / 2.0;
        let paint = Paint::new().color(*line).stroke().stroke_width(2.0);
        canvas.draw_line(
            Offset::new(0.0, middle),
            Offset::new(size.width, middle),
            &paint,
        );
    });
    // A new key per count, so each new card turns in once.
    let turning = glide(0.0, 1.0, Duration::from_millis(300), move |turned: f32| {
        Transform::scale_non_uniform(1.0, turned.max(0.05), face.clone()).into()
    });
    KeyedSubtree::new(ValueKey::new(count), turning).into()
}

impl From<FlipCountdown> for Widget {
    fn from(value: FlipCountdown) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
