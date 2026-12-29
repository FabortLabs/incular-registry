# Radio group

Outlined radio buttons.

```sh
cargo incular add neobrutalism/radio_group
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::neobrutalism::radio_group::RadioGroup;
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = ["Small", "Medium", "Much too large"];
    RadioGroup::new("Size", Signal::new(Some(1)), options).into()
}
```

## ui/neobrutalism/radio_group.rs

```rust
//! Outlined radio buttons.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    brutal::Brutal,
};
use incular::prelude::*;
use std::rc::Rc;

/// `chosen` counts from 0.
#[derive(Clone)]
pub struct RadioGroup {
    label: String,
    chosen: Signal<Option<usize>>,
    options: Rc<[String]>,
}

impl RadioGroup {
    /// `label` is the accessible name of the group; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        chosen: Signal<Option<usize>>,
        options: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            chosen,
            options: options.into_iter().map(Into::into).collect(),
        }
    }
}

fn draw(theme: &Theme, label: &str, on: bool, state: Interaction) -> Widget {
    const SIZE: f32 = 18.0;
    let brutal = Brutal::of(theme);
    let dot = Container::new().width(8.0).height(8.0).decoration(
        BoxDecoration::new()
            .color(if on {
                brutal.main_foreground
            } else {
                Color::TRANSPARENT
            })
            .border_radius(BorderRadius::circular(4.0)),
    );
    let fill = if on {
        brutal.main
    } else if state.hovered {
        theme.accent
    } else {
        theme.background
    };
    let ring = Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(
            brutal
                .decoration(fill, 0.0)
                .border_radius(BorderRadius::circular(SIZE / 2.0)),
        )
        .child(dot);
    let text = Text::new(label.to_owned()).style(Theme::label(theme.foreground));
    let row = Row::new([Widget::from(ring), Flexible::new(text).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0);
    Padding::new(EdgeInsets::symmetric(0.0, 4.0), row).into()
}

impl From<RadioGroup> for Widget {
    fn from(value: RadioGroup) -> Self {
        Builder::new(move |_| {
            let choices = value.options.iter().enumerate().map(|(index, label)| {
                let (label, chosen) = (label.clone(), value.chosen.clone());
                Choice {
                    enabled: true,
                    control: Rc::new(move |on| {
                        let text = label.clone();
                        Pressable::new(label.clone(), move |theme, state| {
                            draw(theme, &text, on, state)
                        })
                        .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
                    }),
                    on_select: Rc::new(move || {
                        chosen.set(Some(index));
                    }),
                }
            });
            let chosen = value.chosen.get();
            let group = RovingGroup::new(Direction::Vertical, choices, chosen, |options| {
                Column::new(options)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(4.0)
                    .into()
            });
            Semantics::new(group)
                .role(SemanticRole::RadioGroup)
                .label(value.label.clone())
                .container(true)
                .explicit_child_nodes(true)
                .into()
        })
        .into()
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
