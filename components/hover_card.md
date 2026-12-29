# Hover card

A card with more about a control, shown while it is hovered or focused.

```sh
cargo incular add hover_card
```

- Works with incular 0.1.6
- Also adds: hint, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    hover_card::HoverCard, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    HoverCard::new(
        "Ada Lovelace, mathematician, joined in December 2024",
        Button::new("@ada").variant(ButtonVariant::Link),
        |context| {
            let theme = Theme::of(context);
            Column::new([
                Widget::from(
                    Text::new("Ada Lovelace").style(Theme::label(theme.popover_foreground)),
                ),
                Text::new("Mathematician. Wrote the first program.")
                    .style(Theme::text(theme.popover_foreground))
                    .into(),
                Text::new("Joined in December 2024")
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0)
            .into()
        },
    )
    .into()
}
```

## ui/hover_card.rs

```rust
//! A card with more about a control, shown while it is hovered or focused.

use super::{hint::Hint, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// Wraps a control in a card of any content, such as the profile behind a
/// name.
///
/// The card shows after the pointer rests on the control, when the control
/// gets keyboard focus, or on a long press, and stays while the pointer is on
/// it. The keyboard cannot move into it and assistive technology reads only
/// its summary, so it must hold nothing that is needed to use the app.
#[derive(Clone)]
pub struct HoverCard {
    summary: String,
    child: Widget,
    content: Rc<dyn Fn(&BuildContext<'_>) -> Widget>,
    width: f32,
}

impl HoverCard {
    /// `summary` says in words what the card shows.
    #[must_use]
    pub fn new(
        summary: impl Into<String>,
        child: impl Into<Widget>,
        content: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            summary: summary.into(),
            child: child.into(),
            content: Rc::new(content),
            width: 280.0,
        }
    }

    /// The widest the card gets.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl From<HoverCard> for Widget {
    fn from(value: HoverCard) -> Self {
        let (content, width) = (value.content, value.width);
        Hint::new(value.summary, value.child, move |context| {
            Container::new()
                .constraints(Constraints::new(0.0, width, 0.0, f32::INFINITY))
                .padding(EdgeInsets::all(16.0))
                .decoration(Theme::of(context).popover_decoration())
                .child(content(context))
                .into()
        })
        .interactive(true)
        .into()
    }
}
```
