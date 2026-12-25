# Filament timer

The time that has passed, next to small lamps that a light runs over.

```sh
cargo incular add smoothui/filament_timer
```

- Works with incular 0.1.6
- Also adds: drawing, elapsed, motion, theme, timer

## Usage

```rust
use crate::ui::{button::Button, smoothui::filament_timer::FilamentTimer};
use incular::prelude::*;

pub fn preview() -> Widget {
    let (seconds, running) = (Signal::new(74), Signal::new(true));
    let timer = FilamentTimer::new("Recording", seconds, running.clone());
    let button = Builder::new(move |_| {
        let (on, signal) = (running.get(), running.clone());
        Button::new(if on { "Pause" } else { "Go on" })
            .on_press(move || {
                signal.set(!on);
            })
            .into()
    });
    Row::new([Widget::from(timer), button.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
```

## ui/smoothui/filament_timer.rs

```rust
//! The time that has passed, next to small lamps that a light runs over.

use super::super::{
    drawing::{drawing, fade},
    elapsed::elapsed,
    motion::Looping,
    theme::{Theme, hex},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// The seconds, and whether they are counted, are signals you own.
#[derive(Clone)]
pub struct FilamentTimer {
    label: String,
    seconds: Signal<u64>,
    running: Signal<bool>,
}

impl FilamentTimer {
    #[must_use]
    pub fn new(label: impl Into<String>, seconds: Signal<u64>, running: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            seconds,
            running,
        }
    }

    fn build(&self) -> Widget {
        let running = self.running.get();
        let lamps = Looping::new(Duration::from_secs(1), lamps)
            .still(0.5)
            .paused(!running);
        let time = elapsed(Duration::from_secs(self.seconds.get()));
        let shown = Text::new(time.clone()).style(
            Theme::mono(Theme::text(Color::WHITE))
                .font_size(20.0)
                .line_height(Some(1.2)),
        );
        let row = Row::new([lamps.into(), Widget::from(shown)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let pill = Container::new()
            .height(56.0)
            .padding(EdgeInsets::symmetric(18.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x18_18_1b))
                    .border(Border::new(1.0, fade(Color::WHITE, 0.12)))
                    .border_radius(BorderRadius::circular(28.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(row);
        let seconds = self.seconds.clone();
        let pill = every(
            Duration::from_secs(1),
            self.running.clone(),
            move || seconds.update(|seconds| *seconds += 1),
            pill,
        );
        Semantics::new(pill)
            .role(SemanticRole::Status)
            .label(self.label.clone())
            .value(time)
            .exclude_semantics(true)
            .container(true)
            .into()
    }
}

/// Seven by six, with the light as far as `phase`.
fn lamps(phase: f32) -> Widget {
    drawing(Size::new(34.0, 30.0), phase, |phase, canvas, _| {
        for y in 0..6_u8 {
            for x in 0..7_u8 {
                let (x, y) = (f32::from(x), f32::from(y));
                let away = y.mul_add(-0.36, phase.mul_add(14.0, -x - 1.0));
                let light = (-away * away * 0.21).exp().mul_add(0.84, 0.16);
                let at = Offset::new(x.mul_add(4.8, 2.6), y.mul_add(4.8, 3.0));
                let color = hex(0x00f8_7171);
                let glow = Paint::new().color(fade(color, light * light * 0.3));
                canvas.draw_circle(at, 3.0, &glow);
                canvas.draw_circle(at, 1.5, &Paint::new().color(fade(color, light)));
            }
        }
    })
}

impl From<FilamentTimer> for Widget {
    fn from(value: FilamentTimer) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
