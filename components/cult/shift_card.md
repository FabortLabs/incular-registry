# Shift card

A card whose picture makes room for more text under the pointer.

```sh
cargo incular add cult/shift_card
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{cult::shift_card::ShiftCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let picture = Container::new().color(hex(0x2f_6f_73));
    ShiftCard::new(
        "Forest cabin",
        "Two rooms, a stove and a lake at the door. Open from May to October.",
        picture,
        || {},
    )
    .into()
}
```

## ui/cult/shift_card.rs

```rust
//! A card whose picture makes room for more text under the pointer.

use super::super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// A button as well: focusing it with the keyboard shows the text too.
#[derive(Clone)]
pub struct ShiftCard {
    title: String,
    details: String,
    picture: Widget,
    on_press: Rc<dyn Fn()>,
}

impl ShiftCard {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        details: impl Into<String>,
        picture: impl Into<Widget>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            details: details.into(),
            picture: picture.into(),
            on_press: Rc::new(on_press),
        }
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        const SIZE: Size = Size {
            width: 280.0,
            height: 300.0,
        };
        const TITLE: f32 = 52.0;
        const TEXT: f32 = 96.0;
        let shown = state.hovered || state.focus_visible;
        let title = Container::new()
            .height(TITLE)
            .padding(EdgeInsets::symmetric(16.0, 0.0))
            .alignment(Alignment::CENTER_LEFT)
            .child(
                Text::new(self.title.clone())
                    .style(Theme::title(theme.card_foreground))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            );
        let details = Padding::new(
            EdgeInsets::only(16.0, 0.0, 16.0, 16.0),
            Text::new(self.details.clone())
                .style(Theme::text(theme.muted_foreground))
                .max_lines(Some(4))
                .overflow(TextOverflow::Ellipsis),
        );
        // It keeps its place under the edge of the card while it is hidden.
        let details = AnimatedContainer::new(Duration::from_millis(250))
            .height(if shown { TEXT } else { 0.0 })
            .clip_behavior(Clip::HardEdge)
            .child(details);
        let radius = theme.radius * 1.5;
        let content = Column::new([
            Widget::from(Expanded::new(Padding::new(
                EdgeInsets::only(8.0, 8.0, 8.0, 0.0),
                ClipRRect::new(radius - 4.0, self.picture.clone()),
            ))),
            title.into(),
            details.into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .width(SIZE.width)
            .height(SIZE.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius))
                    .box_shadow(Theme::elevation()),
            )
            .child(content)
            .into()
    }
}

impl From<ShiftCard> for Widget {
    fn from(value: ShiftCard) -> Self {
        let (details, on_press) = (value.details.clone(), value.on_press.clone());
        Pressable::new(value.title.clone(), move |theme, state| {
            value.draw(theme, state)
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.description(details.clone()))
        .on_press(move || on_press())
        .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
