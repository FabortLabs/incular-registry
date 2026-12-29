//! A report that is being written, part by part.

use super::super::{
    icon::{Glyph, icon},
    spinner::Spinner,
    theme::Theme,
    toolui::panel::{heading, panel, stack},
};
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Progress {
    Waiting,
    Writing,
    Done,
}

/// One part of a [`ResearchReport`].
#[derive(Clone, Debug)]
pub struct Section {
    title: String,
    progress: Progress,
    sources: u16,
    text: Option<String>,
}

impl Section {
    /// `sources` is how many it rests on.
    #[must_use]
    pub fn new(title: impl Into<String>, progress: Progress, sources: u16) -> Self {
        Self {
            title: title.into(),
            progress,
            sources,
            text: None,
        }
    }

    /// How it begins.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
}

#[derive(Clone, Debug)]
pub struct ResearchReport {
    title: String,
    sections: Vec<Section>,
}

impl ResearchReport {
    #[must_use]
    pub fn new(title: impl Into<String>, sections: impl IntoIterator<Item = Section>) -> Self {
        Self {
            title: title.into(),
            sections: sections.into_iter().collect(),
        }
    }

    /// How far it is, in words.
    #[must_use]
    pub fn status(&self) -> String {
        let done = |section: &&Section| section.progress == Progress::Done;
        let done = self.sections.iter().filter(done).count();
        let sources: u32 = self.sections.iter().map(|one| u32::from(one.sources)).sum();
        format!(
            "{done} of {} parts, {}",
            self.sections.len(),
            counted(sources)
        )
    }

    fn build(&self, theme: &Theme) -> Widget {
        let gray = Theme::small(theme.muted_foreground);
        let rows = self.sections.iter().map(|section| {
            let (sign, ink) = match section.progress {
                Progress::Done => (
                    icon(Glyph::Check, 14.0, theme.card_foreground),
                    theme.card_foreground,
                ),
                Progress::Writing => (
                    Spinner::new("Writing").size(14.0).into(),
                    theme.card_foreground,
                ),
                Progress::Waiting => (
                    SizedBox::new()
                        .width(14.0)
                        .child(
                            Center::new(icon(Glyph::Dot, 5.0, theme.muted_foreground))
                                .height_factor(1.0),
                        )
                        .into(),
                    theme.muted_foreground,
                ),
            };
            let title = Text::new(section.title.clone()).style(Theme::label(ink));
            let sources = (section.sources > 0).then(|| {
                let sources = counted(section.sources.into());
                Text::new(sources).style(gray.clone()).into()
            });
            let line = Row::new(
                [sign, Expanded::new(title).into()]
                    .into_iter()
                    .chain(sources),
            )
            .spacing(10.0);
            let text = section.text.as_ref().map(|text| {
                let text = Text::new(text.clone()).style(gray.clone());
                Padding::new(EdgeInsets::only(24.0, 0.0, 0.0, 0.0), text).into()
            });
            stack(std::iter::once(line.into()).chain(text), 4.0)
        });
        let head = heading(theme, &self.title, Some(&self.status()));
        panel(theme, &self.title, stack([head, stack(rows, 12.0)], 16.0))
    }
}

fn counted(sources: u32) -> String {
    match sources {
        1 => "1 source".to_owned(),
        count => format!("{count} sources"),
    }
}

impl From<ResearchReport> for Widget {
    fn from(value: ResearchReport) -> Self {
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
