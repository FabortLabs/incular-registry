# Instructions

Standing instructions for an assistant: switch them on, find them, add your own.

```sh
cargo incular add cult/instructions
```

- Works with incular 0.1.6
- Also adds: button, dialog, hover_card, icon, input, popover, pressable, textarea, theme

## Usage

```rust
use crate::ui::cult::instructions::{Instruction, Instructions};
use incular::prelude::*;

pub fn preview() -> Widget {
    let instructions = vec![
        Instruction::new("Short answers", "Answer in three sentences at most.").on(),
        Instruction::new(
            "Metric units",
            "Give every length in meters and every weight in kilograms.",
        ),
        Instruction::new(
            "Explain the code",
            "Say in plain words what each block of code does.",
        ),
    ];
    Instructions::new(Signal::new(instructions)).into()
}
```

## ui/cult/instructions.rs

```rust
//! Standing instructions for an assistant: switch them on, find them, add your
//! own.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    dialog::Dialog,
    hover_card::HoverCard,
    icon::{Glyph, icon},
    input::Input,
    popover::Popover,
    pressable::Pressable,
    textarea::Textarea,
    theme::Theme,
};
use incular::{prelude::*, widgets::IntrinsicHeight};
use std::rc::Rc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub title: String,
    pub text: String,
    pub on: bool,
}

impl Instruction {
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            on: false,
        }
    }

    #[must_use]
    pub const fn on(mut self) -> Self {
        self.on = true;
        self
    }
}

/// A button that opens the list. The instructions are a signal you own.
#[derive(Clone)]
pub struct Instructions(Signal<Vec<Instruction>>);

impl Instructions {
    #[must_use]
    pub const fn new(instructions: Signal<Vec<Instruction>>) -> Self {
        Self(instructions)
    }

    fn list(&self, theme: &Theme, search: &Signal<String>) -> Widget {
        let wanted = search.get().trim().to_lowercase();
        let found = self.0.get().into_iter().enumerate().filter(|(_, one)| {
            let text = format!("{} {}", one.title, one.text).to_lowercase();
            text.contains(&wanted)
        });
        let rows: Vec<Widget> = found.map(|(place, one)| self.row(place, one)).collect();
        if rows.is_empty() {
            let none = Text::new("No instructions found");
            let none = none.style(Theme::text(theme.muted_foreground));
            return Padding::new(EdgeInsets::all(16.0), Center::new(none)).into();
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        rows.into()
    }

    fn row(&self, place: usize, one: Instruction) -> Widget {
        let (all, on) = (self.0.clone(), one.on);
        let shown = one.clone();
        let row = Pressable::new(one.title.clone(), move |theme, state| {
            let fill = if state.hovered || state.focus_visible {
                theme.accent
            } else {
                theme.popover
            };
            let mark = if on {
                icon(Glyph::Check, 16.0, theme.foreground)
            } else {
                SizedBox::new().width(16.0).height(16.0).into()
            };
            let line = |text: &str, style| {
                Text::new(text)
                    .style(style)
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis)
            };
            let words = Column::new([
                line(&shown.title, Theme::label(theme.foreground)),
                line(&shown.text, Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
            Container::new()
                .padding(EdgeInsets::symmetric(10.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                )
                .child(Row::new([mark, Expanded::new(words).into()]).spacing(10.0))
                .into()
        })
        .semantics(move |row| row.role(SemanticRole::Checkbox).checked(on))
        .on_press(move || {
            all.update(|all| {
                if let Some(one) = all.get_mut(place) {
                    one.on = !on;
                }
            });
        });
        let text = one.text;
        HoverCard::new(text.clone(), row, move |context| {
            let style = Theme::text(Theme::of(context).popover_foreground);
            Text::new(text.clone()).style(style).into()
        })
        .into()
    }

    fn build(&self, local: &Local) -> Widget {
        let count = self.0.get().iter().filter(|one| one.on).count();
        let label = match count {
            0 => "Instructions".into(),
            count => format!("Instructions ({count})"),
        };
        let trigger = Button::new(label)
            .variant(ButtonVariant::Outline)
            .leading(|color| icon(Glyph::File, 16.0, color));
        let (value, own) = (self.clone(), local.clone());
        let list = Popover::new(trigger, move |context, handle| {
            let theme = Theme::of(context);
            let (search, find) = (own.search.clone(), own.search.clone());
            let field = Input::new("Search instructions", own.field.clone())
                .placeholder("Search")
                .on_change(move |text| {
                    find.set(text);
                });
            let list = value.clone();
            let rows = Builder::new(move |_| list.list(&theme, &search));
            let rows = ConstrainedBox::new(
                Constraints::new(0.0, f32::INFINITY, 0.0, 220.0),
                IntrinsicHeight::new(SingleChildScrollView::new(rows)),
            );
            let (handle, adding) = (handle.clone(), own.adding.clone());
            let add = Button::new("New instruction")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .leading(|color| icon(Glyph::Plus, 16.0, color))
                .on_press(move || {
                    handle.close();
                    adding.set(true);
                });
            let list = Column::new([Widget::from(field), rows.into(), add.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(8.0);
            SizedBox::new().width(280.0).child(list).into()
        });
        Row::new([Widget::from(list), self.dialog(local)])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }

    fn dialog(&self, local: &Local) -> Widget {
        let (title, text) = (local.title.clone(), local.text.clone());
        let (all, own) = (self.0.clone(), local.clone());
        Dialog::new("New instruction", local.adding.clone())
            .description("It is used in every conversation while it is on.")
            .content(move |_| {
                Column::new([
                    Widget::from(Input::new("Title", title.clone())),
                    Textarea::new("Instruction", text.clone()).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0)
                .into()
            })
            .actions(move || {
                let (all, own) = (all.clone(), own.clone());
                let add = Button::new("Add").on_press(move || {
                    let (title, text) = (own.title.text(), own.text.text());
                    let (title, text) = (title.trim(), text.trim());
                    if title.is_empty() || text.is_empty() {
                        return;
                    }
                    let one = Instruction::new(title, text).on();
                    all.update(|all| all.push(one));
                    own.title.clear();
                    own.text.clear();
                    own.adding.set(false);
                });
                vec![add.into()]
            })
            .into()
    }
}

#[derive(Clone)]
struct Local {
    search: Signal<String>,
    adding: Signal<bool>,
    field: TextEditingController,
    title: TextEditingController,
    text: TextEditingController,
}

impl From<Instructions> for Widget {
    fn from(value: Instructions) -> Self {
        Self::with_mounted_value(
            || {
                Rc::new(Local {
                    search: Signal::new(String::new()),
                    adding: Signal::new(false),
                    field: TextEditingController::new(),
                    title: TextEditingController::new(),
                    text: TextEditingController::new(),
                })
            },
            move |local, _| value.build(local),
        )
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
