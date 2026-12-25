# Cradle text

Letters on strings, whose ends swing and knock each other away.

```sh
cargo incular add kokonutui/cradle_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::kokonutui::cradle_text::CradleText;
use incular::prelude::*;

pub fn preview() -> Widget {
    CradleText::new("MOTION").into()
}
```

## ui/kokonutui/cradle_text.rs

```rust
//! Letters on strings, whose ends swing and knock each other away.

use super::super::{
    letters::{letters, places, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::TAU, time::Duration};

/// The first and the last letter take turns, as in a Newton's cradle.
#[derive(Clone, Debug)]
pub struct CradleText {
    text: String,
    size: f32,
    string: f32,
    period: Duration,
}

impl CradleText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 44.0,
            string: 80.0,
            period: Duration::from_millis(1600),
        }
    }

    /// Defaults to 44.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long the strings are. Defaults to 80.
    #[must_use]
    pub const fn string(mut self, string: f32) -> Self {
        self.string = string;
        self
    }

    /// How long it takes until the first letter swings again. Defaults to
    /// 1.6 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const FAR: f32 = 0.6;
        let height = self.size * 1.1;
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let last = letters.len().saturating_sub(1);
        let string = self.string;
        let hung: Vec<Widget> = letters
            .iter()
            .enumerate()
            .map(|(index, letter)| {
                let width = places[index + 1] - places[index];
                let letter = Text::new(letter.clone())
                    .style(style.clone())
                    .max_lines(Some(1))
                    .soft_wrap(false)
                    .align(TextAlign::Center);
                let thread = Container::new()
                    .width(1.0)
                    .height(string)
                    .color(theme.muted_foreground);
                let hung = Column::new([Widget::from(thread), letter.into()])
                    .main_axis_size(MainAxisSize::Min);
                SizedBox::new().width(width).child(hung).into()
            })
            .collect();
        let bar = Container::new().height(4.0).decoration(
            BoxDecoration::new()
                .color(theme.foreground)
                .border_radius(BorderRadius::circular(2.0)),
        );
        let width = places.last().copied().unwrap_or_default();
        let swinging = Looping::new(self.period, move |phase| {
            let swing = (phase * TAU).sin() * FAR;
            let hung = hung.iter().enumerate().map(|(index, letter)| {
                // The first one swings to the left, where the angle is above 0.
                let angle = match index {
                    0 => swing.max(0.0),
                    _ if index == last => swing.min(0.0),
                    _ => 0.0,
                };
                let hung =
                    Transform::rotation(angle, letter.clone()).alignment(Alignment::TOP_CENTER);
                Positioned::new(hung).left(places[index]).top(4.0)
            });
            let bar = Positioned::new(bar.clone()).left(0.0).right(0.0).top(0.0);
            SizedBox::new()
                .width(width)
                .height(4.0 + string + height)
                .child(Stack::new(hung.chain([bar])).clip_behavior(Clip::None))
                .into()
        });
        // Room for the letters that swing out.
        let room = (string + height) * FAR.sin();
        let swinging = Padding::new(EdgeInsets::symmetric(room, 0.0), swinging);
        spoken(self.text.clone(), swinging)
    }
}

impl From<CradleText> for Widget {
    fn from(value: CradleText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
