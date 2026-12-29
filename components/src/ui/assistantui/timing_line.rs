//! What an answer took, in one quiet line.

use super::super::theme::Theme;
use incular::prelude::*;

/// Such as the time to the first word, and the words in a second.
#[derive(Clone, Debug, Default)]
pub struct TimingLine {
    parts: Vec<(String, String)>,
}

impl TimingLine {
    #[must_use]
    pub const fn new() -> Self {
        Self { parts: Vec::new() }
    }

    #[must_use]
    pub fn part(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parts.push((name.into(), value.into()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let parts = self.parts.iter().map(|(name, value)| {
            let name = Text::new(name.clone()).style(Theme::small(theme.muted_foreground));
            let value = Text::new(value.clone()).style(Theme::small(theme.foreground));
            Row::new([name, value])
                .main_axis_size(MainAxisSize::Min)
                .spacing(5.0)
        });
        Wrap::new(parts).spacing(16.0).run_spacing(4.0).into()
    }
}

impl From<TimingLine> for Widget {
    fn from(value: TimingLine) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
