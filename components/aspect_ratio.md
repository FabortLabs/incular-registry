# Aspect ratio

A box that keeps its shape as its width changes.

```sh
cargo incular add aspect_ratio
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{aspect_ratio::AspectRatio, theme::Theme};
use incular::prelude::*;

fn picture(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .color(theme.muted)
            .alignment(Alignment::CENTER)
            .child(Text::new(text).style(Theme::label(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    AspectRatio::new(16.0 / 9.0, picture("16:9")).into()
}
```

## Examples

### Square

```rust
use crate::ui::{aspect_ratio::AspectRatio, theme::Theme};
use incular::prelude::*;

fn picture(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .color(theme.muted)
            .alignment(Alignment::CENTER)
            .child(Text::new(text).style(Theme::label(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn square() -> Widget {
    let square = AspectRatio::new(1.0, picture("1:1"));
    SizedBox::new().width(180.0).child(square).into()
}
```

### Portrait

```rust
use crate::ui::{aspect_ratio::AspectRatio, theme::Theme};
use incular::prelude::*;

fn picture(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .color(theme.muted)
            .alignment(Alignment::CENTER)
            .child(Text::new(text).style(Theme::label(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn portrait() -> Widget {
    let portrait = AspectRatio::new(9.0 / 16.0, picture("9:16"));
    SizedBox::new().width(140.0).child(portrait).into()
}
```

## ui/aspect_ratio.rs

```rust
//! A box that keeps its shape as its width changes.

use super::theme::Theme;
use incular::{prelude::*, widgets};

/// Sizes `child` to a width-to-height ratio and rounds its corners.
#[derive(Clone)]
pub struct AspectRatio {
    ratio: f32,
    child: Widget,
}

impl AspectRatio {
    /// `ratio` is width divided by height, such as `16.0 / 9.0`.
    #[must_use]
    pub fn new(ratio: f32, child: impl Into<Widget>) -> Self {
        Self {
            ratio,
            child: child.into(),
        }
    }
}

impl From<AspectRatio> for Widget {
    fn from(value: AspectRatio) -> Self {
        Builder::new(move |context| {
            let radius = BorderRadius::circular(Theme::of(context).radius);
            widgets::AspectRatio::new(value.ratio, ClipRRect::new(radius, value.child.clone()))
                .into()
        })
        .into()
    }
}
```
