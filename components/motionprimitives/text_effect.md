# Text effect

Text that comes in piece by piece when it is first shown.

```sh
cargo incular add motionprimitives/text_effect
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::motionprimitives::text_effect::TextEffect;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextEffect::new("Letter by letter").into()
}
```

## Examples

### Slide

```rust
use crate::ui::motionprimitives::text_effect::{Effect, TextEffect};
use incular::prelude::*;

pub fn slide() -> Widget {
    TextEffect::new("Up they come").effect(Effect::Slide).into()
}
```

### Scale

```rust
use crate::ui::motionprimitives::text_effect::{Effect, TextEffect};
use incular::prelude::*;

pub fn scale() -> Widget {
    TextEffect::new("Growing into place")
        .effect(Effect::Scale)
        .into()
}
```

### By word

```rust
use crate::ui::{letters::Split, motionprimitives::text_effect::TextEffect};
use incular::prelude::*;

pub fn words() -> Widget {
    TextEffect::new("One word after the other")
        .split(Split::Words)
        .into()
}
```

## ui/motionprimitives/text_effect.rs

```rust
//! Text that comes in piece by piece when it is first shown.

use super::super::{
    letters::{Split, Stagger, count, lay_out, run, spoken},
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

/// How each piece comes in.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Effect {
    #[default]
    Fade,
    /// Fades in while it moves up.
    Slide,
    /// Fades in while it grows.
    Scale,
}

/// Assistive technology hears the text at once.
#[derive(Clone, Debug)]
pub struct TextEffect {
    text: String,
    effect: Effect,
    split: Split,
    each: Option<Duration>,
    size: f32,
}

impl TextEffect {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            effect: Effect::default(),
            split: Split::default(),
            each: None,
            size: 24.0,
        }
    }

    #[must_use]
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Whether letters or whole words come in. The default is letters.
    #[must_use]
    pub fn split(mut self, split: Split) -> Self {
        self.split = split;
        self
    }

    /// How long after its neighbour each piece starts.
    #[must_use]
    pub fn each(mut self, delay: Duration) -> Self {
        self.each = Some(delay);
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let usual = match self.split {
            Split::Letters => 30,
            Split::Words => 50,
        };
        let stagger = Stagger {
            each: self.each.unwrap_or_else(|| Duration::from_millis(usual)),
            own: Duration::from_millis(300),
            count: count(&self.text, self.split),
        };
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let value = self.clone();
        let coming = run(1.0, stagger.total(), move |phase| {
            lay_out(&value.text, value.split, &style, |index, piece| {
                let part = stagger.at(phase, index);
                let moved: Widget = match value.effect {
                    Effect::Fade => piece.into(),
                    Effect::Slide => {
                        let below = Offset::new(0.0, (1.0 - part) * 20.0);
                        Transform::translation(below, piece).into()
                    }
                    Effect::Scale => Transform::scale(part.max(0.01), piece).into(),
                };
                Opacity::new(part, moved).into()
            })
        });
        spoken(self.text.clone(), coming)
    }
}

impl From<TextEffect> for Widget {
    fn from(value: TextEffect) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
