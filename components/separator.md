# Separator

A thin line between content.

```sh
cargo incular add separator
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    badge::{Badge, BadgeVariant},
    separator::Separator,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Widget::from(Badge::new("Above").variant(BadgeVariant::Secondary)),
        Separator::horizontal().into(),
        Badge::new("Below").variant(BadgeVariant::Secondary).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
```

## Examples

### Vertical

As high as its parent, which has to say how high that is.

```rust
use crate::ui::{
    badge::{Badge, BadgeVariant},
    separator::Separator,
};
use incular::prelude::*;

pub fn vertical() -> Widget {
    let row = Row::new([
        Widget::from(Badge::new("Left").variant(BadgeVariant::Secondary)),
        Separator::vertical().into(),
        Badge::new("Right").variant(BadgeVariant::Secondary).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0);
    SizedBox::new().height(24.0).child(row).into()
}
```

## ui/separator.rs

```rust
//! A thin line between content.

use super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct Separator {
    axis: Axis,
}

impl Separator {
    /// A line across the available width.
    #[must_use]
    pub const fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
        }
    }

    /// A line down the available height, so its parent must bound that.
    #[must_use]
    pub const fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
        }
    }
}

impl From<Separator> for Widget {
    fn from(value: Separator) -> Self {
        Builder::new(move |context| {
            let line = Container::new().color(Theme::of(context).border);
            match value.axis {
                Axis::Horizontal => line.height(1.0),
                Axis::Vertical => line.width(1.0),
            }
            .into()
        })
        .into()
    }
}
```
