# Card

A bordered surface with an optional title, description and footer.

```sh
cargo incular add card
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    card::Card, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Card::new()
        .title("Create project")
        .description("Deploy your new project in one click.")
        .child(Builder::new(|context| {
            Text::new("Projects hold your files, settings and collaborators.")
                .style(Theme::text(Theme::of(context).card_foreground))
                .into()
        }))
        .footer(
            Row::new([
                Button::new("Cancel").variant(ButtonVariant::Outline),
                Button::new("Create"),
            ])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween),
        )
        .into()
}
```

## Examples

### Title and description

```rust
use crate::ui::card::Card;
use incular::prelude::*;

pub fn heading() -> Widget {
    Card::new()
        .title("Storage")
        .description("12 of 50 GB used.")
        .into()
}
```

### Content only

```rust
use crate::ui::{card::Card, theme::Theme};
use incular::prelude::*;

pub fn content() -> Widget {
    Card::new()
        .child(Builder::new(|context| {
            Text::new("A card without a heading, for whatever goes in it.")
                .style(Theme::text(Theme::of(context).card_foreground))
                .into()
        }))
        .into()
}
```

### Form

```rust
use crate::ui::{button::Button, card::Card, input::Input};
use incular::prelude::*;

pub fn form() -> Widget {
    let email = TextEditingController::new();
    Card::new()
        .title("Get the newsletter")
        .description("Once a month, about what is new.")
        .child(Input::new("Email", email).placeholder("you@example.com"))
        .footer(Button::new("Subscribe"))
        .into()
}
```

## ui/card.rs

```rust
//! A bordered surface with an optional title, description and footer.

use super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Default)]
pub struct Card {
    title: Option<String>,
    description: Option<String>,
    child: Option<Widget>,
    footer: Option<Widget>,
}

impl Card {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: impl Into<Widget>) -> Self {
        self.child = Some(child.into());
        self
    }

    /// Content under the body, usually buttons.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<Widget>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut sections: Vec<Widget> = Vec::new();
        sections.extend(heading(
            theme,
            theme.card_foreground,
            self.title.as_deref(),
            self.description.as_deref(),
        ));
        sections.extend(self.child.clone());
        sections.extend(self.footer.clone());
        Container::new()
            .padding(EdgeInsets::all(24.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(
                Column::new(sections)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(20.0),
            )
            .into()
    }
}

/// A title over a muted description, or `None` when there is neither.
fn heading(
    theme: &Theme,
    color: Color,
    title: Option<&str>,
    description: Option<&str>,
) -> Option<Widget> {
    let title = title.map(|title| {
        Semantics::new(Text::new(title).style(Theme::title(color)))
            .header(true)
            .into()
    });
    let description = description.map(|text| {
        Text::new(text)
            .style(Theme::text(theme.muted_foreground))
            .into()
    });
    let lines: Vec<Widget> = title.into_iter().chain(description).collect();
    (!lines.is_empty()).then(|| {
        Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0)
            .into()
    })
}

impl From<Card> for Widget {
    fn from(value: Card) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
