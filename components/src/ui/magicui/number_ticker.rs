//! A number that counts to its value.

use super::super::{motion::glide, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct NumberTicker {
    value: f64,
    start: f64,
    decimals: usize,
    prefix: String,
    suffix: String,
    size: f32,
}

impl NumberTicker {
    #[must_use]
    pub fn new(value: f64) -> Self {
        Self {
            value,
            start: 0.0,
            decimals: 0,
            prefix: String::new(),
            suffix: String::new(),
            size: 32.0,
        }
    }

    /// Where the count begins. Above the value, it counts down.
    #[must_use]
    pub fn start(mut self, start: f64) -> Self {
        self.start = start;
        self
    }

    #[must_use]
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Text before the number, such as a currency sign.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number, such as a unit.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn text(&self, value: f64) -> String {
        let number = grouped(value, self.decimals);
        format!("{}{number}{}", self.prefix, self.suffix)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::SEMI_BOLD)
            .font_features("\"tnum\"")
            .color(theme.foreground);
        let drawn = self.clone();
        let counting = glide(
            self.start,
            self.value,
            Duration::from_millis(1500),
            move |value| {
                Text::new(drawn.text(value))
                    .style(style.clone())
                    .max_lines(Some(1))
                    .into()
            },
        );
        // Only the final value is read out.
        Semantics::new(ExcludeSemantics::new(counting))
            .label(self.text(self.value))
            .into()
    }
}

/// `1234567.8` as `1,234,567.8`.
#[must_use]
pub fn grouped(value: f64, decimals: usize) -> String {
    let digits = format!("{:.decimals$}", value.abs());
    let (whole, fraction) = digits
        .split_once('.')
        .map_or((digits.as_str(), None), |(whole, rest)| (whole, Some(rest)));
    let mut text = String::new();
    if value < 0.0 && digits.contains(|digit| ('1'..='9').contains(&digit)) {
        text.push('-');
    }
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) && digit.is_ascii_digit() {
            text.push(',');
        }
        text.push(digit);
    }
    if let Some(fraction) = fraction {
        text.push('.');
        text.push_str(fraction);
    }
    text
}

impl From<NumberTicker> for Widget {
    fn from(value: NumberTicker) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
