# Minimal card

A soft card with a picture, a title and a few words.

```sh
cargo incular add cult/minimal_card
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{cult::minimal_card::MinimalCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(280.0, 170.0),
        GradientStops::even(&[hex(0x5b_7f_d9), hex(0xf2_a6_8c)]),
    );
    let card = MinimalCard::new("Evening by the lake", "Twelve photos from last week.")
        .picture(Container::new().background(sky));
    SizedBox::new().width(300.0).child(card).into()
}
```

## ui/cult/minimal_card.rs

```rust
//! A soft card with a picture, a title and a few words.

use super::super::theme::Theme;
use incular::prelude::*;

#[derive(Clone)]
pub struct MinimalCard {
    title: String,
    description: String,
    picture: Option<Widget>,
    child: Option<Widget>,
}

impl MinimalCard {
    #[must_use]
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            picture: None,
            child: None,
        }
    }

    /// Fills the top, 170 high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    /// Goes below the text.
    #[must_use]
    pub fn child(mut self, child: impl Into<Widget>) -> Self {
        self.child = Some(child.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const EDGE: f32 = 8.0;
        let radius = theme.radius * 3.0;
        let mut text: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(Theme::title(theme.card_foreground))
                .into(),
            Text::new(self.description.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
        ];
        text.extend(
            self.child
                .clone()
                .map(|child| Padding::new(EdgeInsets::only(0.0, 12.0, 0.0, 0.0), child).into()),
        );
        let text = Column::new(text)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        let picture = self.picture.clone().map(|picture| {
            SizedBox::new()
                .height(170.0)
                .child(ClipRRect::new(radius - EDGE, picture))
                .into()
        });
        let parts: Vec<Widget> = picture
            .into_iter()
            .chain([Padding::new(EdgeInsets::symmetric(10.0, 12.0), text).into()])
            .collect();
        Container::new()
            .padding(EdgeInsets::all(EDGE))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius))
                    .box_shadow(Theme::elevation()),
            )
            .child(
                Column::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
            )
            .into()
    }
}

impl From<MinimalCard> for Widget {
    fn from(value: MinimalCard) -> Self {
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
