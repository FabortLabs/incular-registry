# Spinner

A turning ring for work of unknown length.

```sh
cargo incular add spinner
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::spinner::Spinner;
use incular::prelude::*;

pub fn preview() -> Widget {
    Spinner::new("Loading messages").into()
}
```

## Examples

### Sizes

```rust
use crate::ui::spinner::Spinner;
use incular::prelude::*;

pub fn sizes() -> Widget {
    Row::new([
        Spinner::new("Loading messages").size(16.0),
        Spinner::new("Loading files"),
        Spinner::new("Loading photos").size(32.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
```

### Colour

```rust
use crate::ui::{spinner::Spinner, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    Spinner::new("Syncing")
        .color(hex(0x25_63_eb))
        .size(24.0)
        .into()
}
```

## ui/spinner.rs

```rust
//! A turning ring for work of unknown length.

use super::theme::Theme;
use incular::{prelude::*, widgets::RepeatingAnimationBuilder};
use std::{f32::consts::TAU, time::Duration};

/// A ring in the text colour. It holds still when the user asks for less
/// motion.
#[derive(Clone, Debug)]
pub struct Spinner {
    label: String,
    size: f32,
    color: Option<Color>,
}

impl Spinner {
    /// `label` tells assistive technology what is going on, such as
    /// "Loading".
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: 20.0,
            color: None,
        }
    }

    /// The width and height. Defaults to 20.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Defaults to the theme's foreground.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl From<Spinner> for Widget {
    fn from(value: Spinner) -> Self {
        const TURN: Duration = Duration::from_millis(900);
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let size = Size::new(value.size, value.size);
            let ring = RepeatingAnimationBuilder::new(
                |t: f32| t,
                TURN,
                move |_, turn, _| CustomPaint::from_painter(size, Ring { turn, color }),
            )
            .paused(MediaQuery::maybe_reduce_motion_of(context).unwrap_or(false));
            Semantics::new(ring)
                .role(SemanticRole::Status)
                .label(value.label.clone())
                .busy(true)
                .into()
        })
        .into()
    }
}

#[derive(PartialEq)]
struct Ring {
    turn: f32,
    color: Color,
}

impl CustomPainter for Ring {
    fn paint(&self, size: Size) -> DisplayList {
        let width = (size.width / 10.0).max(1.5);
        let oval = Rect::from_origin_size(
            Offset::new(width / 2.0, width / 2.0),
            Size::new(size.width - width, size.height - width),
        );
        let mut canvas = Canvas::default();
        let mut path = Path::builder();
        path.add_arc(oval, self.turn * TAU, TAU * 0.7);
        let stroke = Stroke {
            width,
            cap: LineCap::Round,
            ..Stroke::default()
        };
        canvas.stroke_path(path.build().into(), self.color, stroke);
        canvas.finish()
    }

    fn should_repaint(&self, old: &Self) -> bool {
        self != old
    }
}
```
