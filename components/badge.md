# Badge

A small label for a status or count.

```sh
cargo incular add badge
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("New").into()
}
```

## Examples

### Secondary

```rust
use crate::ui::badge::{Badge, BadgeVariant};
use incular::prelude::*;

pub fn secondary() -> Widget {
    Badge::new("Draft").variant(BadgeVariant::Secondary).into()
}
```

### Destructive

```rust
use crate::ui::badge::{Badge, BadgeVariant};
use incular::prelude::*;

pub fn destructive() -> Widget {
    Badge::new("Failed")
        .variant(BadgeVariant::Destructive)
        .into()
}
```

### Outline

```rust
use crate::ui::badge::{Badge, BadgeVariant};
use incular::prelude::*;

pub fn outline() -> Widget {
    Badge::new("v0.1.6").variant(BadgeVariant::Outline).into()
}
```

## ui/badge.rs

```rust
//! A small label for a status or count.

use super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
}

#[derive(Clone, Debug)]
pub struct Badge {
    label: String,
    variant: BadgeVariant,
}

impl Badge {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let clear = Color::TRANSPARENT;
        let (fill, content, border) = match self.variant {
            BadgeVariant::Primary => (theme.primary, theme.primary_foreground, clear),
            BadgeVariant::Secondary => (theme.secondary, theme.secondary_foreground, clear),
            BadgeVariant::Destructive => (theme.destructive, theme.destructive_foreground, clear),
            BadgeVariant::Outline => (clear, theme.foreground, theme.border),
        };
        Container::new()
            .padding(EdgeInsets::symmetric(8.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(
                Text::new(self.label.clone())
                    .style(Theme::small(content).font_weight(FontWeight::MEDIUM))
                    .max_lines(Some(1)),
            )
            .into()
    }
}

impl From<Badge> for Widget {
    fn from(value: Badge) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
