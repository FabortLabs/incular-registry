# Holographic card

A trading card that tips and shines in all colours under the pointer.

```sh
cargo incular add eldoraui/holographic_card
```

- Works with incular 0.1.6
- Also adds: motion, pointer

## Usage

```rust
use crate::ui::{eldoraui::holographic_card::HolographicCard, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(220.0, 310.0),
            GradientStops::even(&[hex(0x0017_2554), hex(0x0058_1c87), hex(0x000f_172a)]),
        ))
        .child(SizedBox::expand());
    HolographicCard::new("Moonfish", "No. 14", picture).into()
}
```

## ui/eldoraui/holographic_card.rs

```rust
//! A trading card that tips and shines in all colours under the pointer.

use super::super::{
    motion::{glide, turned},
    pointer::leaning,
};
use incular::{
    config::Clip,
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

#[derive(Clone)]
pub struct HolographicCard {
    picture: Widget,
    title: String,
    footer: String,
    size: Size,
    shine: f32,
}

impl HolographicCard {
    /// `picture` fills the card, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        footer: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            picture: picture.into(),
            title: title.into(),
            footer: footer.into(),
            size: Size::new(220.0, 310.0),
            shine: 0.55,
        }
    }

    /// Defaults to 220 by 310.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// How strong the colours are, from 0 to 1. Defaults to 0.55.
    #[must_use]
    pub const fn shine(mut self, shine: f32) -> Self {
        self.shine = shine;
        self
    }

    /// The card with the light at `at`, from -1 to 1 both ways.
    fn draw(&self, at: Offset, lit: f32) -> Widget {
        let size = self.size;
        let words = |text: &str, alignment| {
            let style = TextStyle::new()
                .font_size(20.0)
                .font_weight(FontWeight::W700)
                .color(Color::WHITE);
            let text = Text::new(text).style(style).max_lines(Some(1));
            Align::new(alignment, Padding::new(EdgeInsets::all(18.0), text))
        };
        // Bands of light that move against the pointer.
        let shift = (at.x + at.y) * -0.25;
        let band = |offset: f32, color: Color| GradientStop {
            offset: (offset + shift).clamp(0.0, 1.0),
            color,
        };
        let clear = Color::rgba(255, 255, 255, 0);
        let bands = LinearGradient::new(
            Offset::ZERO,
            Offset::new(size.width, size.height),
            GradientStops::new(vec![
                band(0.2, clear),
                band(0.35, Color::rgba(255, 0, 128, 200)),
                band(0.45, Color::rgba(255, 230, 90, 200)),
                band(0.55, Color::rgba(0, 255, 255, 200)),
                band(0.65, Color::rgba(120, 90, 255, 200)),
                band(0.8, clear),
            ]),
        );
        let shine = Container::new().background(bands).child(SizedBox::expand());
        let face = Stack::new([
            Widget::from(Positioned::fill(self.picture.clone())),
            Positioned::fill(Opacity::new(lit * self.shine, shine)).into(),
            Positioned::fill(words(&self.title, Alignment::TOP_LEFT)).into(),
            Positioned::fill(words(&self.footer, Alignment::BOTTOM_RIGHT)).into(),
        ]);
        let edge = Border::new(1.0, Color::rgba(255, 255, 255, 60));
        let corners = BorderRadius::circular(18.0);
        let card = Container::new()
            .width(size.width)
            .height(size.height)
            .clip_behavior(Clip::AntiAlias)
            .decoration(
                BoxDecoration::new()
                    .color(Color::BLACK)
                    .border_radius(corners),
            )
            .foreground_decoration(BoxDecoration::new().border(edge).border_radius(corners))
            .child(face);
        turned(card.into(), at.x * -0.24, at.y * 0.24)
    }
}

impl From<HolographicCard> for Widget {
    fn from(value: HolographicCard) -> Self {
        leaning(move |pointed| {
            const QUICK: Duration = Duration::from_millis(200);
            let goal = pointed.map_or(Offset::ZERO, |pointed| pointed.share());
            // It shines a little even when it lies still.
            let lit = if pointed.is_some() { 1.0 } else { 0.35 };
            let card = value.clone();
            glide(goal, goal, QUICK, move |at| {
                let card = card.clone();
                glide(lit, lit, QUICK, move |lit| card.draw(at, lit))
            })
        })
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
