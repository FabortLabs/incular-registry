# Hud bar

Health, mana and experience, in segments or as a smooth bar.

```sh
cargo incular add eightbit/hud_bar
```

- Works with incular 0.1.6
- Also adds: drawing, eightbit/pixel, motion, theme

## Usage

```rust
use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    HudBar::new(HudKind::Health, 72.0, 100.0).into()
}
```

## Examples

### Mana

```rust
use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn mana() -> Widget {
    HudBar::new(HudKind::Mana, 30.0, 80.0).into()
}
```

### Experience

Without segments.

```rust
use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn experience() -> Widget {
    HudBar::new(HudKind::Experience, 640.0, 1000.0)
        .segments(0)
        .into()
}
```

### Almost gone

Below a share that you can set with `low`, it changes colour.

```rust
use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn low() -> Widget {
    HudBar::new(HudKind::Health, 15.0, 100.0)
        .label("Dragon")
        .into()
}
```

## ui/eightbit/hud_bar.rs

```rust
//! Health, mana and experience, in segments or as a smooth bar.

use super::{
    super::{
        drawing::filling,
        motion::{Looping, glide},
        theme::{Theme, hex, mix},
    },
    pixel::{PIXEL, frame},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HudKind {
    /// Red. It pulses when it runs low.
    Health,
    /// Blue.
    Mana,
    /// Yellow.
    Experience,
}

impl HudKind {
    const fn color(self) -> Color {
        match self {
            Self::Health => hex(0xef_44_44),
            Self::Mana => hex(0x3b_82_f6),
            Self::Experience => hex(0xea_b3_08),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Health => "Health",
            Self::Mana => "Mana",
            Self::Experience => "Experience",
        }
    }
}

#[derive(Clone, Debug)]
pub struct HudBar {
    kind: HudKind,
    label: String,
    value: f32,
    max: f32,
    segments: u16,
    low: f32,
}

impl HudBar {
    /// `value` is clamped to 0 to `max`.
    #[must_use]
    pub fn new(kind: HudKind, value: f32, max: f32) -> Self {
        let max = if max > 0.0 { max } else { 1.0 };
        Self {
            kind,
            label: kind.label().to_owned(),
            value: if value.is_nan() {
                0.0
            } else {
                value.clamp(0.0, max)
            },
            max,
            segments: 20,
            low: 0.3,
        }
    }

    /// The accessible name, such as that of the player or enemy.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// How many blocks the bar is made of; 0 makes it smooth.
    #[must_use]
    pub fn segments(mut self, segments: u16) -> Self {
        self.segments = segments;
        self
    }

    /// The share, from 0 to 1, at which a health bar starts to pulse.
    #[must_use]
    pub fn low(mut self, share: f32) -> Self {
        self.low = share;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let share = self.value / self.max;
        let (segments, color) = (self.segments, self.kind.color());
        let rest = mix(theme.background, color, 20);
        let gliding = move |opacity: f32| {
            glide(share, share, Duration::from_millis(300), move |share| {
                let blocks = Blocks {
                    share,
                    segments,
                    colors: [mix(rest, color, percent(opacity)), rest],
                };
                filling(blocks, draw)
            })
        };
        let bar: Widget = if self.kind == HudKind::Health && share <= self.low {
            Looping::new(Duration::from_millis(1200), move |phase| {
                gliding((phase * TAU).cos().mul_add(0.25, 0.75))
            })
            .into()
        } else {
            gliding(1.0)
        };
        let body = frame(
            SizedBox::new().height(12.0).child(bar),
            theme.background,
            theme.foreground,
        );
        Semantics::new(ExcludeSemantics::new(body))
            .role(SemanticRole::ProgressBar)
            .label(self.label.clone())
            .value(format!("{} of {}", self.value, self.max))
            .numeric_range(0.0, self.max.into())
            .numeric_value(self.value.into())
            .into()
    }
}

/// An opacity from 0 to 1 as a whole percentage.
fn percent(opacity: f32) -> u8 {
    (0..=100)
        .find(|percent| f32::from(*percent) >= opacity * 100.0)
        .unwrap_or(100)
}

#[derive(PartialEq)]
struct Blocks {
    share: f32,
    segments: u16,
    /// The filled part, then the rest.
    colors: [Color; 2],
}

fn draw(blocks: &Blocks, canvas: &mut Canvas, size: Size) {
    let mut block = |x: f32, width: f32, color: Color| {
        canvas.draw_rect(
            Rect::from_origin_size(Offset::new(x, 0.0), Size::new(width, size.height)),
            &Paint::new().color(color).anti_alias(false),
        );
    };
    if blocks.segments == 0 {
        block(0.0, size.width, blocks.colors[1]);
        block(0.0, size.width * blocks.share, blocks.colors[0]);
        return;
    }
    let count = f32::from(blocks.segments);
    let step = size.width / count;
    let filled = (blocks.share * count).round();
    for index in 0..blocks.segments {
        let index = f32::from(index);
        let color = blocks.colors[usize::from(index >= filled)];
        block(index * step, (step - PIXEL / 2.0).max(1.0), color);
    }
}

impl From<HudBar> for Widget {
    fn from(value: HudBar) -> Self {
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
