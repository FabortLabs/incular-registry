# Texture card

A card with fine lines around it, like a pressed sheet.

```sh
cargo incular add cult/texture_card
```

- Works with incular 0.1.6
- Also adds: cult/shade, theme

## Usage

```rust
use crate::ui::cult::{texture_button::TextureButton, texture_card::TextureCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let button = TextureButton::new("Join").on_press(|| {});
    let card = TextureCard::new("Early access")
        .description("Try new features before everyone else, and tell us what you think.")
        .child(Row::new([button]));
    SizedBox::new().width(320.0).child(card).into()
}
```

## ui/cult/texture_card.rs

```rust
//! A card with fine lines around it, like a pressed sheet.

use super::{
    super::theme::{Theme, hex},
    shade::{Layer, is_dark, shade},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct TextureCard {
    title: String,
    description: Option<String>,
    child: Option<Widget>,
}

impl TextureCard {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            child: None,
        }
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

    fn build(&self, theme: &Theme) -> Widget {
        /// The width of all lines together.
        const LINES: f32 = 4.0;
        let line = |color: Color| Layer::new(1.0, color, color);
        let layers = if is_dark(theme) {
            let mut outer = line(hex(0x0c_0a_09));
            outer.inset = [0.0; 2];
            [
                outer,
                line(hex(0x2b_2b_2b)),
                line(hex(0x0a_0a_0a)),
                line(hex(0x3a_3a_3a)),
                Layer::new(1.0, hex(0x26_26_26), hex(0x17_17_17)),
            ]
        } else {
            let mut outer = line(hex(0xe8_e8_e8));
            outer.inset = [0.0; 2];
            [
                outer,
                line(hex(0xd4_d4_d4)),
                line(Color::WHITE),
                line(hex(0xd0_d0_d0)),
                Layer::new(1.0, hex(0xf5_f5_f5), Color::WHITE),
            ]
        };
        let mut parts: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(Theme::title(theme.foreground))
                .into(),
        ];
        parts.extend(self.description.clone().map(|description| {
            Text::new(description)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        parts.extend(
            self.child
                .clone()
                .map(|child| Padding::new(EdgeInsets::only(0.0, 12.0, 0.0, 0.0), child).into()),
        );
        let content = Container::new()
            .padding(EdgeInsets::all(20.0 + LINES))
            .child(
                Column::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(4.0),
            );
        shade(theme.radius * 3.0, layers, content)
    }
}

impl From<TextureCard> for Widget {
    fn from(value: TextureCard) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
