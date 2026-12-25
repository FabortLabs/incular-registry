# Stepper

The steps of a task, showing which are done and which is next.

```sh
cargo incular add stepper
```

- Works with incular 0.1.6
- Also adds: icon, theme

## Usage

```rust
use crate::ui::stepper::{Step, Stepper};
use incular::prelude::*;

pub fn preview() -> Widget {
    Stepper::new(
        "Checkout",
        1,
        [
            Step::new("Address").description("Where to send it"),
            Step::new("Payment").description("Card or invoice"),
            Step::new("Review").description("Check and order"),
        ],
    )
    .into()
}
```

## Examples

### Titles only

```rust
use crate::ui::stepper::{Step, Stepper};
use incular::prelude::*;

pub fn titles() -> Widget {
    Stepper::new("Sign-up", 2, ["Account", "Profile", "Done"].map(Step::new)).into()
}
```

### Controlled

Your app says which step it is at.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    stepper::{Step, Stepper},
};
use incular::prelude::*;

pub fn controlled() -> Widget {
    let at = Signal::new(0_usize);
    let next = at.clone();
    Column::new([
        Widget::from(Builder::new(move |_| {
            Stepper::new("Setup", at.get(), ["Plan", "Team", "Start"].map(Step::new)).into()
        })),
        Button::new("Next")
            .variant(ButtonVariant::Outline)
            .on_press(move || next.update(|at| *at = (*at + 1) % 4))
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
```

## ui/stepper.rs

```rust
//! The steps of a task, showing which are done and which is next.

use super::{
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::cmp::Ordering;

const SIZE: f32 = 28.0;

/// One step of a [`Stepper`].
#[derive(Clone, Debug)]
pub struct Step {
    title: String,
    description: Option<String>,
}

impl Step {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Steps side by side, sharing the width equally. It shows progress; your
/// own buttons move between the steps.
#[derive(Clone, Debug)]
pub struct Stepper {
    label: String,
    current: usize,
    steps: Vec<Step>,
}

impl Stepper {
    /// `current` counts from 0. Pass the number of steps when all are done.
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        current: usize,
        steps: impl IntoIterator<Item = Step>,
    ) -> Self {
        Self {
            label: label.into(),
            current,
            steps: steps.into_iter().collect(),
        }
    }

    fn step(&self, theme: &Theme, index: usize, step: &Step) -> Widget {
        let order = index.cmp(&self.current);
        let mut top: Vec<Widget> = vec![mark(theme, index, order)];
        if index + 1 < self.steps.len() {
            let color = if order == Ordering::Less {
                theme.primary
            } else {
                theme.border
            };
            top.push(Expanded::new(Container::new().height(2.0).color(color)).into());
        }
        let title_color = if order == Ordering::Greater {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let mut lines: Vec<Widget> = vec![
            Text::new(step.title.clone())
                .style(Theme::label(title_color))
                .into(),
        ];
        lines.extend(step.description.as_ref().map(|description| {
            Text::new(description.clone())
                .style(Theme::small(theme.muted_foreground))
                .into()
        }));
        let text = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let drawn = Column::new([
            Widget::from(Row::new(top).spacing(8.0)),
            Container::new()
                .padding(EdgeInsetsDirectional::only(0.0, 0.0, 12.0, 0.0))
                .child(text)
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0);
        let state = match order {
            Ordering::Less => "Done",
            Ordering::Equal => "Current",
            Ordering::Greater => "Not started",
        };
        let mut semantics = Semantics::new(ExcludeSemantics::new(drawn))
            .role(SemanticRole::ListItem)
            .label(format!("{}. {}", index + 1, step.title))
            .value(state);
        if let Some(description) = &step.description {
            semantics = semantics.description(description.clone());
        }
        Expanded::new(semantics).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let steps = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| self.step(theme, index, step));
        let row = Row::new(steps)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0);
        Semantics::new(row)
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// The circle with the step's number, or a check once it is done.
fn mark(theme: &Theme, index: usize, order: Ordering) -> Widget {
    let (fill, content, border) = match order {
        Ordering::Less => (theme.primary, theme.primary_foreground, theme.primary),
        Ordering::Equal => (theme.background, theme.foreground, theme.primary),
        Ordering::Greater => (theme.background, theme.muted_foreground, theme.border),
    };
    let inner = if order == Ordering::Less {
        icon(Glyph::Check, 14.0, content)
    } else {
        Text::new((index + 1).to_string())
            .style(Theme::small(content).font_weight(FontWeight::MEDIUM))
            .into()
    };
    Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(2.0, border))
                .border_radius(BorderRadius::circular(SIZE / 2.0)),
        )
        .child(inner)
        .into()
}

impl From<Stepper> for Widget {
    fn from(value: Stepper) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
