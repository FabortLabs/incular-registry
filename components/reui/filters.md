# Filters

Conditions that narrow down a list, such as "Status is Open".

```sh
cargo incular add reui/filters
```

- Works with incular 0.1.6
- Also adds: button, icon, input, list_popup, menu, pressable, theme

## Usage

```rust
use crate::ui::reui::filters::{Comparison, Filter, FilterField, Filters};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fields = [
        FilterField::choice("Status", ["Open", "Done", "Cancelled"]),
        FilterField::choice("Owner", ["Ada", "Grace", "Linus"]),
        FilterField::text("Title"),
    ];
    let filters = Signal::new(vec![
        Filter {
            field: 0,
            comparison: Comparison::IsNot,
            value: "Done".to_owned(),
        },
        Filter {
            field: 2,
            comparison: Comparison::Contains,
            value: "invoice".to_owned(),
        },
    ]);
    SizedBox::new()
        .width(460.0)
        .child(Filters::new(fields, filters))
        .into()
}
```

## ui/reui/filters.rs

```rust
//! Conditions that narrow down a list, such as "Status is Open".

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    list_popup::{ListPopup, ListRow},
    menu::{Menu, MenuEntry, MenuItem},
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::{cell::RefCell, rc::Rc};

/// Something the list can be narrowed down by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterField {
    name: String,
    /// What it can be. Any text when empty.
    options: Vec<String>,
}

impl FilterField {
    /// Compared with text that the user types.
    #[must_use]
    pub fn text(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            options: Vec::new(),
        }
    }

    /// Compared with one of `options`.
    #[must_use]
    pub fn choice<S: Into<String>>(
        name: impl Into<String>,
        options: impl IntoIterator<Item = S>,
    ) -> Self {
        Self {
            name: name.into(),
            options: options.into_iter().map(Into::into).collect(),
        }
    }

    const fn comparisons(&self) -> [Comparison; 2] {
        if self.options.is_empty() {
            [Comparison::Contains, Comparison::Lacks]
        } else {
            [Comparison::Is, Comparison::IsNot]
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Is,
    IsNot,
    Contains,
    Lacks,
}

impl Comparison {
    const fn name(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::IsNot => "is not",
            Self::Contains => "contains",
            Self::Lacks => "does not contain",
        }
    }
}

/// One condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filter {
    /// Its place in the fields.
    pub field: usize,
    pub comparison: Comparison,
    /// What the field is compared with. While it is empty, everything meets
    /// the condition.
    pub value: String,
}

impl Filter {
    /// Whether an entry with `text` in the field meets the condition.
    /// Capital letters do not matter.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        if self.value.is_empty() {
            return true;
        }
        let (text, value) = (text.to_lowercase(), self.value.to_lowercase());
        match self.comparison {
            Comparison::Is => text == value,
            Comparison::IsNot => text != value,
            Comparison::Contains => text.contains(&value),
            Comparison::Lacks => !text.contains(&value),
        }
    }
}

/// The conditions are a signal you own; use [`Filter::matches`] to apply
/// them.
#[derive(Clone)]
pub struct Filters {
    fields: Rc<[FilterField]>,
    filters: Signal<Vec<Filter>>,
}

impl Filters {
    #[must_use]
    pub fn new(
        fields: impl IntoIterator<Item = FilterField>,
        filters: Signal<Vec<Filter>>,
    ) -> Self {
        Self {
            fields: fields.into_iter().collect(),
            filters,
        }
    }

    fn edit(&self, index: usize, edit: impl FnOnce(&mut Filter)) {
        self.filters.update(|filters| {
            if let Some(filter) = filters.get_mut(index) {
                edit(filter);
            }
        });
    }

    /// A button that shows `text` and opens a list of `choices`.
    fn list(
        name: &str,
        text: &str,
        choices: impl IntoIterator<Item = (String, Rc<dyn Fn()>)>,
    ) -> Widget {
        let (name, text) = (format!("{name}: {text}"), text.to_owned());
        let rows: Vec<ListRow> = choices
            .into_iter()
            .map(|(label, choose)| MenuEntry::from(MenuItem::new(label, move || choose())).into())
            .collect();
        let trigger = move |_| {
            let text = text.clone();
            Pressable::new(name.clone(), move |theme, state| {
                segment(theme, &text, theme.foreground, state.hovered)
            })
            .radius(4.0)
        };
        ListPopup::new(trigger, rows).into()
    }

    fn filter(
        &self,
        nodes: &Rc<[FocusNode]>,
        index: usize,
        filter: &Filter,
        theme: &Theme,
    ) -> Option<Widget> {
        let field = self.fields.get(filter.field)?;
        let name = Container::new()
            .height(HEIGHT)
            .padding(EdgeInsets::only(10.0, 0.0, 4.0, 0.0))
            .child(
                Align::new(
                    Alignment::CENTER,
                    Text::new(field.name.clone()).style(Theme::text(theme.muted_foreground)),
                )
                .width_factor(1.0),
            );
        let comparisons = field.comparisons().map(|comparison| {
            let this = self.clone();
            let choose = move || this.edit(index, |filter| filter.comparison = comparison);
            (
                comparison.name().to_owned(),
                Rc::new(choose) as Rc<dyn Fn()>,
            )
        });
        let comparison = Self::list(
            &format!("{} comparison", field.name),
            filter.comparison.name(),
            comparisons,
        );
        let value = if field.options.is_empty() {
            let this = self.clone();
            ValueField {
                label: format!("{} value", field.name),
                value: filter.value.clone(),
                on_change: Rc::new(move |text| this.edit(index, |filter| filter.value = text)),
            }
            .into()
        } else {
            let options = field.options.iter().map(|option| {
                let (this, value) = (self.clone(), option.clone());
                let choose = move || this.edit(index, |filter| filter.value.clone_from(&value));
                (option.clone(), Rc::new(choose) as Rc<dyn Fn()>)
            });
            let shown = if filter.value.is_empty() {
                "anything"
            } else {
                &filter.value
            };
            Self::list(&format!("{} value", field.name), shown, options)
        };
        let (this, neighbours) = (self.clone(), nodes.clone());
        let remove = Pressable::new(
            format!("Remove the {} filter", field.name),
            |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                Container::new()
                    .width(28.0)
                    .height(HEIGHT)
                    .alignment(Alignment::CENTER)
                    .child(icon(Glyph::Close, 12.0, color))
                    .into()
            },
        )
        .radius(4.0)
        .focus_node(nodes[index].clone())
        .on_press(move || {
            // The next one takes this place, except after the last.
            if index + 1 == neighbours.len() && index > 0 {
                neighbours[index - 1].request_focus();
            }
            this.filters.update(|filters| {
                if index < filters.len() {
                    filters.remove(index);
                }
            });
        });
        let chip = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Row::new([Widget::from(name), comparison, value, remove.into()])
                    .main_axis_size(MainAxisSize::Min),
            );
        let chip = Semantics::new(chip)
            .role(SemanticRole::Group)
            .label(format!("{} filter", field.name))
            .container(true)
            .explicit_child_nodes(true);
        Some(chip.into())
    }

    fn build(&self, nodes: &RefCell<Vec<FocusNode>>, theme: &Theme) -> Widget {
        let filters = self.filters.get();
        let nodes: Rc<[FocusNode]> = {
            let mut nodes = nodes.borrow_mut();
            nodes.resize_with(filters.len(), FocusNode::new);
            nodes.iter().cloned().collect()
        };
        let mut parts: Vec<Widget> = filters
            .iter()
            .enumerate()
            .filter_map(|(index, filter)| self.filter(&nodes, index, filter, theme))
            .collect();
        let add = Button::new("Add filter")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .leading(|color| icon(Glyph::Plus, 14.0, color));
        let entries = self.fields.iter().enumerate().map(|(place, field)| {
            let (filters, [comparison, _]) = (self.filters.clone(), field.comparisons());
            MenuItem::new(field.name.clone(), move || {
                let value = String::new();
                filters.update(|filters| {
                    filters.push(Filter {
                        field: place,
                        comparison,
                        value,
                    });
                });
            })
        });
        parts.push(KeyedSubtree::new(ValueKey::new("add"), Menu::new(add, entries)).into());
        if !filters.is_empty() {
            let all = self.filters.clone();
            let clear = Button::new("Clear")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(move || {
                    all.set(Vec::new());
                });
            parts.push(clear.into());
        }
        Wrap::new(parts)
            .spacing(8.0)
            .run_spacing(8.0)
            .cross_axis_alignment(WrapCrossAlignment::Center)
            .into()
    }
}

impl From<Filters> for Widget {
    fn from(value: Filters) -> Self {
        Self::with_mounted_value(RefCell::default, move |nodes, context| {
            value.build(nodes, &Theme::of(context))
        })
    }
}

const HEIGHT: f32 = 32.0;

fn segment(theme: &Theme, text: &str, color: Color, hovered: bool) -> Widget {
    let fill = if hovered {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    Container::new()
        .height(HEIGHT)
        .padding(EdgeInsets::symmetric(6.0, 0.0))
        .color(fill)
        .child(
            Align::new(
                Alignment::CENTER,
                Text::new(text).style(Theme::text(color)).max_lines(Some(1)),
            )
            .width_factor(1.0),
        )
        .into()
}

/// The text a field is compared with.
struct ValueField {
    label: String,
    value: String,
    on_change: Rc<dyn Fn(String)>,
}

impl From<ValueField> for Widget {
    fn from(value: ValueField) -> Self {
        Self::with_mounted_value(
            RefCell::<TextEditingController>::default,
            move |controller, _| {
                if controller.borrow().text() != value.value {
                    // The app changed it, or another filter is in this place
                    // now. Text cannot change during a build, so the field
                    // gets a new controller.
                    controller.replace(TextEditingController::with_text(value.value.clone()));
                }
                let (text, on_change) = (controller.borrow().clone(), value.on_change.clone());
                SizedBox::new()
                    .width(128.0)
                    .height(HEIGHT)
                    .child(
                        Input::new(value.label.clone(), text)
                            .placeholder("Text")
                            .on_change(move |text| on_change(text)),
                    )
                    .into()
            },
        )
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
