# Chart

The series, colours, scale and legend that the charts share.

```sh
cargo incular add evilcharts/chart
```

- Works with incular 0.1.6
- Also adds: theme

## ui/evilcharts/chart.rs

```rust
//! The series, colours, scale and legend that the charts share.

use super::super::theme::{Theme, hex};
use incular::prelude::*;
use std::rc::Rc;

/// How high a chart is where its parent sets no limit, as in a page that
/// scrolls.
pub const HEIGHT: f32 = 240.0;

/// One named row of numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Rc<[f32]>,
}

impl Series {
    #[must_use]
    pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            name: name.into(),
            values: values.into_iter().collect(),
        }
    }

    /// The value at `index`, or 0 if there is none or it is not a number.
    #[must_use]
    pub fn at(&self, index: usize) -> f32 {
        self.values
            .get(index)
            .copied()
            .filter(|value| value.is_finite())
            .unwrap_or_default()
    }
}

/// Whether `theme` is light on dark.
fn is_dark(theme: &Theme) -> bool {
    theme.foreground.red > theme.background.red
}

/// The colour of a series, by its place.
///
/// The order keeps neighbours apart for people who are colour-blind, so
/// change it with care. There are eight; the rest are grey, because more
/// could not be told apart: put them together as "Other".
#[must_use]
pub fn color(theme: &Theme, index: usize) -> Color {
    const LIGHT: [u32; 8] = [
        0x25_7d_e0, 0xf4_72_30, 0x00_b8_94, 0xf2_a6_00, 0xee_7f_ac, 0x00_8a_17, 0x6a_4c_e2,
        0xec_46_47,
    ];
    const DARK: [u32; 8] = [
        0x33_8c_ed, 0xe7_66_24, 0x00_a8_88, 0xd2_8e_05, 0xe2_4d_8b, 0x0a_ac_23, 0x98_87_ef,
        0xeb_62_63,
    ];
    let colors = if is_dark(theme) { DARK } else { LIGHT };
    colors
        .get(index)
        .map_or(theme.muted_foreground, |color| hex(*color))
}

/// The ends of an axis and the round numbers along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub low: f32,
    pub high: f32,
    pub step: f32,
}

impl Scale {
    /// The smallest round scale that holds 0 and every value.
    #[must_use]
    pub fn around(values: impl IntoIterator<Item = f32>) -> Self {
        Self::fitting(values.into_iter().chain([0.0]))
    }

    /// The smallest round scale that holds every value. Not for bars, whose
    /// length means nothing without a 0.
    #[must_use]
    pub fn fitting(values: impl IntoIterator<Item = f32>) -> Self {
        let (low, high) = values
            .into_iter()
            .filter(|value| value.is_finite())
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            });
        let low = if low.is_finite() { low } else { 0.0 };
        let span = if high > low { high - low } else { 1.0 };
        let rough = span / 4.0;
        let power = 10.0_f32.powf(rough.log10().floor());
        let step = [1.0, 2.0, 2.5, 5.0]
            .into_iter()
            .map(|factor| factor * power)
            .find(|step| *step >= rough * 0.999)
            .unwrap_or(10.0 * power);
        Self {
            low: (low / step).floor() * step,
            high: (high.max(low + span) / step).ceil() * step,
            step,
        }
    }

    /// Where `value` lies between the ends, from 0 to 1.
    #[must_use]
    pub fn share(&self, value: f32) -> f32 {
        (value - self.low) / (self.high - self.low)
    }

    /// The round numbers, from the low end to the high one.
    pub fn ticks(self) -> impl DoubleEndedIterator<Item = f32> {
        let count = (0_u8..=20)
            .rfind(|count| {
                f32::from(*count).mul_add(self.step, self.low) <= self.step.mul_add(0.01, self.high)
            })
            .unwrap_or_default();
        (0..=count).map(move |index| f32::from(index).mul_add(self.step, self.low))
    }
}

/// A count or an index as a number to draw with.
#[must_use]
pub fn float(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

/// A number as an axis or tooltip shows it: `1,250`, `12.5K`, `3M`.
#[must_use]
pub fn number(value: f32) -> String {
    let (scaled, suffix) = match value.abs() {
        size if size >= 1e9 => (value / 1e9, "B"),
        size if size >= 1e6 => (value / 1e6, "M"),
        size if size >= 1e4 => (value / 1e3, "K"),
        _ => (value, ""),
    };
    let text = format!("{scaled:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    let (whole, rest) = text.split_at(text.find('.').unwrap_or(text.len()));
    if whole.trim_start_matches('-').len() == 4 {
        let (thousands, hundreds) = whole.split_at(whole.len() - 3);
        format!("{thousands},{hundreds}{rest}{suffix}")
    } else {
        format!("{text}{suffix}")
    }
}

/// A square of a series' colour.
#[must_use]
pub fn swatch(color: Color) -> Widget {
    Container::new()
        .width(10.0)
        .height(10.0)
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(2.0)),
        )
        .into()
}

/// The names of the series beside their colours, with values if there are any.
#[must_use]
pub fn legend(
    theme: &Theme,
    entries: impl IntoIterator<Item = (String, Option<String>)>,
) -> Widget {
    let entries = entries
        .into_iter()
        .enumerate()
        .map(|(index, (name, value))| {
            let mut parts = vec![
                swatch(color(theme, index)),
                Text::new(name)
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ];
            parts.extend(value.map(|value| {
                Text::new(value)
                    .style(Theme::small(theme.foreground).font_weight(FontWeight::MEDIUM))
                    .into()
            }));
            Row::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0)
        });
    Wrap::new(entries).spacing(16.0).run_spacing(4.0).into()
}

/// Everything in the chart as a sentence per category, which is what
/// assistive technology reads in place of the picture.
#[must_use]
pub fn description(categories: &[String], series: &[Series]) -> String {
    let lines = categories.iter().enumerate().map(|(index, category)| {
        let values: Vec<String> = series
            .iter()
            .map(|series| format!("{} {}", series.name, number(series.at(index))))
            .collect();
        format!("{category}: {}", values.join(", "))
    });
    lines.collect::<Vec<_>>().join("; ")
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
