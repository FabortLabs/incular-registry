# Scroll area

Content that scrolls inside a fixed box, with a scrollbar in the theme's colours.

```sh
cargo incular add scroll_area
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{scroll_area::ScrollArea, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let versions = (1..=20).rev().map(|minor| {
            Text::new(format!("Version 1.{minor}")).style(Theme::text(theme.foreground))
        });
        let list = Column::new(versions)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Container::new()
            .width(240.0)
            .height(200.0)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ScrollArea::new(list).always_visible())
            .into()
    })
    .into()
}
```

## Examples

### Horizontal

```rust
use crate::ui::{avatar::Avatar, scroll_area::ScrollArea};
use incular::prelude::*;

pub fn horizontal() -> Widget {
    let people = [
        "Ada",
        "Grace",
        "Alan",
        "Katherine",
        "Edsger",
        "Barbara",
        "Donald",
        "Radia",
    ];
    let row = Row::new(people.map(|name| Avatar::new(name).size(64.0)))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0);
    let area = ScrollArea::new(Padding::all(12.0, row))
        .horizontal()
        .always_visible();
    SizedBox::new()
        .width(320.0)
        .height(100.0)
        .child(area)
        .into()
}
```

## ui/scroll_area.rs

```rust
//! Content that scrolls inside a fixed box, with a scrollbar in the theme's
//! colours.

use super::theme::Theme;
use incular::{
    controls::{ControlTheme, Scrollbar},
    prelude::*,
    widgets::BuildContext,
};

/// A box whose content scrolls when it does not fit.
///
/// The scrollbar shows while the content moves or the pointer is on it. Give
/// it a bounded height, or width when horizontal.
#[derive(Clone)]
pub struct ScrollArea {
    child: Widget,
    controller: Option<ScrollController>,
    axis: Axis,
    always_visible: bool,
}

impl ScrollArea {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            controller: None,
            axis: Axis::Vertical,
            always_visible: false,
        }
    }

    /// Uses `controller`, to read or change how far the content is scrolled.
    #[must_use]
    pub fn controller(mut self, controller: ScrollController) -> Self {
        self.controller = Some(controller);
        self
    }

    /// Scrolls sideways instead of up and down.
    #[must_use]
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Keeps the scrollbar in view.
    #[must_use]
    pub fn always_visible(mut self) -> Self {
        self.always_visible = true;
        self
    }

    fn build(&self, own: &ScrollController, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let controller = self.controller.clone().unwrap_or_else(|| own.clone());
        let mut style = Scrollbar::style_from_theme(&ControlTheme::default());
        style.width = 8.0;
        style.thumb_color = theme.muted_foreground;
        controller.set_scrollbar_style(style);
        controller.set_scrollbar_thumb_visibility(self.always_visible);
        SingleChildScrollView::new(self.child.clone())
            .scroll_direction(self.axis)
            .controller(controller)
            .into()
    }
}

impl From<ScrollArea> for Widget {
    fn from(value: ScrollArea) -> Self {
        Self::with_mounted_value_and_deactivate(
            ScrollController::new,
            move |own, context| value.build(own, context),
            |_| {},
        )
    }
}
```
