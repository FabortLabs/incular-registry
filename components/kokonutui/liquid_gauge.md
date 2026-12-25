# Liquid gauge

A glass that shows how full something is, and can be filled by hand.

```sh
cargo incular add kokonutui/liquid_gauge
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::liquid_gauge::LiquidGauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(62),
        |percent, _| LiquidGauge::new("Water drunk today", percent.clone()).into(),
    )
}
```

## Examples

### Only to read

```rust
use crate::ui::{kokonutui::liquid_gauge::LiquidGauge, theme::hex};
use incular::prelude::*;

pub fn read_only() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(28),
        |percent, _| {
            LiquidGauge::new("Fuel", percent.clone())
                .read_only(true)
                .color(hex(0x00f5_9e0b))
                .size(Size::new(110.0, 160.0))
                .into()
        },
    )
}
```

## ui/kokonutui/liquid_gauge.rs

```rust
//! A glass that shows how full something is, and can be filled by hand.

use super::super::{
    drawing::{fade, filling},
    motion::{Looping, glide},
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    config::Clip,
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

#[derive(Clone)]
pub struct LiquidGauge {
    label: String,
    percent: Signal<u8>,
    read_only: bool,
    color: Color,
    size: Size,
}

impl LiquidGauge {
    /// `percent` is from 0 to 100.
    #[must_use]
    pub fn new(label: impl Into<String>, percent: Signal<u8>) -> Self {
        Self {
            label: label.into(),
            percent,
            read_only: false,
            color: hex(0x0038_bdf8),
            size: Size::new(140.0, 200.0),
        }
    }

    /// Whether it only shows the value.
    #[must_use]
    pub const fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Defaults to 140 by 200.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    fn change(&self, by: i16) {
        let percent = i16::from(self.percent.get_untracked()) + by;
        let percent = u8::try_from(percent.clamp(0, 100)).unwrap_or_default();
        self.percent.set(percent);
    }

    fn fill_to(&self, y: f32) {
        let share = 1.0 - (y / self.size.height).clamp(0.0, 1.0);
        let wanted = share * 100.0;
        let near = |percent: &u8| (f32::from(*percent) - wanted).abs();
        let percent = (0..=100).min_by(|one, two| near(one).total_cmp(&near(two)));
        self.percent.set(percent.unwrap_or_default());
    }

    fn glass(&self, theme: &Theme, percent: u8) -> Widget {
        let level = f32::from(percent) / 100.0;
        let (color, theme) = (self.color, *theme);
        let liquid = glide(level, level, Duration::from_millis(600), move |level| {
            Looping::new(Duration::from_secs(3), move |phase| {
                filling(
                    Liquid {
                        level,
                        phase,
                        color,
                    },
                    draw,
                )
            })
            .into()
        });
        let words =
            Text::new(format!("{percent}%")).style(Theme::title(theme.foreground).font_size(28.0));
        let corners = BorderRadius::circular(24.0);
        Container::new()
            .width(self.size.width)
            .height(self.size.height)
            .clip_behavior(Clip::AntiAlias)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(corners),
            )
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(2.0, theme.input))
                    .border_radius(corners),
            )
            .child(Stack::new([
                Positioned::fill(liquid),
                Positioned::fill(Center::new(words)),
            ]))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let percent = self.percent.get();
        let value = format!("{percent}%");
        let glass = self.glass(theme, percent);
        if self.read_only {
            return Semantics::new(ExcludeSemantics::new(glass))
                .role(SemanticRole::ProgressBar)
                .label(self.label.clone())
                .value(value)
                .container(true)
                .into();
        }
        let (keys, up, down) = (self.clone(), self.clone(), self.clone());
        let slider = Pressable::new(self.label.clone(), move |_, _| {
            ExcludeSemantics::new(glass.clone()).into()
        })
        .radius(24.0)
        .on_key(move |event| {
            let by = match event.code {
                Code::ArrowUp | Code::ArrowRight => 1,
                Code::ArrowDown | Code::ArrowLeft => -1,
                Code::PageUp => 10,
                Code::PageDown => -10,
                Code::Home => -100,
                Code::End => 100,
                _ => return false,
            };
            keys.change(by);
            true
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(value.clone())
                .on_increase(move || up.change(5))
                .on_decrease(move || down.change(-5))
        });
        let (press, drag) = (self.clone(), self.clone());
        GestureDetector::new(slider)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| press.fill_to(event.local_position.y))
            .on_pan_update(move |event| drag.fill_to(event.local_position.y))
            .into()
    }
}

#[derive(PartialEq)]
struct Liquid {
    level: f32,
    phase: f32,
    color: Color,
}

fn draw(liquid: &Liquid, canvas: &mut Canvas, size: Size) {
    const STEPS: u8 = 32;
    // Flat when it is empty or full.
    let height = 6.0 * (liquid.level * (1.0 - liquid.level) * 4.0).min(1.0);
    let top = size.height * (1.0 - liquid.level);
    for (shift, light) in [(0.35, 0.45), (0.0, 0.8)] {
        let mut path = Path::builder();
        path.move_to(Offset::new(0.0, size.height));
        for step in 0..=STEPS {
            let along = f32::from(step) / f32::from(STEPS);
            // The one behind goes the other way.
            let phase = if shift > 0.0 {
                -liquid.phase
            } else {
                liquid.phase
            };
            let wave = ((along + phase + shift) * TAU).sin();
            path.line_to(Offset::new(along * size.width, wave.mul_add(height, top)));
        }
        path.line_to(Offset::new(size.width, size.height));
        path.close();
        let paint = Paint::new().color(fade(liquid.color, light));
        canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
    }
}

impl From<LiquidGauge> for Widget {
    fn from(value: LiquidGauge) -> Self {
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
