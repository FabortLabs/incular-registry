//! A calculation, one step under the other, with why each follows.

use super::super::{
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, IntrinsicWidth},
};

/// A part of an expression.
#[derive(Clone, Debug)]
pub enum Term {
    /// As it is written.
    Plain(String),
    /// One over the other, with a line between them.
    Fraction(Vec<Self>, Vec<Self>),
    /// Small and high, such as a power.
    Above(String),
    /// Small and low, such as an index.
    Below(String),
}

impl Term {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self::Plain(text.into())
    }

    #[must_use]
    pub fn fraction(
        over: impl IntoIterator<Item = Self>,
        under: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::Fraction(over.into_iter().collect(), under.into_iter().collect())
    }

    #[must_use]
    pub fn above(text: impl Into<String>) -> Self {
        Self::Above(text.into())
    }

    #[must_use]
    pub fn below(text: impl Into<String>) -> Self {
        Self::Below(text.into())
    }

    /// How it is read aloud.
    fn said(&self) -> String {
        match self {
            Self::Plain(text) => text.clone(),
            Self::Fraction(over, under) => format!("{} over {}", said(over), said(under)),
            Self::Above(text) => format!("to the {text}"),
            Self::Below(text) => format!("sub {text}"),
        }
    }

    fn look(&self, size: f32, color: Color) -> Widget {
        /// A small sign is this much of a large one.
        const SMALL: f32 = 0.7;
        let text = |text: &str, size: f32| {
            let style = Theme::text(color).font_size(size).line_height(Some(1.2));
            Text::new(text).style(style)
        };
        match self {
            Self::Plain(plain) => text(plain, size).into(),
            Self::Above(small) => {
                let room = EdgeInsets::only(0.0, 0.0, 0.0, size * 0.7);
                Padding::new(room, text(small, size * SMALL)).into()
            }
            Self::Below(small) => {
                let room = EdgeInsets::only(0.0, size * 0.7, 0.0, 0.0);
                Padding::new(room, text(small, size * SMALL)).into()
            }
            Self::Fraction(over, under) => {
                let line = Container::new().height(1.2).color(color);
                let parts = [
                    Center::new(row(over, size * 0.9, color))
                        .height_factor(1.0)
                        .into(),
                    Widget::from(line),
                    Center::new(row(under, size * 0.9, color))
                        .height_factor(1.0)
                        .into(),
                ];
                let fraction = Column::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(2.0);
                let fraction = IntrinsicWidth::new(fraction);
                Padding::new(EdgeInsets::symmetric(6.0, 0.0), fraction).into()
            }
        }
    }
}

fn said(terms: &[Term]) -> String {
    let words: Vec<String> = terms.iter().map(Term::said).collect();
    words.join(" ")
}

fn row(terms: &[Term], size: f32, color: Color) -> Widget {
    let terms = terms.iter().map(|term| term.look(size, color));
    Row::new(terms).main_axis_size(MainAxisSize::Min).into()
}

/// Shows as many steps as it is given, so add them one by one.
#[derive(Clone, Debug)]
pub struct WorkedSteps {
    title: String,
    steps: Vec<(Vec<Term>, Option<String>)>,
}

impl WorkedSteps {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            steps: Vec::new(),
        }
    }

    #[must_use]
    pub fn step(mut self, terms: impl IntoIterator<Item = Term>) -> Self {
        self.steps.push((terms.into_iter().collect(), None));
        self
    }

    /// A step, and why it follows from the one before.
    #[must_use]
    pub fn because(
        mut self,
        terms: impl IntoIterator<Item = Term>,
        why: impl Into<String>,
    ) -> Self {
        let terms = terms.into_iter().collect();
        self.steps.push((terms, Some(why.into())));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const SIZE: f32 = 19.0;
        let title = Text::new(self.title.clone()).style(Theme::label(theme.card_foreground));
        let steps = self.steps.iter().map(|(terms, why)| {
            let look = ExcludeSemantics::new(row(terms, SIZE, theme.card_foreground));
            let look = Semantics::new(look).label(said(terms));
            let why: Option<Widget> = why.as_ref().map(|why| {
                let why = Text::new(why.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .align(TextAlign::End);
                Expanded::new(why).into()
            });
            Row::new(std::iter::once(look.into()).chain(why))
                .spacing(16.0)
                .into()
        });
        let parts = [title.into(), stack(steps, 14.0)];
        panel(theme, &self.title, stack(parts, 14.0))
    }
}

impl From<WorkedSteps> for Widget {
    fn from(value: WorkedSteps) -> Self {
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
