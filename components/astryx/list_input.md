# List input

Rows of fields that people add, take away and put in order.

```sh
cargo incular add astryx/list_input
```

- Works with incular 0.1.6
- Also adds: button, icon, input, sortable

## Usage

```rust
use crate::ui::astryx::list_input::{Field, Fields, ListInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let rows = [["Flour", "500 g"], ["Pears", "3"], ["Butter", "120 g"]];
    let rows = Signal::new(rows.map(Fields::new).to_vec());
    let fields = [Field::new("Name", 2), Field::new("Amount", 1)];
    let list = ListInput::new("Ingredients", "ingredient", fields, rows).most(6);
    SizedBox::new().width(420.0).child(list).into()
}
```

## ui/astryx/list_input.rs

```rust
//! Rows of fields that people add, take away and put in order.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    sortable::Sortable,
};
use incular::prelude::*;
use std::rc::Rc;

/// A row: a controller for each field, which you can read at any time.
#[derive(Clone)]
pub struct Fields(pub Rc<[TextEditingController]>);

impl Fields {
    /// With what each field holds at first.
    #[must_use]
    pub fn new(texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let controllers = texts.into_iter().map(|text| {
            let text: String = text.into();
            TextEditingController::with_text(text)
        });
        Self(controllers.collect())
    }

    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.0.iter().map(TextEditingController::text).collect()
    }
}

/// Two rows are the same only if they are one.
impl PartialEq for Fields {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// One of the fields that each row has.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Field {
    /// Shown while it is empty.
    pub name: String,
    /// How wide it is, as a share of the row.
    pub share: u32,
}

impl Field {
    #[must_use]
    pub fn new(name: impl Into<String>, share: u32) -> Self {
        Self {
            name: name.into(),
            share,
        }
    }
}

/// The rows are a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ListInput {
    label: String,
    item: String,
    fields: Rc<[Field]>,
    rows: Signal<Vec<Fields>>,
    most: usize,
}

impl ListInput {
    /// `label` is the accessible name of the list, and `item` is what one row
    /// is, such as `ingredient`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        item: impl Into<String>,
        fields: impl IntoIterator<Item = Field>,
        rows: Signal<Vec<Fields>>,
    ) -> Self {
        Self {
            label: label.into(),
            item: item.into(),
            fields: fields.into_iter().collect(),
            rows,
            most: usize::MAX,
        }
    }

    /// How many rows there can be.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    fn name(item: &str, row: &Fields) -> String {
        let text = row.texts().into_iter().find(|text| !text.is_empty());
        text.unwrap_or_else(|| format!("Empty {item}"))
    }

    fn row(&self, row: &Fields) -> Widget {
        let inputs = self.fields.iter().zip(row.0.iter());
        let mut parts: Vec<Widget> = inputs
            .map(|(field, controller)| {
                let input = Input::new(field.name.clone(), controller.clone())
                    .placeholder(field.name.clone());
                Expanded::new(input).flex(field.share).into()
            })
            .collect();
        let (rows, own) = (self.rows.clone(), row.clone());
        let label = format!("Remove {}", Self::name(&self.item, row));
        let remove = Button::icon(label, |color| icon(Glyph::Close, 14.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || rows.update(|rows| rows.retain(|row| *row != own)));
        parts.push(remove.into());
        Row::new(parts).spacing(8.0).into()
    }

    fn build(&self) -> Widget {
        let count = self.rows.get().len();
        let (own, item) = (self.clone(), self.item.clone());
        let list = Sortable::new(
            self.label.clone(),
            self.rows.clone(),
            move |row| Self::name(&item, row),
            move |row| own.row(row),
        )
        .by_grip(true);
        let (rows, fields) = (self.rows.clone(), self.fields.len());
        let add = Button::new(format!("Add {}", self.item))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .enabled(count < self.most)
            .on_press(move || {
                rows.update(|rows| rows.push(Fields::new(vec![""; fields])));
            });
        let mut parts: Vec<Widget> = Vec::new();
        if count > 0 {
            parts.push(list.into());
        }
        parts.push(
            Align::new(Alignment::CENTER_LEFT, add)
                .height_factor(1.0)
                .into(),
        );
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

impl From<ListInput> for Widget {
    fn from(value: ListInput) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
