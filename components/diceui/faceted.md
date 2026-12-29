# Faceted

A filter with several choices, shown as badges on its button.

```sh
cargo incular add diceui/faceted
```

- Works with incular 0.1.6
- Also adds: badge, button, icon, input, option_list, popup, pressable, theme

## Usage

```rust
use crate::ui::diceui::faceted::{FacetOption, Faceted};
use incular::prelude::*;
use std::collections::BTreeSet;

fn status(chosen: Signal<BTreeSet<usize>>) -> Faceted {
    let options = [
        FacetOption::new("Backlog").count(12),
        FacetOption::new("In progress").count(4),
        FacetOption::new("In review").count(3),
        FacetOption::new("Done").count(48),
    ];
    Faceted::new("Status", chosen, options)
}

pub fn preview() -> Widget {
    status(Signal::new(BTreeSet::from([1, 2]))).into()
}
```

## Examples

### Counted

When more are chosen than there is room for.

```rust
use crate::ui::diceui::faceted::{FacetOption, Faceted};
use incular::prelude::*;
use std::collections::BTreeSet;

fn status(chosen: Signal<BTreeSet<usize>>) -> Faceted {
    let options = [
        FacetOption::new("Backlog").count(12),
        FacetOption::new("In progress").count(4),
        FacetOption::new("In review").count(3),
        FacetOption::new("Done").count(48),
    ];
    Faceted::new("Status", chosen, options)
}

pub fn counted() -> Widget {
    status(Signal::new(BTreeSet::from([0, 1, 2]))).into()
}
```

### Only one

```rust
use crate::ui::diceui::faceted::{FacetOption, Faceted};
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn one() -> Widget {
    let options = ["Low", "Medium", "High"].map(FacetOption::new);
    Faceted::new("Priority", Signal::new(BTreeSet::from([2])), options)
        .one()
        .into()
}
```

## ui/diceui/faceted.rs

