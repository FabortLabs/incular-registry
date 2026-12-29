# Shadow text

Large text with a long shadow, cast by the pointer or by the sun.

```sh
cargo incular add kokonutui/shadow_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, now, pointer, theme

## Usage

```rust
use crate::ui::kokonutui::shadow_text::ShadowText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ShadowText::new("Sundial").into()
}
```

## Examples

### By the clock

The sun rises on the left at 6 in the morning and sets at 8 in the evening.

```rust
use crate::ui::kokonutui::shadow_text::{Light, ShadowText};
use incular::prelude::*;

pub fn clock() -> Widget {
    ShadowText::new("Afternoon")
        .size(56.0)
        .light(Light::Clock)
        .into()
}
```

## ui/kokonutui/shadow_text.rs

```rust
//! Large text with a long shadow, cast by the pointer or by the sun.

use super::super::pointer::leaning;
use super::super::{letters::spoken, now::now, theme::Theme};
use incular::{config::Clip, prelude::*};
use std::f32::consts::PI;

/// Where the light comes from.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Light {
    /// From the pointer, and from just after noon without one.
    #[default]
    Pointer,
    /// From where the sun is, which rises at 6 and sets at 20.
    Clock,
}

#[derive(Clone, Debug)]
pub struct ShadowText {
    text: String,
    size: f32,
    light: Light,
}

impl ShadowText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 72.0,
            light: Light::Pointer,
        }
    }

    /// Defaults to 72.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn light(mut self, light: Light) -> Self {
        self.light = light;
        self
    }

    /// The letters, with a shadow that reaches as far as `cast`.
    fn lit(&self, theme: &Theme, cast: Offset, strength: f32) -> Widget {
        const STEPS: u8 = 28;
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.15)
            .font_weight(FontWeight::W800);
        let copy = |color: Color| Text::new(self.text.clone()).style(style.clone().color(color));
        let shadows = (1..=STEPS).rev().map(|step| {
            let part = f32::from(step) / f32::from(STEPS);
            let light = strength * 0.16 * (1.0 - part).powf(1.4);
            let color = super::super::drawing::fade(theme.foreground, light);
            Positioned::new(copy(color))
                .left(cast.x * part)
                .top(cast.y * part)
                .into()
        });
        let letters = shadows.chain([Widget::from(copy(theme.foreground))]);
        Stack::new(letters).clip_behavior(Clip::None).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (own, theme) = (self.clone(), *theme);
        let reach = self.size * 0.6;
        let noon = Offset::new(reach * 0.35, reach * 0.5);
        let drawn = match self.light {
            Light::Pointer => leaning(move |pointed| {
                let cast = pointed.map_or(noon, |pointed| {
                    let share = pointed.share();
                    Offset::new(-share.x * reach, (-share.y).mul_add(0.5, 0.5) * reach)
                });
                own.lit(&theme, cast, 1.0)
            }),
            Light::Clock => now(move |now| {
                let seconds = now.local().rem_euclid(86_400);
                let minutes = f32::from(u16::try_from(seconds / 60).unwrap_or(0));
                let way = (minutes / 60.0 - 6.0) / 14.0;
                if !(0.0..=1.0).contains(&way) {
                    // The moon.
                    return own.lit(&theme, noon, 0.35);
                }
                let height = (way * PI).sin();
                let cast = Offset::new(
                    way.mul_add(2.0, -1.0) * reach,
                    reach * 0.4 / height.max(0.4),
                );
                own.lit(&theme, cast, 1.0)
            }),
        };
        spoken(self.text.clone(), drawn)
    }
}

impl From<ShadowText> for Widget {
    fn from(value: ShadowText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
