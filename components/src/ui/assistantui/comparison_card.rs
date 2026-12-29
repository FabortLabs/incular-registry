//! A few options next to each other, with the one to take.

use super::super::{
    badge::Badge,
    icon::{Glyph, icon},
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::prelude::*;

/// What speaks for an option, by the order of the traits.
#[derive(Clone, Debug)]
pub struct Candidate {
    name: String,
    headline: String,
    traits: Vec<Option<String>>,
}

impl Candidate {
    /// `headline` is what matters most, such as a price. A trait that is
    /// `None` is one that it does not have.
    #[must_use]
    pub fn new<'a>(
        name: impl Into<String>,
        headline: impl Into<String>,
        traits: impl IntoIterator<Item = Option<&'a str>>,
    ) -> Self {
        let traits = traits.into_iter();
        Self {
            name: name.into(),
            headline: headline.into(),
            traits: traits.map(|one| one.map(str::to_owned)).collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ComparisonCard {
    traits: Vec<String>,
    options: Vec<Candidate>,
    pick: usize,
    reason: String,
}

impl ComparisonCard {
    /// `pick` is the index of the option to take, because of `reason`.
    #[must_use]
    pub fn new(
        traits: impl IntoIterator<Item = impl Into<String>>,
        options: impl IntoIterator<Item = Candidate>,
        pick: usize,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            traits: traits.into_iter().map(Into::into).collect(),
            options: options.into_iter().collect(),
            pick,
            reason: reason.into(),
        }
    }

    fn column(&self, index: usize, option: &Candidate, theme: &Theme) -> Widget {
        let picked = index == self.pick;
        let name = Text::new(option.name.clone()).style(Theme::label(theme.card_foreground));
        let badge: Option<Widget> = picked.then(|| Badge::new("Take this").into());
        let name = std::iter::once(Expanded::new(name).into()).chain(badge);
        // As high as with the badge, so that the lines stay level.
        let name = SizedBox::new()
            .height(24.0)
            .child(Row::new(name).spacing(6.0));
        let headline =
            Text::new(option.headline.clone()).style(Theme::title(theme.card_foreground));
        let traits = self.traits.iter().enumerate().map(|(index, label)| {
            let has = option.traits.get(index).and_then(Option::as_ref);
            let (glyph, color, text) = has
                .map_or((Glyph::Minus, theme.muted_foreground, label), |has| {
                    (Glyph::Check, theme.card_foreground, has)
                });
            let said = if has.is_some() { "Yes" } else { "No" };
            let sign = Semantics::new(icon(glyph, 14.0, color))
                .role(SemanticRole::Image)
                .label(said);
            let text = Text::new(text.clone()).style(Theme::small(color));
            Row::new([Widget::from(sign), Expanded::new(text).into()])
                .spacing(6.0)
                .into()
        });
        let parts = [name.into(), headline.into(), stack(traits, 6.0)];
        let line = if picked { theme.primary } else { theme.border };
        let column = Container::new()
            .padding(EdgeInsets::all(14.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(if picked { 2.0 } else { 1.0 }, line))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(stack(parts, 10.0));
        Expanded::new(column).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let options = self.options.iter().enumerate();
        let options = options.map(|(index, option)| self.column(index, option, theme));
        let options = Row::new(options)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        let reason = Text::new(self.reason.clone()).style(Theme::text(theme.muted_foreground));
        let parts = [Widget::from(options), reason.into()];
        panel(theme, "Comparison", stack(parts, 14.0))
    }
}

impl From<ComparisonCard> for Widget {
    fn from(value: ComparisonCard) -> Self {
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
