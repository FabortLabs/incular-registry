# Suggestion card

Changes that agents suggest, with the part of the checks that passed.

```sh
cargo incular add cult/suggestion_card
```

- Works with incular 0.1.6
- Also adds: button, drawing, motion, theme

## Usage

```rust
use crate::ui::cult::suggestion_card::{Suggestion, SuggestionCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let suggestions = [
        Suggestion::new("Patcher", 24, 0),
        Suggestion::new("Reviewer", 22, 2),
    ];
    let commits = Signal::new(0_u32);
    let add = commits.clone();
    Builder::new(move |_| {
        let (count, add) = (commits.get(), add.clone());
        let card = SuggestionCard::new(
            "Retry failed uploads",
            "Open",
            suggestions.clone(),
            move || {
                add.set(count + 1);
            },
        );
        match count {
            0 => card.into(),
            _ => card.commit("Committed").into(),
        }
    })
    .into()
}
```

## ui/cult/suggestion_card.rs

```rust
//! Changes that agents suggest, with the part of the checks that passed.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::filling,
    motion::glide,
    theme::{Theme, hex},
};
use incular::{painting::CornerRadii, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// What one agent suggests.
#[derive(Clone, Debug)]
pub struct Suggestion {
    author: String,
    passed: u16,
    failed: u16,
}

impl Suggestion {
    /// With how many checks passed and failed.
    #[must_use]
    pub fn new(author: impl Into<String>, passed: u16, failed: u16) -> Self {
        Self {
            author: author.into(),
            passed,
            failed,
        }
    }
}

/// Lies on the edge of the card before it, as if there were more.
#[derive(Clone)]
pub struct SuggestionCard {
    title: String,
    state: String,
    suggestions: Rc<[Suggestion]>,
    commit: String,
    on_commit: Rc<dyn Fn()>,
}

impl SuggestionCard {
    /// `state` is a word such as "Open".
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        state: impl Into<String>,
        suggestions: impl IntoIterator<Item = Suggestion>,
        on_commit: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            state: state.into(),
            suggestions: suggestions.into_iter().collect(),
            commit: "Commit to main".into(),
            on_commit: Rc::new(on_commit),
        }
    }

    /// The words on the button.
    #[must_use]
    pub fn commit(mut self, commit: impl Into<String>) -> Self {
        self.commit = commit.into();
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let state = Container::new()
            .padding(EdgeInsets::symmetric(8.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x1f_7a_35))
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(Text::new(self.state.clone()).style(Theme::small(Color::WHITE)));
        let title = Text::new(self.title.clone())
            .style(Theme::label(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let head = Row::new([state.into(), Widget::from(Expanded::new(title))]).spacing(8.0);
        let on_commit = self.on_commit.clone();
        let commit = Button::new(self.commit.clone())
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || on_commit());
        let mut parts: Vec<Widget> = vec![head.into()];
        parts.extend(self.suggestions.iter().map(|one| row(theme, one)));
        parts.push(Align::new(Alignment::CENTER_RIGHT, commit).into());
        let card = |child: Widget| {
            Container::new()
                .padding(EdgeInsets::all(14.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(12.0))
                        .box_shadow(vec![BoxShadow::new(
                            Color::rgba(0, 0, 0, 20),
                            Offset::new(0.0, 4.0),
                            10.0,
                            0.0,
                        )]),
                )
                .child(child)
        };
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Stack::new([
            Positioned::new(card(SizedBox::shrink().into()))
                .left(14.0)
                .right(14.0)
                .top(0.0)
                .bottom(10.0)
                .into(),
            Widget::from(Padding::new(
                EdgeInsets::only(0.0, 10.0, 0.0, 0.0),
                card(parts.into()),
            )),
        ])
        .fit(incular::config::StackFit::Passthrough)
        .into()
    }
}

fn row(theme: &Theme, one: &Suggestion) -> Widget {
    let small = Theme::small(theme.muted_foreground);
    let bot = Container::new()
        .padding(EdgeInsets::symmetric(6.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(9.0)),
        )
        .child(Text::new("bot").style(small.clone()));
    let all = f32::from(one.passed) + f32::from(one.failed);
    let share = f32::from(one.passed) / all.max(1.0);
    let told = if one.failed == 0 {
        format!("{} passed", one.passed)
    } else {
        format!("{} passed, {} failed", one.passed, one.failed)
    };
    let author = Text::new(one.author.clone()).style(Theme::label(theme.foreground));
    let names = Row::new([
        Widget::from(author),
        bot.into(),
        Expanded::new(SizedBox::shrink()).into(),
        Text::new(told.clone()).style(small).into(),
    ])
    .spacing(8.0);
    let rest = theme.muted;
    let failed = one.failed > 0;
    let bar = glide(0.0, share, Duration::from_millis(700), move |share| {
        filling(
            Bar {
                share,
                failed,
                rest,
            },
            draw,
        )
    });
    let bar = SizedBox::new().height(10.0).child(bar);
    let row = Column::new([Widget::from(names), bar.into()])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(6.0);
    Semantics::new(ExcludeSemantics::new(row))
        .role(SemanticRole::Group)
        .label(format!("{}: {told}", one.author))
        .into()
}

#[derive(PartialEq)]
struct Bar {
    share: f32,
    failed: bool,
    rest: Color,
}

fn draw(bar: &Bar, canvas: &mut Canvas, size: Size) {
    let area = Rect::from_origin_size(Offset::ZERO, size);
    let back = if bar.failed {
        hex(0xd9_5c_5c)
    } else {
        bar.rest
    };
    canvas.save();
    canvas.clip_rrect(
        RRect::new(area, CornerRadii::uniform(size.height / 2.0)),
        true,
    );
    canvas.draw_rect(area, &Paint::new().color(back));
    let passed = Size::new(size.width * bar.share, size.height);
    let passed = Rect::from_origin_size(Offset::ZERO, passed);
    canvas.draw_rect(passed, &Paint::new().color(hex(0x4c_a8_60)));
    canvas.restore();
}

impl From<SuggestionCard> for Widget {
    fn from(value: SuggestionCard) -> Self {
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
