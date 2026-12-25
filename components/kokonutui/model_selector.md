# Model selector

Chooses a model, and how hard it thinks.

```sh
cargo incular add kokonutui/model_selector
```

- Works with incular 0.1.6
- Also adds: marks, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::model_selector::{Choice, Effort, Model, ModelSelector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(Choice {
                model: 0,
                effort: 2,
            })
        },
        |choice, _| {
            let low = Effort::new("Low", "Answers right away.");
            let medium = Effort::new("Medium", "Thinks briefly first.");
            let high = Effort::new("High", "Thinks longer about hard problems.");
            let models = [
                Model::new(
                    "Large",
                    "The most capable, for hard work",
                    [low.clone(), medium.clone(), high],
                )
                .usual(1),
                Model::new("Middle", "Fast, for every day", [low.clone(), medium]),
                Model::new("Small", "The fastest, for short answers", [low]),
            ];
            let selector = ModelSelector::new(models, choice.clone());
            SizedBox::new().width(340.0).child(selector).into()
        },
    )
}
```

## ui/kokonutui/model_selector.rs

```rust
//! Chooses a model, and how hard it thinks.

use super::super::{
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// A step of effort, with what it means for the answer.
#[derive(Clone, Debug)]
pub struct Effort {
    label: String,
    hint: String,
}

impl Effort {
    #[must_use]
    pub fn new(label: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            hint: hint.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Model {
    name: String,
    description: String,
    efforts: Vec<Effort>,
    usual: usize,
}

impl Model {
    /// `efforts` are the steps that it supports, the lowest first.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        efforts: impl IntoIterator<Item = Effort>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            efforts: efforts.into_iter().collect(),
            usual: 0,
        }
    }

    /// The effort that is chosen with the model at first. Defaults to the
    /// lowest.
    #[must_use]
    pub const fn usual(mut self, usual: usize) -> Self {
        self.usual = usual;
        self
    }
}

/// A model and one of its efforts, by their numbers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Choice {
    pub model: usize,
    pub effort: usize,
}

#[derive(Clone)]
pub struct ModelSelector {
    models: Rc<[Model]>,
    choice: Signal<Choice>,
}

impl ModelSelector {
    #[must_use]
    pub fn new(models: impl IntoIterator<Item = Model>, choice: Signal<Choice>) -> Self {
        Self {
            models: models.into_iter().collect(),
            choice,
        }
    }

    /// Another model keeps the effort of the same name, if it has that.
    fn choose(&self, model: usize) {
        self.choice.update(|choice| {
            let effort = |choice: &Choice| {
                let before = self.models.get(choice.model)?;
                let label = &before.efforts.get(choice.effort)?.label;
                let mut efforts = self.models[model].efforts.iter();
                efforts.position(|effort| effort.label == *label)
            };
            if choice.model != model {
                let effort = effort(choice).unwrap_or(self.models[model].usual);
                *choice = Choice { model, effort };
            }
        });
    }

    fn model(&self, index: usize) -> Widget {
        let on = self.choice.get().model == index;
        let (model, choose) = (self.models[index].clone(), self.clone());
        let about = model.description.clone();
        Pressable::new(model.name.clone(), move |theme, state| {
            let words = Column::new([
                Text::new(model.name.clone()).style(Theme::label(theme.foreground)),
                Text::new(model.description.clone()).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            let sign: Widget = if on {
                mark(Mark::Done, 18.0, theme.primary)
            } else {
                SizedBox::new().width(18.0).height(18.0).into()
            };
            let row = Row::new([Expanded::new(words).into(), sign]).spacing(12.0);
            let fill = if on || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let row = Container::new()
                .padding(EdgeInsets::symmetric(12.0, 10.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(row);
            ExcludeSemantics::new(row).into()
        })
        .semantics(move |semantics| {
            semantics
                .role(SemanticRole::Radio)
                .checked(on)
                .description(about.clone())
        })
        .on_press(move || {
            choose.choose(index);
        })
        .into()
    }

    /// Bars that are filled up to the chosen effort.
    fn efforts(&self, model: &Model, chosen: usize, theme: &Theme) -> Widget {
        let steps = model.efforts.iter().enumerate().map(|(index, effort)| {
            let (choice, label) = (self.choice.clone(), effort.label.clone());
            let step = Pressable::new(effort.label.clone(), move |theme, state| {
                let fill = if index <= chosen {
                    theme.primary
                } else if state.hovered {
                    theme.input
                } else {
                    theme.muted
                };
                let color = if index == chosen {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let bar = Container::new().height(8.0).decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(4.0)),
                );
                let label = Text::new(label.clone()).style(Theme::small(color));
                let step = Column::new([Widget::from(bar), label.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(6.0);
                let step = Padding::new(EdgeInsets::symmetric(0.0, 4.0), step);
                ExcludeSemantics::new(step).into()
            })
            .semantics(move |semantics| {
                semantics.role(SemanticRole::Radio).checked(index == chosen)
            })
            .on_press(move || {
                choice.update(|choice| choice.effort = index);
            });
            Expanded::new(step)
        });
        let steps = Semantics::new(Row::new(steps).spacing(4.0))
            .role(SemanticRole::RadioGroup)
            .label("Effort");
        let hint = model.efforts.get(chosen);
        let hint = hint.map_or("", |effort| &effort.hint);
        let hint = Text::new(hint).style(Theme::small(theme.muted_foreground));
        let hint = Semantics::new(hint).live_region(true);
        let content = Column::new([Widget::from(steps), hint.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        Padding::new(EdgeInsets::symmetric(12.0, 8.0), content).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let choice = self.choice.get();
        let models = (0..self.models.len()).map(|index| self.model(index));
        let models = Column::new(models)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(2.0);
        let models = Semantics::new(models)
            .role(SemanticRole::RadioGroup)
            .label("Model");
        let model = self.models.get(choice.model);
        let efforts = model.map(|model| self.efforts(model, choice.effort, theme));
        let content = Column::new(std::iter::once(Widget::from(models)).chain(efforts))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.popover)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 6.0)),
            )
            .child(content)
            .into()
    }
}

impl From<ModelSelector> for Widget {
    fn from(value: ModelSelector) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
