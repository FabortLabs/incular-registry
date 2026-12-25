# Choicebox

Radio buttons as cards, each with a title and a description.

```sh
cargo incular add kibo/choicebox
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::kibo::choicebox::{Card, Choicebox};
use incular::prelude::*;

pub fn preview() -> Widget {
    let plan = Signal::new(Some("team"));
    let boxes = Choicebox::new(
        "Plan",
        plan,
        [
            Card::new("solo", "Solo", "For your own projects"),
            Card::new("team", "Team", "Shared projects and roles"),
            Card::new("company", "Company", "Single sign-on and audit logs"),
        ],
    );
    SizedBox::new().width(360.0).child(boxes).into()
}
```

## ui/kibo/choicebox.rs

```rust
//! Radio buttons as cards, each with a title and a description.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A card in a [`Choicebox`].
#[derive(Clone, Debug)]
pub struct Card<T> {
    value: T,
    title: String,
    description: String,
    enabled: bool,
}

impl<T> Card<T> {
    #[must_use]
    pub fn new(value: T, title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            value,
            title: title.into(),
            description: description.into(),
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Cards bound to a signal you own.
#[derive(Clone)]
pub struct Choicebox<T> {
    label: String,
    selected: Signal<Option<T>>,
    cards: Rc<[Card<T>]>,
}

impl<T: Clone + PartialEq + 'static> Choicebox<T> {
    /// `label` is the accessible name of the group; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<Option<T>>,
        cards: impl IntoIterator<Item = Card<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            cards: cards.into_iter().collect(),
        }
    }

    fn build(&self) -> Widget {
        let value = self.selected.get();
        let selected = self
            .cards
            .iter()
            .position(|card| Some(&card.value) == value.as_ref());
        let choices = self.cards.iter().map(|card| {
            let text: Rc<[String]> = [card.title.clone(), card.description.clone()].into();
            let (signal, value) = (self.selected.clone(), card.value.clone());
            Choice {
                enabled: card.enabled,
                control: Rc::new(move |selected| control(&text, selected)),
                on_select: Rc::new(move || {
                    signal.set(Some(value.clone()));
                }),
            }
        });
        let group = RovingGroup::new(Direction::Vertical, choices, selected, |controls| {
            Column::new(controls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0)
                .into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(text: &Rc<[String]>, selected: bool) -> Pressable {
    let drawn = text.clone();
    Pressable::new(text.join(", "), move |theme, state| {
        draw(theme, &drawn, selected, state)
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

fn draw(theme: &Theme, text: &[String], selected: bool, state: Interaction) -> Widget {
    const MARK: f32 = 16.0;
    let line = if selected { theme.primary } else { theme.input };
    let mark: Widget = if selected {
        icon(Glyph::Dot, MARK / 2.0, theme.primary)
    } else {
        SizedBox::shrink().into()
    };
    let circle = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(MARK / 2.0)),
        )
        .child(mark);
    let styles = [
        Theme::label(theme.card_foreground),
        Theme::text(theme.muted_foreground),
    ];
    let lines = text
        .iter()
        .zip(styles)
        .map(|(line, style)| Text::new(line.clone()).style(style));
    let content = Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
    let fill = if selected || state.hovered {
        theme.accent
    } else {
        theme.card
    };
    let card = Container::new()
        .padding(EdgeInsets::all(16.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(Row::new([Widget::from(Expanded::new(content)), circle.into()]).spacing(12.0));
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, card).into()
}

impl<T: Clone + PartialEq + 'static> From<Choicebox<T>> for Widget {
    fn from(value: Choicebox<T>) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
