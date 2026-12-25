# Card

A blocky panel with an optional title and description.

```sh
cargo incular add eightbit/card
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::{button::Button, card::Card};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("GAME OVER")
        .description("You found 3 of 12 secrets.")
        .footer(Button::new("TRY AGAIN"));
    SizedBox::new().width(320.0).child(card).into()
}
```

## ui/eightbit/card.rs

```rust
//! A blocky panel with an optional title and description.

use super::{
    super::theme::Theme,
    pixel::{frame, lettering},
};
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
        let line = |text: &String, color: Color, size: f32| -> Widget {
            Text::new(text.clone())
                .style(lettering(color, size).line_height_multiplier(1.5))
                .into()
        };
        let mut children: Vec<Widget> = Vec::new();
        children.extend(
            self.title
                .as_ref()
                .map(|title| line(title, theme.card_foreground, 16.0)),
        );
        children.extend(
            self.description
                .as_ref()
                .map(|text| line(text, theme.muted_foreground, 12.0)),
        );
        children.extend(self.child.clone());
        children.extend(self.footer.clone());
        let content = Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        frame(
            Padding::new(EdgeInsets::all(20.0), content),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<Card> for Widget {
    fn from(value: Card) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
