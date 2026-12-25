# Sliding number

A number whose digits roll to their new value like a counter.

```sh
cargo incular add motionprimitives/sliding_number
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::{button::Button, motionprimitives::sliding_number::SlidingNumber};
use incular::prelude::*;

pub fn preview() -> Widget {
    let price = Signal::new(128.4_f64);
    Builder::new(move |_| {
        let raise = price.clone();
        Column::new([
            Widget::from(SlidingNumber::new(price.get()).decimals(2).size(48.0)),
            Button::new("Raise by 7.35")
                .on_press(move || raise.update(|price| *price += 7.35))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
    })
    .into()
}
```

## ui/motionprimitives/sliding_number.rs

```rust
//! A number whose digits roll to their new value like a counter.

use super::super::{
    letters::{position, spoken},
    motion::{glide, step},
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{cell::Cell, time::Duration};

/// Assistive technology hears the number itself.
#[derive(Clone, Copy, Debug)]
pub struct SlidingNumber {
    value: f64,
    decimals: usize,
    digits: usize,
    size: f32,
}

impl SlidingNumber {
    #[must_use]
    pub const fn new(value: f64) -> Self {
        Self {
            value,
            decimals: 0,
            digits: 1,
            size: 32.0,
        }
    }

    /// How many digits follow the decimal point.
    #[must_use]
    pub const fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Fills up with zeros to at least this many digits before the point.
    #[must_use]
    pub const fn digits(mut self, digits: usize) -> Self {
        self.digits = digits;
        self
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The number as it is written once it has settled.
    #[must_use]
    pub fn text(&self) -> String {
        let point = usize::from(self.decimals > 0);
        let width = self.digits + self.decimals + point;
        let number = format!("{:0>width$.*}", self.decimals, self.value.abs());
        let negative = self.value < 0.0 && number.contains(|digit| ('1'..='9').contains(&digit));
        if negative {
            format!("-{number}")
        } else {
            number
        }
    }

    fn build(self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.25)
            .font_weight(FontWeight::SEMI_BOLD)
            .font_features("\"tnum\"")
            .color(theme.foreground);
        let text = self.text();
        // From the last digit on, so each keeps its place when the number
        // gets longer.
        let characters = text.chars().rev().map(|character| {
            let digit = character
                .to_digit(10)
                .and_then(|digit| u8::try_from(digit).ok());
            digit.map_or_else(
                || Text::new(character.to_string()).style(style.clone()).into(),
                |digit| rolling(digit, &style),
            )
        });
        let row = Row::new(characters).main_axis_size(MainAxisSize::Min);
        spoken(text.clone(), Directionality::new(TextDirection::Rtl, row))
    }
}

/// A digit that rolls the short way round when it changes.
fn rolling(digit: u8, style: &TextStyle) -> Widget {
    let style = style.clone();
    Widget::with_mounted_value(
        move || Cell::new(f32::from(digit)),
        move |place, _| {
            let around = (f32::from(digit) - place.get()).rem_euclid(10.0);
            let way = if around > 5.0 { around - 10.0 } else { around };
            place.set(place.get() + way);
            let style = style.clone();
            glide(
                place.get(),
                place.get(),
                Duration::from_millis(400),
                move |place| window(place.rem_euclid(10.0), &style),
            )
        },
    )
}

/// The one or two digits seen at `place` of the strip from 0 to 9.
fn window(place: f32, style: &TextStyle) -> Widget {
    let digit = |index: usize| {
        let text = Text::new((index % 10).to_string()).style(style.clone());
        let offset = Offset::new(0.0, position(index) - place);
        FractionalTranslation::new(offset, text)
    };
    let (first, _) = step(place / 10.0, 10);
    ClipRect::new(Stack::new([digit(first), digit(first + 1)]).clip_behavior(Clip::None)).into()
}

impl From<SlidingNumber> for Widget {
    fn from(value: SlidingNumber) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
