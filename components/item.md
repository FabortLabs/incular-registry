# Item

A row with an icon or picture, a title, a description and actions.

```sh
cargo incular add item
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{
    avatar::Avatar, button::{Button, ButtonSize, ButtonVariant},
    item::Item,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Item::new("Ada Lovelace")
        .description("Invited you to a project")
        .media(Avatar::new("Ada Lovelace"))
        .actions(
            Button::new("Accept")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small),
        )
        .outlined(true)
        .into()
}
```

## Examples

### Without an outline

For lists that have a frame of their own.

```rust
use crate::ui::item::Item;
use incular::prelude::*;

pub fn plain() -> Widget {
    Item::new("Report.pdf").description("2.4 MB").into()
}
```

### Pressable

The whole row is one button.

```rust
use crate::ui::item::Item;
use incular::prelude::*;

pub fn pressable() -> Widget {
    Item::new("Storage")
        .description("12 of 50 GB used")
        .outlined(true)
        .on_press(|| {})
        .into()
}
```

### List

```rust
use crate::ui::{avatar::Avatar, item::Item};
use incular::prelude::*;

pub fn list() -> Widget {
    Column::new(
        ["Grace Hopper", "Alan Turing", "Katherine Johnson"]
            .map(|name| Item::new(name).media(Avatar::new(name)).outlined(true)),
    )
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
```

## ui/item.rs

```rust
//! A row with an icon or picture, a title, a description and actions.

use super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A row that fills the width it is given.
#[derive(Clone)]
pub struct Item {
    title: String,
    description: Option<String>,
    media: Option<Widget>,
    actions: Option<Widget>,
    outlined: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Item {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            actions: None,
            outlined: false,
            on_press: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What comes before the text, such as an icon or avatar.
    #[must_use]
    pub fn media(mut self, media: impl Into<Widget>) -> Self {
        self.media = Some(media.into());
        self
    }

    /// Controls after the text. They stay separate from pressing the item.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Draws a border around the item.
    #[must_use]
    pub fn outlined(mut self, outlined: bool) -> Self {
        self.outlined = outlined;
        self
    }

    /// Makes the item a button.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let body = self.on_press.clone().map_or_else(
            || self.body(theme, Interaction::default()),
            |on_press| {
                let drawn = self.clone();
                let description = self.description.clone();
                let pressable = Pressable::new(self.title.clone(), move |theme, state| {
                    drawn.body(theme, state)
                })
                .on_press(move || on_press());
                match description {
                    Some(description) => pressable
                        .semantics(move |semantics| semantics.description(description.clone())),
                    None => pressable,
                }
                .into()
            },
        );
        let mut children: Vec<Widget> = vec![Expanded::new(body).into()];
        children.extend(
            self.actions
                .clone()
                .map(|actions| Padding::new(EdgeInsets::symmetric(12.0, 0.0), actions).into()),
        );
        let border = if self.outlined {
            theme.border
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius + 1.0)),
            )
            .child(Row::new(children))
            .into()
    }

    fn body(&self, theme: &Theme, state: Interaction) -> Widget {
        let mut lines: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(Theme::label(theme.foreground))
                .into(),
        ];
        lines.extend(self.description.as_ref().map(|description| {
            Text::new(description.clone())
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        let text = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let mut children: Vec<Widget> = self.media.clone().into_iter().collect();
        children.push(Expanded::new(text).into());
        let fill = if state.hovered || state.pressed {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Row::new(children).spacing(12.0))
            .into()
    }
}

impl From<Item> for Widget {
    fn from(value: Item) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
