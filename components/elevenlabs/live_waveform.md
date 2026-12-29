# Live waveform

What a microphone hears, as it hears it.

```sh
cargo incular add elevenlabs/live_waveform
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::scatter, elevenlabs::live_waveform::{Hearing, LiveWaveform, WaveLayout},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Stands in for the sound of a microphone.
fn voice(tick: u16, pitch: u16) -> f32 {
    let time = f32::from(tick) * 0.24;
    let loud = (time.sin() * (time * 0.37).cos()).abs();
    let high = f32::from(pitch) / 40.0;
    let level = scatter(tick.wrapping_mul(31).wrapping_add(pitch)).mul_add(0.5, 0.5);
    (loud * level * high.mul_add(-0.75, 1.0)).max(0.05)
}

fn example(layout: WaveLayout) -> Widget {
    Widget::with_mounted_value(
        move || {
            let count = if layout == WaveLayout::Mirrored {
                40
            } else {
                120
            };
            let levels = (0..count).map(|index| match layout {
                WaveLayout::Mirrored => voice(12, index),
                WaveLayout::Scrolling => voice(index, 0),
            });
            let hearing = (Signal::new(Hearing::Live), Signal::new(true));
            (
                Signal::new(levels.collect::<Vec<_>>()),
                hearing,
                Signal::new(count),
            )
        },
        move |(levels, (hearing, live), tick), _| {
            let wave = LiveWaveform::new("Microphone", levels.clone(), hearing.get());
            let wave = SizedBox::new().height(72.0).child(wave.layout(layout));
            let (levels, tick) = (levels.clone(), tick.clone());
            let heard = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                levels.update(|levels| match layout {
                    WaveLayout::Mirrored => {
                        for (level, pitch) in levels.iter_mut().zip(0_u16..) {
                            *level = f32::midpoint(*level, voice(now, pitch));
                        }
                    }
                    WaveLayout::Scrolling => {
                        levels.rotate_left(1);
                        if let Some(last) = levels.last_mut() {
                            *last = voice(now, 0);
                        }
                    }
                });
            };
            let wave = every(Duration::from_millis(50), live.clone(), heard, wave);
            let states = [
                ("Listen", Hearing::Live),
                ("Process", Hearing::Processing),
                ("Off", Hearing::Off),
            ];
            let states = states.map(|(label, state)| {
                let (hearing, live) = (hearing.clone(), live.clone());
                Button::new(label)
                    .size(ButtonSize::Small)
                    .variant(if hearing.get() == state {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_press(move || {
                        hearing.set(state);
                        live.set(state == Hearing::Live);
                    })
            });
            let states = Row::new(states)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            Column::new([wave, states.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(20.0)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(WaveLayout::Mirrored)
}
```

## Examples

### Scrolling

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::scatter, elevenlabs::live_waveform::{Hearing, LiveWaveform, WaveLayout},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Stands in for the sound of a microphone.
fn voice(tick: u16, pitch: u16) -> f32 {
    let time = f32::from(tick) * 0.24;
    let loud = (time.sin() * (time * 0.37).cos()).abs();
    let high = f32::from(pitch) / 40.0;
    let level = scatter(tick.wrapping_mul(31).wrapping_add(pitch)).mul_add(0.5, 0.5);
    (loud * level * high.mul_add(-0.75, 1.0)).max(0.05)
}

