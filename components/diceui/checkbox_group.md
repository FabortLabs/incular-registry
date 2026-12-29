# Checkbox group

Checkboxes that belong together, with one that checks them all.

```sh
cargo incular add diceui/checkbox_group
```

- Works with incular 0.1.6
- Also adds: checkbox, theme

## Usage

```rust
use crate::ui::diceui::checkbox_group::CheckboxGroup;
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    CheckboxGroup::new(
        "Tell me about",
        ["New versions", "Security problems", "Events near me"],
        Signal::new(BTreeSet::from([1])),
    )
    .description("We write once a month at most.")
    .into()
}
```

## Examples

### Check all

```rust
use crate::ui::diceui::checkbox_group::CheckboxGroup;
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn check_all() -> Widget {
    CheckboxGroup::new(
        "Folders to save",
        ["Documents", "Pictures", "Music"],
        Signal::new(BTreeSet::from([0, 2])),
    )
    .all("All folders")
    .into()
}
```

### In a row

```rust
use crate::ui::diceui::checkbox_group::CheckboxGroup;
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn row() -> Widget {
    CheckboxGroup::new(
        "Days",
        ["Mon", "Tue", "Wed", "Thu", "Fri"],
        Signal::new(BTreeSet::from([0, 1])),
    )
    .row()
    .into()
}
```

### With an error

It goes when two are checked.

```rust
use crate::ui::diceui::checkbox_group::CheckboxGroup;
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn error() -> Widget {
    let checked = Signal::new(BTreeSet::from([0]));
    Builder::new(move |_| {
        let error = (checked.get().len() < 2).then(|| "Choose at least two.".to_owned());
        CheckboxGroup::new("Toppings", ["Cheese", "Olives", "Basil"], checked.clone())
            .error(error)
            .into()
    })
    .into()
}
```

## ui/diceui/checkbox_group.rs

```rust
//! Checkboxes that belong together, with one that checks them all.

use super::super::{checkbox::Checkbox, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{collections::BTreeSet, rc::Rc};

type OnChange = Rc<dyn Fn(&BTreeSet<usize>)>;

/// The choices are known by their number, counted from 0.
#[derive(Clone)]
pub struct CheckboxGroup {
    label: String,
    options: Rc<[String]>,
    checked: Signal<BTreeSet<usize>>,
    all: Option<String>,
    row: bool,
    description: Option<String>,
    error: Option<String>,
    on_change: Option<OnChange>,
}

impl CheckboxGroup {
    #[must_use]
    pub fn new<S: Into<String>>(
        label: impl Into<String>,
        options: impl IntoIterator<Item = S>,
        checked: Signal<BTreeSet<usize>>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            checked,
            all: None,
            row: false,
            description: None,
            error: None,
            on_change: None,
        }
    }

    /// Adds a box, called `label`, that checks or clears all others.
    #[must_use]
    pub fn all(mut self, label: impl Into<String>) -> Self {
        self.all = Some(label.into());
        self
    }

    /// Puts the boxes beside each other.
    #[must_use]
    pub fn row(mut self) -> Self {
        self.row = true;
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is wrong with the choice, if anything is.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(&BTreeSet<usize>) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn change(&self, change: impl FnOnce(&mut BTreeSet<usize>)) {
        self.checked.update(change);
        if let Some(on_change) = &self.on_change {
            on_change(&self.checked.get_untracked());
        }
    }

    fn boxes(&self) -> Widget {
        let checked = self.checked.get();
        let count = self.options.len();
        let all = self.all.clone().map(|label| {
            let every = checked.len() == count;
            let group = self.clone();
            Checkbox::new(label, Signal::new(every))
                .indeterminate(!every && !checked.is_empty())
                .on_change(move |_| {
                    group.change(|checked| {
                        *checked = if every {
                            BTreeSet::new()
                        } else {
                            (0..count).collect()
                        };
                    });
                })
                .into()
        });
        let boxes = self.options.iter().enumerate().map(|(index, label)| {
            let group = self.clone();
            Checkbox::new(label.clone(), Signal::new(checked.contains(&index)))
                .on_change(move |on| {
                    group.change(|checked| {
                        if on {
                            checked.insert(index);
                        } else {
                            checked.remove(&index);
                        }
                    });
                })
                .into()
        });
        let boxes: Vec<Widget> = all.into_iter().chain(boxes).collect();
        if self.row {
            return Wrap::new(boxes).spacing(20.0).run_spacing(8.0).into();
        }
        Column::new(boxes)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    }
}

impl From<CheckboxGroup> for Widget {
    fn from(value: CheckboxGroup) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let title = Text::new(value.label.clone()).style(Theme::label(theme.foreground));
            let small = |text: &String, color: Color| -> Self {
                Text::new(text.clone()).style(Theme::small(color)).into()
            };
            let description = value.description.as_ref();
            let description = description.map(|text| small(text, theme.muted_foreground));
            let error = value.error.as_ref().map(|text| {
                let error = small(text, theme.destructive_text());
                Semantics::new(error).live_region(true).into()
            });
            let parts = std::iter::once(ExcludeSemantics::new(title).into())
                .chain(description)
                .chain([value.boxes()])
                .chain(error);
            let parts = Column::new(parts.collect::<Vec<Self>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(10.0);
            Semantics::new(parts)
                .role(SemanticRole::Group)
                .label(value.label.clone())
                .container(true)
                .explicit_child_nodes(true)
                .into()
        })
        .into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
