# Flip card

A card that turns around when it is pressed.

```sh
cargo incular add eldoraui/flip_card
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme

## Usage

```rust
use crate::ui::{eldoraui::flip_card::FlipCard, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let side = |text: &'static str| {
        let content = Builder::new(move |context| {
            let style = Theme::title(Theme::of(context).card_foreground);
            Center::new(Text::new(text).style(style)).into()
        });
        (text, content)
    };
    FlipCard::new(
        Signal::new(false),
        side("Capital of Iceland?"),
        side("Reykjavík"),
    )
    .into()
}
```

## ui/eldoraui/flip_card.rs

```rust
//! A card that turns around when it is pressed.

use super::super::{motion::glide, pressable::Pressable, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::PI, time::Duration};

/// For questions and answers, or a picture and its story. Which side shows is
/// a signal you own.
#[derive(Clone)]
pub struct FlipCard {
    sides: [Side; 2],
    turned: Signal<bool>,
    size: Size,
}

/// What a side shows, and what assistive technology says for it.
#[derive(Clone)]
struct Side {
    text: String,
    content: Widget,
}

impl FlipCard {
    /// Each side is its text for assistive technology and what is drawn.
    /// Controls on a side cannot be pressed.
    #[must_use]
    pub fn new(
        turned: Signal<bool>,
        front: (impl Into<String>, impl Into<Widget>),
        back: (impl Into<String>, impl Into<Widget>),
    ) -> Self {
        Self {
            sides: [
                Side {
                    text: front.0.into(),
                    content: front.1.into(),
                },
                Side {
                    text: back.0.into(),
                    content: back.1.into(),
                },
            ],
            turned,
            size: Size::new(260.0, 170.0),
        }
    }

    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    fn face(&self, theme: &Theme, side: &Side) -> Widget {
        Container::new()
            .width(self.size.width)
            .height(self.size.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(RADIUS))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(RADIUS - 1.0, side.content.clone()))
            .into()
    }

    fn build(&self) -> Widget {
        let (turned, signal, card) = (self.turned.get(), self.turned.clone(), self.clone());
        let text = &self.sides[usize::from(turned)].text;
        Pressable::new(text.clone(), move |theme, _| {
            let faces = [&card.sides[0], &card.sides[1]].map(|side| card.face(theme, side));
            let target = if turned { 1.0 } else { 0.0 };
            // Seen from the front, a turning card gets narrow, then wide.
            let card = glide(target, target, Duration::from_millis(450), move |turn| {
                let width = (turn * PI).cos().abs().max(0.01);
                let face = faces[usize::from(turn > 0.5)].clone();
                Transform::scale_non_uniform(width, 1.0, face).into()
            });
            ExcludeSemantics::new(card).into()
        })
        .radius(RADIUS)
        .semantics(move |semantics| semantics.toggled(turned))
        .on_press(move || {
            signal.set(!turned);
        })
        .into()
    }
}

const RADIUS: f32 = 14.0;

impl From<FlipCard> for Widget {
    fn from(value: FlipCard) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
