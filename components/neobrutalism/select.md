# Select

An outlined field that picks one of several options.

```sh
cargo incular add neobrutalism/select
```

- Works with incular 0.1.6
- Also adds: icon, list_popup, neobrutalism/brutal, pressable, theme

## Usage

```rust
use crate::ui::neobrutalism::select::Select;
use incular::prelude::*;

pub fn preview() -> Widget {
    let fruit = ["Apple", "Pear", "Quince", "Plum"];
    Select::new("Fruit", Signal::new(Some(1)), fruit)
        .placeholder("Pick a fruit")
        .into()
}
```

## ui/neobrutalism/select.rs

```rust
//! An outlined field that picks one of several options.

use super::{
    super::{
        icon::{Glyph, icon},
        list_popup::{ListItem, ListPopup, ListRow},
        pressable::Pressable,
        theme::Theme,
    },
    brutal::Brutal,
};
use incular::prelude::*;
use std::rc::Rc;

/// `chosen` counts from 0. `None` shows the placeholder.
#[derive(Clone)]
pub struct Select {
    label: String,
    chosen: Signal<Option<usize>>,
    options: Rc<[String]>,
    placeholder: String,
}

impl Select {
    /// `label` is the accessible name; it is not drawn.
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
            placeholder: String::new(),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    fn row(&self, index: usize, on: bool) -> ListRow {
        let (label, chosen) = (self.options[index].clone(), self.chosen.clone());
        let text = label.clone();
        ListRow::Item(ListItem {
            label,
            enabled: true,
            describe: Rc::new(move |semantics| semantics.role(SemanticRole::ListItem).selected(on)),
            draw: Rc::new(move |theme, _| {
                let color = theme.accent_foreground;
                let text = Text::new(text.clone()).style(Theme::label(color));
                let mark = if on {
                    icon(Glyph::Check, 16.0, color)
                } else {
                    SizedBox::new().width(16.0).into()
                };
                Row::new([text.max_lines(Some(1)).into(), mark])
                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .spacing(16.0)
                    .into()
            }),
            on_choose: Rc::new(move || {
                chosen.set(Some(index));
            }),
        })
    }

    fn build(&self, theme: &Theme) -> Widget {
        let brutal = Brutal::of(theme);
        let chosen = self.chosen.get();
        let rows = (0..self.options.len()).map(|index| self.row(index, chosen == Some(index)));
        let rows: Vec<ListRow> = rows.collect();
        let shown = chosen.and_then(|index| self.options.get(index)).cloned();
        let shown = shown.unwrap_or_else(|| self.placeholder.clone());
        let label = self.label.clone();
        let list = ListPopup::new(
            move |_| {
                let (shown, spoken) = (shown.clone(), shown.clone());
                Pressable::new(label.clone(), move |_, _| {
                    let ink = brutal.main_foreground;
                    let text = Text::new(shown.clone())
                        .style(Theme::label(ink))
                        .max_lines(Some(1));
                    let row = Row::new([
                        Widget::from(Expanded::new(text)),
                        icon(Glyph::ChevronDown, 16.0, ink),
                    ]);
                    Container::new()
                        .height(40.0)
                        .padding(EdgeInsets::symmetric(14.0, 0.0))
                        .decoration(brutal.decoration(brutal.main, 0.0))
                        .child(row)
                        .into()
                })
                .radius(brutal.radius)
                .semantics(move |semantics| semantics.value(spoken.clone()))
            },
            rows,
        )
        .selected(chosen)
        .match_width(true)
        .role(SemanticRole::List);
        // The list that drops down is as loud as the field.
        brutal.theme(theme).provide(list)
    }
}

impl From<Select> for Widget {
    fn from(value: Select) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
