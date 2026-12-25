# Logos flip

Logos on cards that turn over one after the other, to show the next ones.

```sh
cargo incular add ncdai/logos_flip
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::{
    icons::lucide, ncdai::logos_flip::LogosFlip, theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let logo = |icon: Vector, name: &'static str| {
        Widget::from(Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            Row::new([
                vector(icon, 18.0, color),
                Text::new(name).style(Theme::label(color)).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
        }))
    };
    LogosFlip::new(
        3,
        [
            logo(lucide::ROCKET, "Orbit"),
            logo(lucide::LEAF, "Fern"),
            logo(lucide::ZAP, "Volt"),
            logo(lucide::HEXAGON, "Hive"),
            logo(lucide::COFFEE, "Brew"),
            logo(lucide::COMPASS, "North"),
        ],
    )
    .into()
}
```

Its icons: `cargo incular add icons/lucide/coffee icons/lucide/compass icons/lucide/hexagon icons/lucide/leaf icons/lucide/rocket icons/lucide/zap`

## ui/ncdai/logos_flip.rs

```rust
//! Logos on cards that turn over one after the other, to show the next ones.

use super::super::{
    letters::position,
    motion::{Looping, step},
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::PI, rc::Rc, time::Duration};

/// Shows as many logos as there are `columns`, and turns them all every
/// three seconds.
#[derive(Clone)]
pub struct LogosFlip {
    logos: Rc<[Widget]>,
    columns: usize,
}

impl LogosFlip {
    #[must_use]
    pub fn new(columns: usize, logos: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            logos: logos.into_iter().map(Into::into).collect(),
            columns: columns.max(1),
        }
    }

    /// The card in `column` during lap `lap`, turned over from 0 to 1.
    fn card(&self, column: usize, lap: usize, turn: f32, theme: &Theme) -> Widget {
        let lap = if turn > 0.5 { lap + 1 } else { lap };
        let logo = self.logos[(lap * self.columns + column) % self.logos.len()].clone();
        let card = Container::new()
            .height(80.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(logo);
        let high = (turn * PI).cos().abs().max(0.02);
        Transform::scale_non_uniform(1.0, high, card).into()
    }
}

/// How many laps it takes for the first logos to come back.
const fn laps(logos: usize, columns: usize) -> usize {
    let (mut one, mut other) = (logos, columns);
    while other > 0 {
        (one, other) = (other, one % other);
    }
    logos / one
}

impl From<LogosFlip> for Widget {
    fn from(value: LogosFlip) -> Self {
        const LAP: Duration = Duration::from_secs(3);
        /// How long a card turns, and how much later the next one starts, as
        /// shares of a lap.
        const TURN: f32 = 0.2;
        const LATER: f32 = 0.04;
        if value.logos.is_empty() {
            return SizedBox::shrink().into();
        }
        let laps = laps(value.logos.len(), value.columns);
        let time = LAP * u32::try_from(laps).unwrap_or(1);
        Builder::new(move |context| {
            let (theme, value) = (Theme::of(context), value.clone());
            Looping::new(time, move |phase| {
                let (lap, share) = step(phase, laps);
                let cards = (0..value.columns).map(|column| {
                    let start = position(column).mul_add(LATER, 0.5);
                    let turn = ((share - start) / TURN).clamp(0.0, 1.0);
                    Expanded::new(value.card(column, lap, turn, &theme))
                });
                Row::new(cards).spacing(8.0).into()
            })
            .paused(laps < 2)
            .into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
