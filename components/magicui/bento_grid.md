# Bento grid

Cards of different widths in a grid, each with a scene behind its text.

```sh
cargo incular add magicui/bento_grid
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    magicui::{
        bento_grid::{BentoCard, BentoGrid},
        dot_pattern::DotPattern, meteors::Meteors,
    },
};
use incular::prelude::*;

pub fn preview() -> Widget {
    BentoGrid::new([
        BentoCard::new("Saved", "Every change, as you type.").background(DotPattern::new()),
        BentoCard::new("Search", "Finds any file by its text.")
            .span(2)
            .background(Meteors::new())
            .action(
                Button::new("Try it")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small),
            ),
        BentoCard::new("Shared", "One link for the whole team.").span(2),
        BentoCard::new("Private", "Encrypted at rest."),
    ])
    .row_height(180.0)
    .into()
}
```

## ui/magicui/bento_grid.rs

```rust
//! Cards of different widths in a grid, each with a scene behind its text.

use super::super::theme::Theme;
use incular::{config::StackFit, prelude::*, widgets::ExcludeSemantics};

/// Rows fill from the left. A card that does not fit starts a new row.
#[derive(Clone)]
pub struct BentoGrid {
    columns: u16,
    row_height: f32,
    cards: Vec<BentoCard>,
}

impl BentoGrid {
    #[must_use]
    pub fn new(cards: impl IntoIterator<Item = BentoCard>) -> Self {
        Self {
            columns: 3,
            row_height: 200.0,
            cards: cards.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns.max(1);
        self
    }

    #[must_use]
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    fn rows(&self) -> Vec<Vec<(&BentoCard, u16)>> {
        let mut rows: Vec<Vec<(&BentoCard, u16)>> = Vec::new();
        let mut used = self.columns;
        for card in &self.cards {
            let span = card.span.min(self.columns);
            if used + span > self.columns {
                rows.push(Vec::new());
                used = 0;
            }
            used += span;
            if let Some(row) = rows.last_mut() {
                row.push((card, span));
            }
        }
        rows
    }

    fn build(&self, theme: &Theme) -> Widget {
        const GAP: f32 = 16.0;
        let rows = self.rows().into_iter().map(|row| {
            let placed = row.iter().map(|(_, span)| span).sum::<u16>();
            let mut cells: Vec<Widget> = row
                .into_iter()
                .map(|(card, span)| Expanded::new(card.build(theme)).flex(span.into()).into())
                .collect();
            if placed < self.columns {
                let rest = Expanded::new(SizedBox::shrink()).flex((self.columns - placed).into());
                cells.push(rest.into());
            }
            SizedBox::new().height(self.row_height).child(
                Row::new(cells)
                    .spacing(GAP)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
            )
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(GAP)
            .into()
    }
}

impl From<BentoGrid> for Widget {
    fn from(value: BentoGrid) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

/// A card for a [`BentoGrid`].
#[derive(Clone)]
pub struct BentoCard {
    title: String,
    description: String,
    span: u16,
    background: Option<Widget>,
    action: Option<Widget>,
}

impl BentoCard {
    #[must_use]
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            span: 1,
            background: None,
            action: None,
        }
    }

    /// How many columns the card covers.
    #[must_use]
    pub fn span(mut self, columns: u16) -> Self {
        self.span = columns.max(1);
        self
    }

    /// A decoration behind the text, which assistive technology skips.
    #[must_use]
    pub fn background(mut self, background: impl Into<Widget>) -> Self {
        self.background = Some(background.into());
        self
    }

    /// A control under the text, usually a button.
    #[must_use]
    pub fn action(mut self, action: impl Into<Widget>) -> Self {
        self.action = Some(action.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut text: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(Theme::title(theme.card_foreground))
                .into(),
            Text::new(self.description.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
        ];
        if let Some(action) = &self.action {
            text.push(Padding::new(EdgeInsets::only(0.0, 8.0, 0.0, 0.0), action.clone()).into());
        }
        let text = Container::new()
            .padding(EdgeInsets::all(20.0))
            .alignment(Alignment::BOTTOM_LEFT)
            .child(
                Column::new(text)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(4.0),
            );
        let mut layers: Vec<Widget> = Vec::new();
        layers.extend(
            self.background
                .as_ref()
                .map(|background| ExcludeSemantics::new(background.clone()).into()),
        );
        layers.push(text.into());
        let radius = BorderRadius::circular(theme.radius + 4.0);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(radius),
            )
            .child(ClipRRect::new(
                radius,
                Stack::new(layers).fit(StackFit::Expand),
            ))
            .into()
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
```
