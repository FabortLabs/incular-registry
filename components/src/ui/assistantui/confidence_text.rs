//! A text that says how sure each part of it is.

use super::super::{
    drawing::fade,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confidence {
    /// It stands in a source.
    Grounded,
    /// It follows from one.
    Inferred,
    Guessed,
}

impl Confidence {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grounded => "Grounded",
            Self::Inferred => "Inferred",
            Self::Guessed => "A guess",
        }
    }

    fn color(self) -> Color {
        hex(match self {
            Self::Grounded => 0x0010_b981,
            Self::Inferred => 0x00f5_9e0b,
            Self::Guessed => 0x00ef_4444,
        })
    }
}

/// What is said, how sure it is, and why.
#[derive(Clone, Debug)]
pub struct Claim {
    text: String,
    confidence: Confidence,
    basis: String,
}

impl Claim {
    #[must_use]
    pub fn new(text: impl Into<String>, confidence: Confidence, basis: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            confidence,
            basis: basis.into(),
        }
    }
}

/// Press a sentence to see what it rests on.
#[derive(Clone, Debug)]
pub struct ConfidenceText {
    claims: Rc<[Claim]>,
}

impl ConfidenceText {
    #[must_use]
    pub fn new(claims: impl IntoIterator<Item = Claim>) -> Self {
        Self {
            claims: claims.into_iter().collect(),
        }
    }

    fn build(&self, chosen: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let now = chosen.get();
        let claims = self.claims.iter().enumerate().map(|(index, claim)| {
            let here = now == Some(index);
            let (own, signal) = (claim.clone(), chosen.clone());
            Pressable::new(claim.text.clone(), move |theme, state| {
                let color = own.confidence.color();
                let ink = if here || state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let line = BoxDecoration::new().color(if here {
                    fade(color, 0.12)
                } else {
                    Color::TRANSPARENT
                });
                let under = Container::new().height(2.0).color(color);
                let text = Text::new(own.text.clone()).style(Theme::text(ink));
                let text = Container::new()
                    .padding(EdgeInsets::symmetric(2.0, 3.0))
                    .decoration(line)
                    .child(text);
                let parts = [
                    Widget::from(text),
                    Positioned::new(under)
                        .left(2.0)
                        .right(2.0)
                        .bottom(0.0)
                        .into(),
                ];
                Stack::new(parts).into()
            })
            .semantics(move |semantics| semantics.expanded(here))
            .on_press(move || {
                signal.set((!here).then_some(index));
            })
        });
        let text = Wrap::new(claims).spacing(4.0).run_spacing(6.0);
        let basis = now.and_then(|index| self.claims.get(index));
        let basis: Option<Widget> = basis.map(|claim| {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(claim.confidence.color())
                    .border_radius(BorderRadius::circular(4.0)),
            );
            let words = format!("{}: {}", claim.confidence.name(), claim.basis);
            let words = Text::new(words).style(Theme::small(theme.muted_foreground));
            Row::new([Widget::from(dot), Expanded::new(words).into()])
                .spacing(8.0)
                .into()
        });
        let basis = basis.unwrap_or_else(|| {
            let hint = "Press a sentence to see what it rests on.";
            Text::new(hint)
                .style(Theme::small(theme.muted_foreground))
                .into()
        });
        let basis = Semantics::new(basis).live_region(true);
        Column::new([Widget::from(text), basis.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(14.0)
            .into()
    }
}

impl From<ConfidenceText> for Widget {
    fn from(value: ConfidenceText) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |chosen, context| value.build(chosen, &Theme::of(context)),
        )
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