```rust
//! A filter with several choices, shown as badges on its button.

use super::super::{
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    popup::Popup,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{collections::BTreeSet, rc::Rc};

type OnChange = Rc<dyn Fn(&BTreeSet<usize>)>;

/// One thing to choose.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacetOption {
    label: String,
    count: Option<u32>,
}

impl FacetOption {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            count: None,
        }
    }

    /// How many things there are of it.
    #[must_use]
    pub const fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }
}

/// The choices are known by their number, counted from 0. The list stays open
/// while several are taken.
#[derive(Clone)]
pub struct Faceted {
    title: String,
    options: Rc<[FacetOption]>,
    chosen: Signal<BTreeSet<usize>>,
    one: bool,
    badges: usize,
    on_change: Option<OnChange>,
}

#[derive(Clone)]
struct Local {
    popup: MenuController,
    list: OptionListState,
    search: TextEditingController,
    field: FocusNode,
}

impl Faceted {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        chosen: Signal<BTreeSet<usize>>,
        options: impl IntoIterator<Item = FacetOption>,
    ) -> Self {
        Self {
            title: title.into(),
            options: options.into_iter().collect(),
            chosen,
            one: false,
            badges: 2,
            on_change: None,
        }
    }

    /// Lets only one be chosen.
    #[must_use]
    pub fn one(mut self) -> Self {
        self.one = true;
        self
    }

    /// How many choices the button names. It counts them when there are more.
    #[must_use]
    pub fn badges(mut self, most: usize) -> Self {
        self.badges = most;
        self
    }

    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(&BTreeSet<usize>) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn change(&self, change: impl FnOnce(&mut BTreeSet<usize>)) {
        self.chosen.update(change);
        if let Some(on_change) = &self.on_change {
            on_change(&self.chosen.get_untracked());
        }
    }

    fn take(&self, index: usize) {
        self.change(|chosen| {
            let had = chosen.remove(&index);
            if self.one {
                chosen.clear();
            }
            if !had {
                chosen.insert(index);
            }
        });
    }

    fn names(&self) -> Vec<String> {
        let chosen = self.chosen.get();
        let chosen = chosen.iter().filter_map(|index| self.options.get(*index));
        chosen.map(|option| option.label.clone()).collect()
    }

    fn button(&self, local: &Local) -> Widget {
        let names = self.names();
        let (title, spoken) = (self.title.clone(), names.join(", "));
        let shown = if names.len() > self.badges {
            vec![format!("{} chosen", names.len())]
        } else {
            names
        };
        let popup = local.popup.clone();
        let open = popup.is_open();
        Pressable::new(self.title.clone(), move |theme, state| {
            let title = Text::new(title.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1));
            let line = Container::new().width(1.0).height(16.0).color(theme.border);
            let line = (!shown.is_empty()).then(|| line.into());
            let badges = shown
                .iter()
                .map(|name| Badge::new(name).variant(BadgeVariant::Secondary).into());
            let parts = [icon(Glyph::Plus, 14.0, theme.foreground), title.into()];
            let parts = parts.into_iter().chain(line).chain(badges);
            let row = Row::new(parts.collect::<Vec<Widget>>())
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            let fill = if state.hovered || state.pressed {
                theme.accent
            } else {
                theme.background
            };
            Container::new()
                .height(36.0)
                .padding(EdgeInsets::symmetric(12.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.input))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(row)
                .into()
        })
        .semantics(move |semantics| semantics.value(spoken.clone()).expanded(open))
        .on_press(move || {
            if popup.is_open() {
                popup.close();
            } else {
                popup.open(None);
            }
        })
        .into()
    }

    fn list(&self, local: &Local) -> OptionList {
        let chosen = self.chosen.get();
        let options = self.options.iter().enumerate().map(|(index, option)| {
            let own = self.clone();
            let popup = local.popup.clone();
            let mut row = ListOption::new(option.label.clone(), move || {
                own.take(index);
                if own.one {
                    popup.close();
                }
            });
            row.chosen = chosen.contains(&index);
            row.hint = option.count.map(|count| count.to_string());
            row
        });
        OptionList::new(options, &local.search.text(), local.list.clone()).empty("Nothing found")
    }

    fn content(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let (keys, own, rows) = (self.clone(), local.clone(), self.clone());
        let list = local.list.clone();
        let search = Input::new(format!("Search {}", self.title), local.search.clone())
            .placeholder(self.title.clone())
            .focus_node(local.field.clone())
            .on_change(move |_| list.highlight(Some(0)))
            .on_key(move |event| {
                if event.code == Code::Escape {
                    own.popup.close();
                    return true;
                }
                keys.list(&own).on_search_key(event)
            });
        let label = self.title.clone();
        let own = local.clone();
        let rows = Builder::new(move |_| {
            let list = rows.list(&own).view(&label, &theme);
            let clear = rows.clone();
            let clear = (!rows.chosen.get().is_empty()).then(|| {
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || clear.change(BTreeSet::clear))
                    .into()
            });
            let parts = std::iter::once(list).chain(clear);
            Column::new(parts.collect::<Vec<Widget>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        });
        let content = Column::new([
            Padding::new(EdgeInsets::all(4.0), search).into(),
            Widget::from(rows),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .width(220.0)
            .decoration(theme.popover_decoration())
            .child(content)
            .into()
    }
}

impl From<Faceted> for Widget {
    fn from(value: Faceted) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                popup: MenuController::new(),
                list: OptionListState::default(),
                search: TextEditingController::new(),
                field: FocusNode::new(),
            },
            move |local, context| {
                let (own, inside, start) = (value.clone(), local.clone(), local.clone());
                Popup::new(local.popup.clone(), value.button(local), move |context| {
                    own.content(&inside, context)
                })
                .on_open(move || {
                    start.search.clear();
                    start.list.highlight(Some(0));
                    start.field.request_focus();
                })
                .build(context)
            },
            |local| local.popup.close(),
        )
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
