# Button group

Related buttons joined in one outline.

```sh
cargo incular add button_group
```

- Works with incular 0.1.6
- Also adds: button, separator, theme

## Usage

```rust
use crate::ui::{button::Button, button_group::ButtonGroup};
use incular::prelude::*;

pub fn preview() -> Widget {
    ButtonGroup::new(
        "Message actions",
        [
            Button::new("Archive"),
            Button::new("Report"),
            Button::new("Snooze"),
        ],
    )
    .into()
}
```

## Examples

### With an icon

The action, and a button for more of them.

```rust
use crate::ui::{button::Button, button_group::ButtonGroup, icon::{Glyph, icon}};
use incular::prelude::*;

pub fn split() -> Widget {
    ButtonGroup::new(
        "Merge",
        [
            Button::new("Merge"),
            Button::icon("More ways to merge", |color| {
                icon(Glyph::ChevronDown, 16.0, color)
            }),
        ],
    )
    .into()
}
```

### Icons only

```rust
use crate::ui::{button::Button, button_group::ButtonGroup, icon::{Glyph, icon}};
use incular::prelude::*;

pub fn icons() -> Widget {
    ButtonGroup::new(
        "Zoom",
        [
            Button::icon("Zoom out", |color| icon(Glyph::Minus, 16.0, color)),
            Button::icon("Zoom in", |color| icon(Glyph::Plus, 16.0, color)),
        ],
    )
    .into()
}
```

## ui/button_group.rs

```rust
//! Related buttons joined in one outline.

use super::{
    button::{Button, ButtonVariant},
    separator::Separator,
    theme::Theme,
};
use incular::{prelude::*, widgets::IntrinsicHeight};

/// Buttons side by side, all drawn in the ghost variant.
#[derive(Clone)]
pub struct ButtonGroup {
    label: String,
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// `label` is the accessible name of the group; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, buttons: impl IntoIterator<Item = Button>) -> Self {
        Self {
            label: label.into(),
            buttons: buttons.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut children: Vec<Widget> = Vec::new();
        for button in &self.buttons {
            if !children.is_empty() {
                children.push(Separator::vertical().into());
            }
            children.push(button.clone().variant(ButtonVariant::Ghost).into());
        }
        let row = Row::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let outlined = Container::new()
            .padding(EdgeInsets::all(1.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius + 1.0)),
            )
            .child(IntrinsicHeight::new(row));
        Semantics::new(outlined)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ButtonGroup> for Widget {
    fn from(value: ButtonGroup) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
