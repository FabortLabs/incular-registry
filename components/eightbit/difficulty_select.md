# Difficulty select

A game menu: pick one line with the arrow keys or the mouse.

```sh
cargo incular add eightbit/difficulty_select
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::eightbit::difficulty_select::DifficultySelect;
use incular::prelude::*;

pub fn preview() -> Widget {
    let difficulty = Signal::new(1);
    let options = [(0, "Easy"), (1, "Normal"), (2, "Hard"), (3, "Nightmare")];
    let menu = DifficultySelect::new("DIFFICULTY", difficulty, options);
    SizedBox::new().width(260.0).child(menu).into()
}
```

## ui/eightbit/difficulty_select.rs

```rust
//! A game menu: pick one line with the arrow keys or the mouse.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    pixel::{frame, lettering},
};
use incular::prelude::*;
use std::rc::Rc;

/// Bound to a signal you own.
#[derive(Clone)]
pub struct DifficultySelect<T> {
    title: String,
    selected: Signal<T>,
    options: Rc<[(T, String)]>,
}

impl<T: Clone + PartialEq + 'static> DifficultySelect<T> {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        selected: Signal<T>,
        options: impl IntoIterator<Item = (T, impl Into<String>)>,
    ) -> Self {
        Self {
            title: title.into(),
            selected,
            options: options
                .into_iter()
                .map(|(value, label)| (value, label.into()))
                .collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let value = self.selected.get();
        let selected = self.options.iter().position(|(option, _)| *option == value);
        let choices = self.options.iter().map(|(value, label)| {
            let (signal, value) = (self.selected.clone(), value.clone());
            let label = label.clone();
            Choice {
                enabled: true,
                control: Rc::new(move |selected| control(&label, selected)),
                on_select: Rc::new(move || {
                    signal.set(value.clone());
                }),
            }
        });
        let menu = RovingGroup::new(Direction::Vertical, choices, selected, |controls| {
            Column::new(controls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(4.0)
                .into()
        });
        let menu = Semantics::new(menu)
            .role(SemanticRole::RadioGroup)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true);
        let content = Column::new([
            Text::new(self.title.clone())
                .style(lettering(theme.card_foreground, 16.0))
                .into(),
            Widget::from(menu),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
        frame(
            Padding::new(EdgeInsets::all(16.0), content),
            theme.card,
            theme.foreground,
        )
    }
}

fn control(label: &str, selected: bool) -> Pressable {
    let text = label.to_owned();
    Pressable::new(label, move |theme, state| {
        line(theme, &text, selected, state)
    })
    .radius(0.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

fn line(theme: &Theme, label: &str, selected: bool, state: Interaction) -> Widget {
    let (fill, color) = if selected {
        (theme.primary, theme.primary_foreground)
    } else if state.hovered {
        (theme.accent, theme.accent_foreground)
    } else {
        (Color::TRANSPARENT, theme.card_foreground)
    };
    let text = |text: &str| Text::new(text).style(lettering(color, 13.0));
    Container::new()
        .padding(EdgeInsets::symmetric(8.0, 6.0))
        .color(fill)
        .child(
            Row::new([
                SizedBox::new()
                    .width(20.0)
                    .child(text(if selected { ">" } else { "" })),
                SizedBox::new().child(text(label)),
            ])
            .main_axis_size(MainAxisSize::Min),
        )
        .into()
}

impl<T: Clone + PartialEq + 'static> From<DifficultySelect<T>> for Widget {
    fn from(value: DifficultySelect<T>) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
