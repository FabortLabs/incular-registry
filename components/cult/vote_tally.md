# Vote tally

Suggestions that people vote for.

```sh
cargo incular add cult/vote_tally
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::cult::vote_tally::{Suggestion, VoteTally};
use incular::prelude::*;

pub fn preview() -> Widget {
    VoteTally::new(
        "What should we build next?",
        [
            Suggestion::new("Dark mode", "For late nights", 128, Signal::new(true)),
            Suggestion::new("Export to PDF", "With page numbers", 74, Signal::new(false)),
        ],
    )
    .into()
}
```

## ui/cult/vote_tally.rs

```rust
//! Suggestions that people vote for.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Whether the user voted for it is a signal you own.
#[derive(Clone)]
pub struct Suggestion {
    title: String,
    description: String,
    votes: u32,
    voted: Signal<bool>,
}

impl Suggestion {
    /// `votes` are those of others; the user's is added to them.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        votes: u32,
        voted: Signal<bool>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            votes,
            voted,
        }
    }

    fn button(&self) -> Widget {
        let (voted, signal) = (self.voted.get(), self.voted.clone());
        let votes = self.votes.saturating_add(u32::from(voted));
        let unit = if votes == 1 { "vote" } else { "votes" };
        Pressable::new(
            format!("Vote for {}, {votes} {unit}", self.title),
            move |theme, state| draw(theme, votes, voted, state),
        )
        .semantics(move |semantics| semantics.toggled(voted))
        .on_press(move || {
            signal.set(!voted);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text = Column::new([
            Text::new(self.title.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(self.description.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(2.0);
        Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(Row::new([self.button(), Expanded::new(text).into()]).spacing(14.0))
            .into()
    }
}

fn draw(theme: &Theme, votes: u32, voted: bool, state: Interaction) -> Widget {
    let (fill, line, text) = if voted {
        (theme.primary, theme.primary, theme.primary_foreground)
    } else if state.hovered {
        (theme.accent, theme.input, theme.accent_foreground)
    } else {
        (Color::TRANSPARENT, theme.input, theme.card_foreground)
    };
    Container::new()
        .width(48.0)
        .height(52.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(
            Column::new([
                icon(Glyph::ChevronUp, 16.0, text),
                Text::new(votes.to_string())
                    .style(Theme::label(text))
                    .max_lines(Some(1))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min),
        )
        .into()
}

/// Suggestions keep their order while people vote.
#[derive(Clone)]
pub struct VoteTally {
    title: String,
    suggestions: Rc<[Suggestion]>,
}

impl VoteTally {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        suggestions: impl IntoIterator<Item = Suggestion>,
    ) -> Self {
        Self {
            title: title.into(),
            suggestions: suggestions.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.suggestions.iter().map(|row| row.build(theme));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let rows = Semantics::new(rows)
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true);
        let title = Text::new(self.title.clone()).style(Theme::title(theme.foreground));
        Column::new([Widget::from(ExcludeSemantics::new(title)), rows.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

impl From<VoteTally> for Widget {
    fn from(value: VoteTally) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
