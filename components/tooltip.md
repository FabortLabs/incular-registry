# Tooltip

A short hint shown while a control is hovered or focused.

```sh
cargo incular add tooltip
```

- Works with incular 0.1.6
- Also adds: hint, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    tooltip::Tooltip,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Tooltip::new(
        "Saves to this computer",
        Button::new("Save").variant(ButtonVariant::Outline),
    )
    .into()
}
```

## Examples

### On an icon

It says in words what the icon means.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    tooltip::Tooltip,
};
use incular::prelude::*;

pub fn on_icon() -> Widget {
    Tooltip::new(
        "Add to favourites",
        Button::icon("Favourite", |color| icon(Glyph::Star, 16.0, color))
            .variant(ButtonVariant::Ghost),
    )
    .into()
}
```

### Delay

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    tooltip::Tooltip,
};
use incular::prelude::*;
use std::time::Duration;

pub fn delay() -> Widget {
    Tooltip::new(
        "That took a second",
        Button::new("Wait for it").variant(ButtonVariant::Outline),
    )
    .delay(Duration::from_secs(1))
    .into()
}
```

## ui/tooltip.rs

```rust
//! A short hint shown while a control is hovered or focused.

use super::{hint::Hint, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

/// Wraps a control in a hint.
///
/// The hint shows after the pointer rests on the control, when the control
/// gets keyboard focus, or on a long press. It repeats or adds to what is on
/// screen, so never put something there that is needed to use the app.
#[derive(Clone)]
pub struct Tooltip {
    message: String,
    child: Widget,
    delay: Duration,
}

impl Tooltip {
    #[must_use]
    pub fn new(message: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            message: message.into(),
            child: child.into(),
            delay: Duration::from_millis(400),
        }
    }

    /// How long the pointer rests before the hint shows.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl From<Tooltip> for Widget {
    fn from(value: Tooltip) -> Self {
        let message = value.message.clone();
        Hint::new(value.message, value.child, move |context| {
            let theme = Theme::of(context);
            Container::new()
                .constraints(Constraints::new(0.0, 280.0, 0.0, f32::INFINITY))
                .padding(EdgeInsets::symmetric(10.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                )
                .child(Text::new(message.clone()).style(Theme::small(theme.primary_foreground)))
                .into()
        })
        .delay(value.delay)
        .into()
    }
}
```
