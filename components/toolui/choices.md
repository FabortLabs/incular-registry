# Choices

Rows to choose one or several from, each with an explanation.

```sh
cargo incular add toolui/choices
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, roving_group, theme

## ui/toolui/choices.rs

```rust
//! Rows to choose one or several from, each with an explanation.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub label: String,
    pub description: Option<String>,
}

impl Answer {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn name(&self) -> String {
        self.description.as_ref().map_or_else(
            || self.label.clone(),
            |description| format!("{}, {description}", self.label),
        )
    }
}

/// The answers under a question. `chosen` holds the places of those chosen,
/// in order; without `several` it has one at most.
#[must_use]
pub fn choices(
    question: &str,
    answers: &Rc<[Answer]>,
    chosen: &Signal<Vec<usize>>,
    several: bool,
) -> Widget {
    let (question, answers, chosen) = (question.to_owned(), answers.clone(), chosen.clone());
    Builder::new(move |_| {
        let (rows, role) = if several {
            (check_boxes(&answers, &chosen), SemanticRole::Group)
        } else {
            (radio_buttons(&answers, &chosen), SemanticRole::RadioGroup)
        };
        Semantics::new(rows)
            .role(role)
            .label(question.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    })
    .into()
}

fn arrange(rows: Vec<Widget>) -> Widget {
    Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0)
        .into()
}

fn check_boxes(answers: &[Answer], chosen: &Signal<Vec<usize>>) -> Widget {
    let current = chosen.get();
    let rows = answers.iter().enumerate().map(|(index, answer)| {
        let chosen = chosen.clone();
        row(answer, current.contains(&index), true)
            .on_press(move || {
                let mut next = chosen.get_untracked();
                match next.binary_search(&index) {
                    Ok(place) => {
                        next.remove(place);
                    }
                    Err(place) => next.insert(place, index),
                }
                chosen.set(next);
            })
            .into()
    });
    arrange(rows.collect())
}

fn radio_buttons(answers: &[Answer], chosen: &Signal<Vec<usize>>) -> Widget {
    let rows = answers.iter().enumerate().map(|(index, answer)| {
        let (answer, chosen) = (answer.clone(), chosen.clone());
        Choice {
            enabled: true,
            control: Rc::new(move |selected| row(&answer, selected, false)),
            on_select: Rc::new(move || {
                chosen.set(vec![index]);
            }),
        }
    });
    let selected = chosen.get().first().copied();
    RovingGroup::new(Direction::Vertical, rows, selected, arrange).into()
}

fn row(answer: &Answer, selected: bool, several: bool) -> Pressable {
    let drawn = answer.clone();
    let role = if several {
        SemanticRole::Checkbox
    } else {
        SemanticRole::Radio
    };
    Pressable::new(answer.name(), move |theme, state| {
        draw(theme, &drawn, selected, several, state)
    })
    .semantics(move |semantics| semantics.role(role).checked(selected))
}

fn draw(
    theme: &Theme,
    answer: &Answer,
    selected: bool,
    several: bool,
    state: Interaction,
) -> Widget {
    const MARK: f32 = 16.0;
    let (glyph, size, corner) = if several {
        (Glyph::Check, 12.0, 4.0)
    } else {
        (Glyph::Dot, 8.0, MARK / 2.0)
    };
    let (fill, line) = if selected {
        (theme.primary, theme.primary)
    } else {
        (Color::TRANSPARENT, theme.input)
    };
    let mark: Widget = if selected {
        icon(glyph, size, theme.primary_foreground)
    } else {
        SizedBox::shrink().into()
    };
    let mark = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(corner)),
        )
        .child(mark);
    let mut lines: Vec<Widget> = vec![
        Text::new(answer.label.clone())
            .style(Theme::label(theme.card_foreground))
            .into(),
    ];
    lines.extend(answer.description.clone().map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .into()
    }));
    let text = Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
    let row = Row::new([
        Widget::from(Padding::new(EdgeInsets::only(0.0, 2.0, 0.0, 0.0), mark)),
        Expanded::new(text).into(),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0);
    let back = if state.hovered || state.pressed {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    Container::new()
        .padding(EdgeInsets::symmetric(8.0, 8.0))
        .decoration(
            BoxDecoration::new()
                .color(back)
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(row)
        .into()
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
