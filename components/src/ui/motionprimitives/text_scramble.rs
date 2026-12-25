//! Text that settles out of a jumble of letters when it is first shown.

use super::super::{
    drawing::scatter,
    letters::{letters, position, run, spoken},
    motion::step,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// Assistive technology hears the text at once, never the jumble.
#[derive(Clone, Debug)]
pub struct TextScramble {
    text: String,
    duration: Duration,
    jumble: String,
    size: f32,
}

impl TextScramble {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            duration: Duration::from_millis(800),
            jumble: LETTERS.into(),
            size: 24.0,
        }
    }

    /// How long until the text has settled.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.max(Duration::from_millis(1));
        self
    }

    /// The characters of the jumble.
    #[must_use]
    pub fn jumble(mut self, characters: impl Into<String>) -> Self {
        self.jumble = characters.into();
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let value = self.clone();
        let settling = run(1.0, self.duration, move |phase| {
            let jumbles = usize::try_from(value.duration.as_millis() / 40).unwrap_or(1);
            let (turn, _) = step(phase, jumbles.max(1));
            Text::new(scrambled(&value.text, &value.jumble, phase, turn))
                .style(style.clone())
                .into()
        });
        spoken(self.text.clone(), settling)
    }
}

/// `text` with all but the first `settled` part of it, from 0 to 1, replaced
/// by letters of `jumble` that differ at every `turn`. Spaces stay.
#[must_use]
pub fn scrambled(text: &str, jumble: &str, settled: f32, turn: usize) -> String {
    let (letters, jumble) = (letters(text), self::letters(jumble));
    let settled = settled * position(letters.len());
    let shown = letters.iter().enumerate().map(|(index, letter)| {
        if position(index) < settled || letter.trim().is_empty() || jumble.is_empty() {
            return letter.as_str();
        }
        let seed = u16::try_from(turn * 131 + index).unwrap_or(u16::MAX);
        let (picked, _) = step(scatter(seed), jumble.len());
        jumble[picked].as_str()
    });
    shown.collect()
}

impl From<TextScramble> for Widget {
    fn from(value: TextScramble) -> Self {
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
