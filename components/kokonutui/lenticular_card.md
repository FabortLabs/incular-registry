# Lenticular card

A card of several pictures under ribs: which one shows depends on where it is looked at from.

```sh
cargo incular add kokonutui/lenticular_card
```

- Works with incular 0.1.6
- Also adds: letters, motion, pointer

## Usage

```rust
use crate::ui::{kokonutui::lenticular_card::LenticularCard, theme::{Theme, hex}};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = |name: &str, from: u32, to: u32| {
        Container::new()
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(220.0, 280.0),
                GradientStops::even(&[hex(from), hex(to)]),
            ))
            .alignment(Alignment::CENTER)
            .child(Text::new(name).style(Theme::title(Color::WHITE).font_size(34.0)))
    };
    LenticularCard::new(
        "Morning, noon and night",
        Size::new(220.0, 280.0),
        [
            picture("Morning", 0x00fb_7185, 0x00fd_ba74),
            picture("Noon", 0x0038_bdf8, 0x0022_c55e),
            picture("Night", 0x001e_1b4b, 0x007c_3aed),
        ],
    )
    .into()
}
```

## ui/kokonutui/lenticular_card.rs

```rust
//! A card of several pictures under ribs: which one shows depends on where it
//! is looked at from.

use super::super::{
    letters::position,
    motion::{glide, turned},
    pointer::leaning,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// The pictures change from rib to rib as the card is turned by the pointer.
#[derive(Clone)]
pub struct LenticularCard {
    label: String,
    size: Size,
    pictures: Rc<[Widget]>,
    ribs: u16,
}

impl LenticularCard {
    /// `label` says what the pictures show, which fill the `size`. Without a
    /// pointer, the one in the middle shows.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        pictures: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            size,
            pictures: pictures.into_iter().map(Into::into).collect(),
            ribs: 28,
        }
    }

    /// Defaults to 28.
    #[must_use]
    pub const fn ribs(mut self, ribs: u16) -> Self {
        self.ribs = ribs;
        self
    }

    /// The left part of every rib.
    fn cut(&self, shown: f32) -> Path {
        let width = self.size.width / f32::from(self.ribs.max(1));
        // A little more, so that no line shows between whole ribs.
        let more = if shown < 1.0 { 0.0 } else { 0.5 };
        let mut path = Path::builder();
        if shown > 0.0 {
            for rib in 0..self.ribs {
                path.add_rect(Rect::from_origin_size(
                    Offset::new(f32::from(rib) * width, 0.0),
                    Size::new(shown.mul_add(width, more), self.size.height),
                ));
            }
        }
        path.build()
    }

    /// The card seen from a place, from -1 at the left to 1.
    fn seen(&self, from: Offset) -> Widget {
        let last = position(self.pictures.len().saturating_sub(1));
        // Which picture, and how far on to the next.
        let at = f32::midpoint(from.x, 1.0).clamp(0.0, 1.0) * last;
        let layers = self.pictures.iter().enumerate().map(|(index, picture)| {
            // Every picture covers those before it, rib by rib.
            let shown = (at - position(index) + 1.0).clamp(0.0, 1.0);
            // Most of the way shows one picture, with a quick change between.
            let shown = ((shown - 0.5).mul_add(2.2, 0.5)).clamp(0.0, 1.0);
            let shown = if index == 0 { 1.0 } else { shown };
            Positioned::fill(ClipPath::new(self.cut(shown), picture.clone())).into()
        });
        let shine = Container::new().color(Color::rgba(255, 255, 255, 26));
        let shine = Positioned::fill(ClipPath::new(self.cut(0.16), shine));
        let card = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(ClipRRect::new(
                BorderRadius::circular(16.0),
                Stack::new(layers.chain([Widget::from(shine)])),
            ));
        turned(card.into(), from.x * 0.3, from.y * -0.15)
    }
}

impl From<LenticularCard> for Widget {
    fn from(value: LenticularCard) -> Self {
        let label = value.label.clone();
        let card = leaning(move |at| {
            let to = at.map_or(Offset::ZERO, |at| at.share());
            let value = value.clone();
            glide(to, to, Duration::from_millis(200), move |from| {
                value.seen(from)
            })
        });
        Semantics::new(card)
            .role(SemanticRole::Image)
            .label(label)
            .exclude_semantics(true)
            .into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
