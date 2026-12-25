# Waveform

The shape of a sound, with the part already played marked.

```sh
cargo incular add elevenlabs/waveform
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::elevenlabs::waveform::Waveform;
use incular::prelude::*;

pub fn preview() -> Widget {
    let levels = (0_u8..90).map(|index| {
        let place = f32::from(index);
        ((place * 0.35).sin() * (place * 0.12).cos())
            .abs()
            .mul_add(0.8, 0.1)
    });
    let voice_note = Waveform::new("Voice note, 40% played", levels).played(0.4);
    SizedBox::new().height(80.0).child(voice_note).into()
}
```

## ui/elevenlabs/waveform.rs

```rust
//! The shape of a sound, with the part already played marked.

use super::super::{
    drawing::{fade, filling},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Fills its parent, which must bound it.
#[derive(Clone, Debug)]
pub struct Waveform {
    label: String,
    levels: Rc<[f32]>,
    played: f32,
    fade_edges: bool,
}

impl Waveform {
    /// `levels` are loudnesses from 0 to 1, over the whole sound. They are
    /// spread over as many bars as fit.
    #[must_use]
    pub fn new(label: impl Into<String>, levels: impl IntoIterator<Item = f32>) -> Self {
        Self {
            label: label.into(),
            levels: levels.into_iter().collect(),
            played: 1.0,
            fade_edges: false,
        }
    }

    /// How much has been played, from 0 to 1. The rest is paler.
    #[must_use]
    pub fn played(mut self, share: f32) -> Self {
        self.played = share;
        self
    }

    /// Lets both ends fade out, for a sound that is still going on.
    #[must_use]
    pub fn fade_edges(mut self, fade: bool) -> Self {
        self.fade_edges = fade;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let wave = Wave {
            levels: self.levels.clone(),
            played: self.played,
            fade_edges: self.fade_edges,
            color: theme.foreground,
        };
        Semantics::new(filling(wave, draw))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .into()
    }
}

#[derive(PartialEq)]
struct Wave {
    levels: Rc<[f32]>,
    played: f32,
    fade_edges: bool,
    color: Color,
}

fn draw(wave: &Wave, canvas: &mut Canvas, size: Size) {
    const BAR: f32 = 3.0;
    const STEP: f32 = 5.0;
    const EDGE: f32 = 24.0;
    if wave.levels.is_empty() {
        return;
    }
    let mut levels = wave.levels.iter().zip(1_u16..).peekable();
    let count = f32::from(u16::try_from(wave.levels.len()).unwrap_or(u16::MAX));
    let places = (0_u16..)
        .map(|index| f32::from(index) * STEP)
        .take_while(|x| x + BAR <= size.width);
    for x in places {
        let share = (x + BAR / 2.0) / size.width;
        while levels
            .peek()
            .is_some_and(|(_, end)| f32::from(*end) / count < share)
        {
            levels.next();
        }
        let level = levels
            .peek()
            .map_or(0.0, |(level, _)| level.clamp(0.0, 1.0));
        let height = (level * size.height).max(BAR);
        let mut opacity = if share <= wave.played { 1.0 } else { 0.3 };
        if wave.fade_edges {
            opacity *= (x.min(size.width - x) / EDGE).min(1.0);
        }
        let bar = Rect::from_origin_size(
            Offset::new(x, (size.height - height) / 2.0),
            Size::new(BAR, height),
        );
        let paint = Paint::new().color(fade(wave.color, opacity));
        canvas.draw_rrect(RRect::uniform(bar, BAR / 2.0), &paint);
    }
}

impl From<Waveform> for Widget {
    fn from(value: Waveform) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
