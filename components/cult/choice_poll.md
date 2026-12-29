# Choice poll

A question that shows how others voted once you did.

```sh
cargo incular add cult/choice_poll
```

- Works with incular 0.1.6
- Also adds: icon, motion, pressable, theme

## Usage

```rust
use crate::ui::cult::choice_poll::ChoicePoll;
use incular::prelude::*;

pub fn preview() -> Widget {
    let answers = [("Mountains", 48), ("Seaside", 61), ("City", 23)];
    ChoicePoll::new("Where to this summer?", Signal::new(None), answers).into()
}
```

## Examples

### After the vote

Every answer shows its share.

```rust
use crate::ui::cult::choice_poll::ChoicePoll;
use incular::prelude::*;

pub fn voted() -> Widget {
    let answers = [("Mountains", 48), ("Seaside", 61), ("City", 23)];
    ChoicePoll::new("Where to this summer?", Signal::new(Some(0)), answers).into()
}
```

## ui/cult/choice_poll.rs

```rust
//! A question that shows how others voted once you did.

use super::super::{
    icon::{Glyph, icon},
    motion::glide,
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{config::StackFit, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// The vote is a signal you own, which holds the place of the answer.
#[derive(Clone)]
pub struct ChoicePoll {
    question: String,
    vote: Signal<Option<usize>>,
    answers: Rc<[(String, u32)]>,
    on_vote: Option<Rc<dyn Fn(usize)>>,
}

impl ChoicePoll {
    /// `answers` come with the votes of others; yours is added to them.
    #[must_use]
    pub fn new(
        question: impl Into<String>,
        vote: Signal<Option<usize>>,
        answers: impl IntoIterator<Item = (impl Into<String>, u32)>,
    ) -> Self {
        Self {
            question: question.into(),
            vote,
            answers: answers
                .into_iter()
                .map(|(answer, votes)| (answer.into(), votes))
                .collect(),
            on_vote: None,
        }
    }

    #[must_use]
    pub fn on_vote(mut self, callback: impl Fn(usize) + 'static) -> Self {
        self.on_vote = Some(Rc::new(callback));
        self
    }

    fn button(&self, index: usize, answer: &str) -> Widget {
        let (text, vote, on_vote) = (answer.to_owned(), self.vote.clone(), self.on_vote.clone());
        Pressable::new(answer, move |theme, state| ask(theme, &text, state))
            .on_press(move || {
                vote.set(Some(index));
                if let Some(on_vote) = &on_vote {
                    on_vote(index);
                }
            })
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let vote = self.vote.get();
        let votes: Vec<u32> = self
            .answers
            .iter()
            .enumerate()
            .map(|(index, (_, votes))| votes.saturating_add(u32::from(vote == Some(index))))
            .collect();
        let sum = votes.iter().copied().map(u64::from).sum();
        let rows = self.answers.iter().zip(&votes).enumerate();
        let rows = rows.map(|(index, ((answer, _), votes))| {
            if vote.is_some() {
                let share = part(*votes, sum);
                result(theme, answer, share, vote == Some(index))
            } else {
                self.button(index, answer)
            }
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let rows = Semantics::new(rows)
            .role(SemanticRole::List)
            .label(self.question.clone())
            .live_region(true)
            .container(true)
            .explicit_child_nodes(true);
        let question = Text::new(self.question.clone()).style(Theme::title(theme.foreground));
        Column::new([Widget::from(ExcludeSemantics::new(question)), rows.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

const HEIGHT: f32 = 44.0;

fn outline(theme: &Theme, line: Color) -> BoxDecoration {
    BoxDecoration::new()
        .border(Border::new(1.0, line))
        .border_radius(BorderRadius::circular(theme.radius))
}

fn ask(theme: &Theme, answer: &str, state: Interaction) -> Widget {
    let fill = if state.hovered || state.pressed {
        theme.accent
    } else {
        theme.background
    };
    Container::new()
        .height(HEIGHT)
        .padding(EdgeInsets::symmetric(14.0, 0.0))
        .alignment(Alignment::CENTER_LEFT)
        .decoration(outline(theme, theme.border).color(fill))
        .child(Text::new(answer).style(Theme::label(theme.foreground)))
        .into()
}

/// `votes` as a part of `sum`, exact to a thousandth.
fn part(votes: u32, sum: u64) -> f32 {
    let thousandths = u64::from(votes) * 1000 / sum.max(1);
    f32::from(u16::try_from(thousandths).unwrap_or(1000)) / 1000.0
}

/// The share of an answer as a bar behind it.
fn result(theme: &Theme, answer: &str, share: f32, yours: bool) -> Widget {
    let percent = format!("{:.0}%", share * 100.0);
    let mut line: Vec<Widget> = vec![
        Text::new(answer)
            .style(Theme::label(theme.foreground))
            .into(),
    ];
    if yours {
        line.push(icon(Glyph::Check, 16.0, theme.foreground));
    }
    line.push(Expanded::new(SizedBox::shrink()).into());
    line.push(
        Text::new(percent.clone())
            .style(Theme::label(theme.muted_foreground))
            .into(),
    );
    let line = Padding::new(
        EdgeInsets::symmetric(14.0, 0.0),
        Row::new(line).spacing(8.0),
    );
    let fill = if yours { theme.accent } else { theme.muted };
    let bar = glide(0.0, share, Duration::from_millis(500), move |share| {
        FractionallySizedBox::new(Container::new().color(fill))
            .alignment(Alignment::CENTER_LEFT)
            .width_factor(share)
            .into()
    });
    let line_color = if yours {
        theme.foreground
    } else {
        theme.border
    };
    let row = Container::new()
        .height(HEIGHT)
        .foreground_decoration(outline(theme, line_color))
        .child(ClipRRect::new(
            theme.radius,
            Stack::new([bar, line.into()]).fit(StackFit::Expand),
        ));
    let yours = if yours { ", your vote" } else { "" };
    Semantics::new(ExcludeSemantics::new(row))
        .role(SemanticRole::ListItem)
        .label(format!("{answer}: {percent}{yours}"))
        .into()
}

impl From<ChoicePoll> for Widget {
    fn from(value: ChoicePoll) -> Self {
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
