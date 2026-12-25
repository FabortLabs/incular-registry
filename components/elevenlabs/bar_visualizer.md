# Bar visualizer

Bars that show what a voice agent is doing.

```sh
cargo incular add elevenlabs/bar_visualizer
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::bar_visualizer::{AgentState, BarVisualizer},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let levels = Signal::new(vec![0.5; 11]);
    let bars = BarVisualizer::new(AgentState::Speaking, levels.clone());
    // Your audio code sets the levels; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.08);
        let time = time.get_untracked();
        let bands = (0_u8..11).map(f32::from);
        let level = |band: f32| {
            let wave = band.mul_add(1.7, time * 7.0).sin() * band.mul_add(-0.6, time * 3.1).cos();
            wave.mul_add(0.4, 0.55)
        };
        levels.set(bands.map(level).collect());
    };
    let bars = SizedBox::new().width(260.0).height(80.0).child(bars);
    every(Duration::from_millis(80), Signal::new(true), listen, bars)
}
```

## Examples

### Thinking

```rust
use crate::ui::elevenlabs::bar_visualizer::{AgentState, BarVisualizer};
use incular::prelude::*;

pub fn thinking() -> Widget {
    let bars = BarVisualizer::new(AgentState::Thinking, Signal::new(Vec::new()));
    SizedBox::new().width(260.0).height(80.0).child(bars).into()
}
```

### Connecting

```rust
use crate::ui::elevenlabs::bar_visualizer::{AgentState, BarVisualizer};
use incular::prelude::*;

pub fn connecting() -> Widget {
    let bars = BarVisualizer::new(AgentState::Connecting, Signal::new(Vec::new()));
    SizedBox::new().width(260.0).height(80.0).child(bars).into()
}
```

## ui/elevenlabs/bar_visualizer.rs

```rust
//! Bars that show what a voice agent is doing.

use super::super::{
    drawing::{fade, filling},
    motion::{Looping, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentState {
    /// Light runs from both ends to the middle.
    Connecting,
    /// The middle bar blinks.
    Listening,
    /// Light runs back and forth.
    Thinking,
    /// The bars follow the sound.
    Speaking,
}

impl AgentState {
    const fn label(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::Listening => "Listening",
            Self::Thinking => "Thinking",
            Self::Speaking => "Speaking",
        }
    }
}

/// Fills its parent, which must bound it.
#[derive(Clone)]
pub struct BarVisualizer {
    state: AgentState,
    levels: Signal<Vec<f32>>,
    bars: u16,
}

impl BarVisualizer {
    /// `levels` is how loud each bar's band is, from 0 to 1. Update it from
    /// your audio code; there is a bar for each, or 15 while it is empty.
    #[must_use]
    pub fn new(state: AgentState, levels: Signal<Vec<f32>>) -> Self {
        Self {
            state,
            levels,
            bars: 15,
        }
    }

    /// How many bars there are while `levels` is empty.
    #[must_use]
    pub fn bars(mut self, bars: u16) -> Self {
        self.bars = bars.max(1);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let state = self.state;
        let mut levels = self.levels.get();
        if levels.is_empty() {
            levels = vec![0.0; self.bars.into()];
        }
        let levels: Rc<[f32]> = levels.into();
        let color = theme.primary;
        let bars = move |phase: f32| {
            let bars = Bars {
                levels: levels.clone(),
                lit: lit(state, phase, levels.len()),
                color,
            };
            filling(bars, draw)
        };
        let content: Widget = if state == AgentState::Speaking {
            bars(0.0)
        } else {
            Looping::new(Duration::from_millis(1500), bars).into()
        };
        Semantics::new(ExcludeSemantics::new(content))
            .role(SemanticRole::Status)
            .label(state.label())
            .into()
    }
}

/// The two bars that are lit, which can be the same one; none means all.
fn lit(state: AgentState, phase: f32, count: usize) -> Option<[usize; 2]> {
    let last = count.saturating_sub(1);
    match state {
        AgentState::Speaking => None,
        AgentState::Listening => {
            let middle = if phase < 0.5 { last / 2 } else { count };
            Some([middle, middle])
        }
        AgentState::Connecting => {
            let (index, _) = step(phase, last / 2 + 1);
            Some([index, last - index])
        }
        AgentState::Thinking => {
            let (index, _) = step(phase, (2 * last).max(1));
            let index = if index > last {
                2 * last - index
            } else {
                index
            };
            Some([index, index])
        }
    }
}

#[derive(PartialEq)]
struct Bars {
    levels: Rc<[f32]>,
    lit: Option<[usize; 2]>,
    color: Color,
}

fn draw(bars: &Bars, canvas: &mut Canvas, size: Size) {
    let count = f32::from(u16::try_from(bars.levels.len()).unwrap_or(u16::MAX));
    let slot = size.width / count;
    let width = (slot * 0.6).min(12.0);
    for ((index, level), place) in bars.levels.iter().enumerate().zip(0_u16..) {
        let on = bars.lit.is_none_or(|lit| lit.contains(&index));
        // Even silence shows a dot.
        let height = (level.clamp(0.0, 1.0) * size.height).max(width);
        let origin = Offset::new(
            (f32::from(place) + 0.5).mul_add(slot, -width / 2.0),
            (size.height - height) / 2.0,
        );
        let bar = Rect::from_origin_size(origin, Size::new(width, height));
        let color = fade(bars.color, if on { 1.0 } else { 0.25 });
        canvas.draw_rrect(RRect::uniform(bar, width / 2.0), &Paint::new().color(color));
    }
}

impl From<BarVisualizer> for Widget {
    fn from(value: BarVisualizer) -> Self {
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
