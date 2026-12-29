//! Panels in rows, for the figures and charts of one subject.

use super::super::{card::Card, evilcharts::chart::HEIGHT, theme::Theme};
use incular::prelude::*;

/// A chart, table or list with a title.
#[derive(Clone)]
pub struct Panel {
    title: String,
    description: Option<String>,
    child: Widget,
    share: u32,
}

impl Panel {
    #[must_use]
    pub fn new(title: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            description: None,
            child: child.into(),
            share: 1,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How much of its row it takes compared to the others. Defaults to 1.
    #[must_use]
    pub const fn share(mut self, share: u32) -> Self {
        self.share = share;
        self
    }
}

#[derive(Clone)]
enum Part {
    /// As high as they need to be.
    Cards(Vec<Widget>),
    /// As high as this.
    Panels(f32, Vec<Panel>),
}

/// As wide as its parent. What is in a row is put below each other where it is
/// narrow, so let the page scroll.
#[derive(Clone)]
pub struct Dashboard {
    title: String,
    aside: Option<Widget>,
    parts: Vec<Part>,
}

impl Dashboard {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            aside: None,
            parts: Vec::new(),
        }
    }

    /// Goes across from the title, such as a choice of the period.
    #[must_use]
    pub fn aside(mut self, aside: impl Into<Widget>) -> Self {
        self.aside = Some(aside.into());
        self
    }

    /// Adds a row of small cards, such as [`StatFlow`](super::stat_flow::StatFlow)s.
    #[must_use]
    pub fn cards<C: Into<Widget>>(mut self, cards: impl IntoIterator<Item = C>) -> Self {
        let cards = cards.into_iter().map(Into::into).collect();
        self.parts.push(Part::Cards(cards));
        self
    }

    /// Adds a row of panels, whose content is 240 high.
    #[must_use]
    pub fn panels(self, panels: impl IntoIterator<Item = Panel>) -> Self {
        self.panels_of(HEIGHT, panels)
    }

    /// Adds a row of panels, whose content is `height` high.
    #[must_use]
    pub fn panels_of(mut self, height: f32, panels: impl IntoIterator<Item = Panel>) -> Self {
        let panels = panels.into_iter().collect();
        self.parts.push(Part::Panels(height, panels));
        self
    }

    fn build(&self, wide: f32, theme: &Theme) -> Widget {
        const GAP: f32 = 16.0;
        let title =
            Semantics::new(Text::new(self.title.clone()).style(Theme::title(theme.foreground)))
                .role(SemanticRole::Heading);
        let title = std::iter::once(Expanded::new(title).into()).chain(self.aside.clone());
        let title = Row::new(title).spacing(GAP);
        let parts = self.parts.iter().map(|part| match part {
            Part::Cards(cards) => {
                let columns = if wide < 720.0 { 2 } else { cards.len().max(1) };
                let columns = if wide < 420.0 { 1 } else { columns };
                let rows = cards.chunks(columns).map(|cards| {
                    let missing = columns - cards.len();
                    let cards = cards.iter().map(|card| Expanded::new(card.clone()));
                    let none = (0..missing).map(|_| Expanded::new(SizedBox::shrink()));
                    Row::new(cards.chain(none)).spacing(GAP)
                });
                Column::new(rows)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(GAP)
                    .into()
            }
            Part::Panels(height, panels) => {
                let panels = panels.iter().map(|panel| {
                    let content = SizedBox::new().height(*height).child(panel.child.clone());
                    let mut card = Card::new().title(panel.title.clone()).child(content);
                    if let Some(description) = &panel.description {
                        card = card.description(description.clone());
                    }
                    (panel.share, card)
                });
                if wide < 720.0 {
                    Column::new(panels.map(|(_, card)| card))
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch)
                        .spacing(GAP)
                        .into()
                } else {
                    let panels = panels.map(|(share, card)| Expanded::new(card).flex(share));
                    Row::new(panels)
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .spacing(GAP)
                        .into()
                }
            }
        });
        let parts: Vec<Widget> = std::iter::once(title.into()).chain(parts).collect();
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(GAP)
            .into()
    }
}

impl From<Dashboard> for Widget {
    fn from(value: Dashboard) -> Self {
        LayoutBuilder::new(move |context, room| value.build(room.max_width(), &Theme::of(context)))
            .into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
