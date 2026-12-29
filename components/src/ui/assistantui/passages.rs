//! The passages an answer rests on, and how well each fits.

use super::{
    super::{
        marks::{Mark, mark},
        theme::{Theme, hex},
        toolui::panel::{panel, stack},
    },
    meter::meter,
};
use incular::prelude::*;

/// A piece of a document.
#[derive(Clone, Debug)]
pub struct Passage {
    source: String,
    place: String,
    fit: f32,
    text: String,
}

impl Passage {
    /// `place` is where in the source it stands, such as "page 4". `fit` is
    /// from 0 to 1.
    #[must_use]
    pub fn new(
        source: impl Into<String>,
        place: impl Into<String>,
        fit: f32,
        text: impl Into<String>,
    ) -> Self {
        Self {
            source: source.into(),
            place: place.into(),
            fit: fit.clamp(0.0, 1.0),
            text: text.into(),
        }
    }
}

/// The best passages for `query`, as they are given.
#[derive(Clone, Debug)]
pub struct Passages {
    query: String,
    found: Vec<Passage>,
}

impl Passages {
    #[must_use]
    pub fn new(query: impl Into<String>, found: impl IntoIterator<Item = Passage>) -> Self {
        Self {
            query: query.into(),
            found: found.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// From here on a passage fits well.
        const GOOD: f32 = 0.8;
        let gray = Theme::small(theme.muted_foreground);
        let count = match self.found.len() {
            0 => "Nothing fits".to_owned(),
            1 => "1 passage".to_owned(),
            count => format!("{count} passages"),
        };
        let query = Text::new(self.query.clone()).style(Theme::label(theme.foreground));
        let head = Row::new([
            mark(Mark::Search, 15.0, theme.muted_foreground),
            Expanded::new(query).into(),
            Widget::from(Text::new(count).style(gray.clone())),
        ])
        .spacing(8.0);
        let cards = self.found.iter().map(|passage| {
            let fit = format!("{:.2}", passage.fit);
            let color = if passage.fit >= GOOD {
                hex(0x0010_b981)
            } else {
                theme.muted_foreground
            };
            let line = Row::new([
                Text::new(passage.source.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Widget::from(Expanded::new(
                    Text::new(passage.place.clone()).style(gray.clone()),
                )),
                Text::new(fit.clone())
                    .style(Theme::small(theme.card_foreground))
                    .into(),
            ])
            .spacing(8.0);
            let text = Text::new(passage.text.clone())
                .style(Theme::text(theme.muted_foreground))
                .max_lines(Some(3))
                .overflow(TextOverflow::Ellipsis);
            let parts = [
                line.into(),
                text.into(),
                meter(theme, "How well it fits", &fit, passage.fit, color),
            ];
            panel(theme, &passage.source, stack(parts, 10.0))
        });
        stack(std::iter::once(head.into()).chain(cards), 10.0)
    }
}

impl From<Passages> for Widget {
    fn from(value: Passages) -> Self {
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
