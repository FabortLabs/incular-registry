# Proximity text

Text whose letters change as the pointer comes near.

```sh
cargo incular add fancy/proximity_text
```

- Works with incular 0.1.6
- Also adds: letters, pointer, theme

## Usage

```rust
use crate::ui::fancy::proximity_text::ProximityText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ProximityText::new("Come closer")
        .weights(FontWeight::W300, FontWeight::W900)
        .into()
}
```

## Examples

### Color

```rust
use crate::ui::{fancy::proximity_text::ProximityText, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    ProximityText::new("Warm letters")
        .weights(FontWeight::W500, FontWeight::W500)
        .color(hex(0x00f9_7316))
        .into()
}
```

### Size

```rust
use crate::ui::fancy::proximity_text::ProximityText;
use incular::prelude::*;

pub fn size() -> Widget {
    ProximityText::new("Magnified").size(32.0).grow(1.5).into()
}
```

## ui/fancy/proximity_text.rs

```rust
//! Text whose letters change as the pointer comes near.

use super::super::{
    letters::{letters, places, spoken},
    pointer::following,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};

/// The letters keep their places. A change of weight needs a font with all
/// weights, such as a variable one.
#[derive(Clone, Debug)]
pub struct ProximityText {
    text: String,
    size: f32,
    radius: f32,
    weights: (FontWeight, FontWeight),
    color: Option<Color>,
    grow: f32,
}

impl ProximityText {
    /// One line of text.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            radius: 90.0,
            weights: (FontWeight::W400, FontWeight::W400),
            color: None,
            grow: 1.0,
        }
    }

    /// The font size. Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How near the pointer has to be. Defaults to 90.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The weight of letters that are far away, and under the pointer.
    #[must_use]
    pub const fn weights(mut self, far: FontWeight, near: FontWeight) -> Self {
        self.weights = (far, near);
        self
    }

    /// The color of a letter under the pointer.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How large a letter under the pointer is. Defaults to 1, which is as
    /// large as the others.
    #[must_use]
    pub const fn grow(mut self, scale: f32) -> Self {
        self.grow = scale;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.3;
        let color = theme.foreground;
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(height)
            .font_weight(self.weights.0)
            .color(color);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let width = places.last().copied().unwrap_or_default();
        let value = self.clone();
        // The room around it lets the letters change before the pointer is on
        // them.
        let room = Size::new(width, self.radius.mul_add(2.0, height));
        let drawn = following(move |at| {
            let shown = letters.iter().zip(places.windows(2)).map(|(letter, ends)| {
                let middle = f32::midpoint(ends[0], ends[1]);
                let near = at.map_or(0.0, |at| {
                    let far = (at.x - middle).hypot(at.y - room.height / 2.0);
                    (1.0 - far / value.radius).clamp(0.0, 1.0)
                });
                let weight = value.weights.0.lerp(&value.weights.1, near);
                let tint = value.color.unwrap_or(color);
                let style = style.clone().font_weight(weight);
                let style = style.color(color.lerp_unclamped(tint, near));
                let letter = Text::new(letter.clone()).style(style);
                let scale = (value.grow - 1.0).mul_add(near, 1.0);
                let letter = FractionalTranslation::new(
                    Offset::new(-0.5, 0.0),
                    Transform::scale(scale, letter),
                );
                Positioned::new(letter).left(middle).top(value.radius)
            });
            SizedBox::new()
                .width(room.width)
                .height(room.height)
                .child(Stack::new(shown).clip_behavior(Clip::None))
                .into()
        });
        spoken(
            self.text.clone(),
            Directionality::new(TextDirection::Ltr, drawn),
        )
    }
}

impl From<ProximityText> for Widget {
    fn from(value: ProximityText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
