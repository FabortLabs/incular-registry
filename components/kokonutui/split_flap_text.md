# Split flap text

Text on a board of flaps, as in old railway stations.

```sh
cargo incular add kokonutui/split_flap_text
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::{button::Button, kokonutui::split_flap_text::SplitFlapText};
use incular::prelude::*;

const STOPS: [&str; 3] = ["Lisbon 9:40", "Oslo 10:15", "Naples 11:05"];

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |at, _| {
            let next = at.clone();
            let stop = STOPS.get(at.get()).copied().unwrap_or_default();
            Column::new([
                Widget::from(SplitFlapText::new(stop).length(12)),
                Button::new("Next train")
                    .on_press(move || next.update(|at| *at = (*at + 1) % STOPS.len()))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
        },
    )
}
```

## ui/kokonutui/split_flap_text.rs

```rust
//! Text on a board of flaps, as in old railway stations.

use super::super::{
    letters::{position, run, spoken},
    theme::hex,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::time::Duration;

/// Give it another text to see its flaps turn. It shows capital letters,
/// digits and some signs.
#[derive(Clone, Debug)]
pub struct SplitFlapText {
    text: String,
    length: Option<usize>,
    size: f32,
}

/// The letters on a flap, in the order in which they turn up.
const LETTERS: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:!?-/&";

impl SplitFlapText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            length: None,
            size: 28.0,
        }
    }

    /// How many flaps there are. Defaults to one for each letter.
    #[must_use]
    pub const fn length(mut self, flaps: usize) -> Self {
        self.length = Some(flaps);
        self
    }

    /// The font size. Defaults to 28.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The letter that flap `index` stops at.
    fn goal(&self, index: usize) -> usize {
        let letter = self.text.chars().nth(index).unwrap_or(' ');
        let letter = letter.to_ascii_uppercase();
        LETTERS
            .chars()
            .position(|other| other == letter)
            .unwrap_or(0)
    }

    fn half(&self, letter: usize, upper: bool) -> Widget {
        let (width, height) = (self.size * 0.86, self.size * 1.4);
        let letter = LETTERS.chars().nth(letter).unwrap_or(' ');
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::W600)
            .line_height_absolute(height)
            .color(hex(0x00fa_fafa));
        let letter = Text::new(letter.to_string())
            .style(style)
            .align(TextAlign::Center)
            .max_lines(Some(1));
        let face = Container::new()
            .width(width)
            .height(height)
            .color(if upper {
                hex(0x0026_2626)
            } else {
                hex(0x001c_1c1c)
            })
            .child(letter);
        let alignment = if upper {
            Alignment::TOP_CENTER
        } else {
            Alignment::BOTTOM_CENTER
        };
        ClipRect::new(
            Align::new(alignment, face)
                .height_factor(0.5)
                .width_factor(1.0),
        )
        .into()
    }

    /// Flap `index` as it goes from one letter to the next. `part` is from 0
    /// to 1.
    fn flap(&self, from: usize, to: usize, part: f32) -> Widget {
        // The upper half falls down in front of the next letter.
        let falling = if part < 0.5 {
            let half = Transform::scale_non_uniform(
                1.0,
                part.mul_add(-2.0, 1.0).max(0.01),
                self.half(from, true),
            );
            Positioned::new(half.alignment(Alignment::BOTTOM_CENTER)).top(0.0)
        } else {
            let half = Transform::scale_non_uniform(
                1.0,
                part.mul_add(2.0, -1.0).max(0.01),
                self.half(to, false),
            );
            Positioned::new(half.alignment(Alignment::TOP_CENTER)).bottom(0.0)
        };
        let still = Column::new([self.half(to, true), self.half(from, false)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(1.0);
        let flap = Container::new()
            .color(Color::BLACK)
            .child(Stack::new([Widget::from(still), falling.into()]));
        ClipRRect::new(BorderRadius::circular(self.size * 0.12), flap).into()
    }

    fn place(&self, index: usize) -> Widget {
        /// How long one letter takes to turn.
        const TURN: f32 = 0.07;
        let goal = self.goal(index);
        let turns = position(goal).max(1.0);
        let own = self.clone();
        // Every flap goes through all letters before its own.
        let turning = run(1.0, Duration::from_secs_f32(turns * TURN), move |phase| {
            let at = phase * position(goal);
            let from = (0..goal).rev().find(|letter| position(*letter) <= at);
            let from = from.unwrap_or(0);
            own.flap(
                from,
                (from + 1).min(goal),
                (at - position(from)).clamp(0.0, 1.0),
            )
        });
        KeyedSubtree::new(ValueKey::new((index, goal)), turning).into()
    }
}

impl From<SplitFlapText> for Widget {
    fn from(value: SplitFlapText) -> Self {
        let length = value.length.unwrap_or_else(|| value.text.chars().count());
        let flaps = Row::new((0..length).map(|index| value.place(index)))
            .main_axis_size(MainAxisSize::Min)
            .spacing(3.0);
        spoken(value.text, flaps)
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