fn example(layout: WaveLayout) -> Widget {
    Widget::with_mounted_value(
        move || {
            let count = if layout == WaveLayout::Mirrored {
                40
            } else {
                120
            };
            let levels = (0..count).map(|index| match layout {
                WaveLayout::Mirrored => voice(12, index),
                WaveLayout::Scrolling => voice(index, 0),
            });
            let hearing = (Signal::new(Hearing::Live), Signal::new(true));
            (
                Signal::new(levels.collect::<Vec<_>>()),
                hearing,
                Signal::new(count),
            )
        },
        move |(levels, (hearing, live), tick), _| {
            let wave = LiveWaveform::new("Microphone", levels.clone(), hearing.get());
            let wave = SizedBox::new().height(72.0).child(wave.layout(layout));
            let (levels, tick) = (levels.clone(), tick.clone());
            let heard = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                levels.update(|levels| match layout {
                    WaveLayout::Mirrored => {
                        for (level, pitch) in levels.iter_mut().zip(0_u16..) {
                            *level = f32::midpoint(*level, voice(now, pitch));
                        }
                    }
                    WaveLayout::Scrolling => {
                        levels.rotate_left(1);
                        if let Some(last) = levels.last_mut() {
                            *last = voice(now, 0);
                        }
                    }
                });
            };
            let wave = every(Duration::from_millis(50), live.clone(), heard, wave);
            let states = [
                ("Listen", Hearing::Live),
                ("Process", Hearing::Processing),
                ("Off", Hearing::Off),
            ];
            let states = states.map(|(label, state)| {
                let (hearing, live) = (hearing.clone(), live.clone());
                Button::new(label)
                    .size(ButtonSize::Small)
                    .variant(if hearing.get() == state {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_press(move || {
                        hearing.set(state);
                        live.set(state == Hearing::Live);
                    })
            });
            let states = Row::new(states)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            Column::new([wave, states.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(20.0)
                .into()
        },
    )
}

pub fn scrolling() -> Widget {
    example(WaveLayout::Scrolling)
}
```

## ui/elevenlabs/live_waveform.rs

```rust
//! What a microphone hears, as it hears it.

use super::super::{
    drawing::{fade, filling},
    letters::position,
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Hearing {
    /// Nobody listens: a line of dots.
    #[default]
    Off,
    /// The levels are drawn.
    Live,
    /// What was heard is being worked on: a wave goes through the bars.
    Processing,
}

/// How the levels are laid out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WaveLayout {
    /// The levels are pitches, from low to high. They are drawn from the
    /// middle to both sides.
    #[default]
    Mirrored,
    /// The levels are moments, the newest last. That is at the right.
    Scrolling,
}

/// Fills its parent, which must bound it.
///
/// The levels, from 0 to 1, are a signal you own: set them about thirty times
/// a second from the sound that your app records.
#[derive(Clone)]
pub struct LiveWaveform {
    label: String,
    levels: Signal<Vec<f32>>,
    hearing: Hearing,
    layout: WaveLayout,
}

impl LiveWaveform {
    #[must_use]
    pub fn new(label: impl Into<String>, levels: Signal<Vec<f32>>, hearing: Hearing) -> Self {
        Self {
            label: label.into(),
            levels,
            hearing,
            layout: WaveLayout::default(),
        }
    }

    #[must_use]
    pub const fn layout(mut self, layout: WaveLayout) -> Self {
        self.layout = layout;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let color = theme.foreground;
        let wave: Widget = match self.hearing {
            Hearing::Off => filling(Wave::new(Shape::Dots, color), draw),
            Hearing::Live => {
                let levels = self.levels.get().into();
                let shape = match self.layout {
                    WaveLayout::Mirrored => Shape::Mirrored(levels),
                    WaveLayout::Scrolling => Shape::Scrolling(levels),
                };
                filling(Wave::new(shape, color), draw)
            }
            Hearing::Processing => Looping::new(Duration::from_secs(7), move |phase| {
                filling(Wave::new(Shape::Working(phase), color), draw)
            })
            .into(),
        };
        let said = match self.hearing {
            Hearing::Off => "Off",
            Hearing::Live => "Listening",
            Hearing::Processing => "Processing",
        };
        Semantics::new(wave)
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(said)
            .into()
    }
}

#[derive(PartialEq)]
enum Shape {
    Dots,
    Mirrored(Rc<[f32]>),
    Scrolling(Rc<[f32]>),
    /// How far through its round the wave is, from 0 to 1.
    Working(f32),
}

impl Shape {
    /// The level of a bar in a place from 0 to 1. `back` is how many bars
    /// are to its right.
    fn level(&self, place: f32, back: usize) -> f32 {
        /// Nothing is quieter: a bar is always there.
        const LEAST: f32 = 0.05;
        // From -1 at the left to 1 at the right.
        let side = place.mul_add(2.0, -1.0);
        match self {
            Self::Dots => 0.0,
            Self::Mirrored(levels) => {
                let mut pitches = levels.iter().zip(1_u16..);
                let end = side.abs() * position(levels.len());
                let level = pitches.find(|(_, pitch)| f32::from(*pitch) >= end);
                level.map_or(LEAST, |(level, _)| level.clamp(LEAST, 1.0))
            }
            Self::Scrolling(levels) => {
                let level = levels.iter().rev().nth(back);
                level.map_or(0.0, |level| level.clamp(LEAST, 1.0))
            }
            Self::Working(phase) => {
                let turn = phase * TAU;
                let waves = [
                    turn.mul_add(3.0, side * 3.0).sin() * 0.25,
                    turn.mul_add(2.0, side * -2.0).sin() * 0.2,
                    turn.mul_add(4.0, side).cos() * 0.15,
                ];
                let level = 0.2 + waves.iter().sum::<f32>();
                (level * side.abs().mul_add(-0.4, 1.0)).clamp(LEAST, 1.0)
            }
        }
    }
}

#[derive(PartialEq)]
struct Wave {
    shape: Shape,
    color: Color,
}

impl Wave {
    const fn new(shape: Shape, color: Color) -> Self {
        Self { shape, color }
    }
}

fn draw(wave: &Wave, canvas: &mut Canvas, size: Size) {
    const BAR: f32 = 3.0;
    const STEP: f32 = 4.0;
    const EDGE: f32 = 24.0;
    // Dots are further apart than bars.
    let step = if wave.shape == Shape::Dots {
        STEP * 2.0
    } else {
        STEP
    };
    let bars = (0_u16..).map(|bar| f32::from(bar).mul_add(step, step / 2.0));
    for (back, right) in bars.take_while(|x| *x < size.width).enumerate() {
        let x = size.width - right;
        let level = wave.shape.level(x / size.width, back);
        let height = (level * size.height).max(BAR);
        // Quiet bars are paler, and both ends fade out.
        let edge = (x.min(right) / EDGE).min(1.0);
        let light = level.mul_add(0.6, 0.4) * edge;
        let bar = Rect::from_origin_size(
            Offset::new(x - BAR / 2.0, (size.height - height) / 2.0),
            Size::new(BAR, height),
        );
        let paint = Paint::new().color(fade(wave.color, light));
        canvas.draw_rrect(RRect::uniform(bar, BAR / 2.0), &paint);
    }
}

impl From<LiveWaveform> for Widget {
    fn from(value: LiveWaveform) -> Self {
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
