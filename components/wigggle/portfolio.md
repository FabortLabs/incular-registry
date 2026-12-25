# Portfolio

How something is divided, as a ring in parts.

```sh
cargo incular add wigggle/portfolio
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme, wigggle/hues, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::portfolio::Portfolio;
use incular::prelude::*;

pub fn preview() -> Widget {
    Portfolio::new(
        "Portfolio",
        "€24.8k",
        [
            ("Shares", 13_600.0),
            ("Bonds", 5_950.0),
            ("Gold", 3_220.0),
            ("Cash", 2_030.0),
        ],
    )
    .into()
}
```

## ui/wigggle/portfolio.rs

```rust
//! How something is divided, as a ring in parts.

use super::{
    super::{
        drawing::{center, drawing, square},
        motion::glide,
        theme::Theme,
    },
    hues::hue,
    tile::{Shape, digits, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

/// There is room for four parts.
#[derive(Clone, Debug)]
pub struct Portfolio {
    title: String,
    total: String,
    parts: Vec<(String, f32)>,
}

impl Portfolio {
    /// `total` stands in the ring. The parts are amounts in any unit.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        total: impl Into<String>,
        parts: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let parts = parts.into_iter().take(4);
        let mut parts: Vec<(String, f32)> = parts
            .map(|(name, amount)| (name.into(), amount.max(0.0)))
            .collect();
        let whole: f32 = parts.iter().map(|(_, amount)| amount).sum();
        for (_, amount) in &mut parts {
            *amount /= whole.max(f32::MIN_POSITIVE);
        }
        Self {
            title: title.into(),
            total: total.into(),
            parts,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const RING: f32 = 112.0;
        let shares: Vec<f32> = self.parts.iter().map(|(_, share)| *share).collect();
        let ring = glide(0.0, 1.0, Duration::from_millis(700), move |shown| {
            let ring = Parts {
                shares: shares.clone(),
                shown,
            };
            drawing(Size::new(RING, RING), ring, draw)
        });
        let total = line(&self.total, digits(theme.card_foreground, 17.0));
        let ring = Stack::new([ring, total]).alignment(Alignment::CENTER);
        let names = self.parts.iter().enumerate().map(|(index, (name, share))| {
            let mark = Container::new().width(3.0).height(24.0).decoration(
                BoxDecoration::new()
                    .color(hue(index))
                    .border_radius(BorderRadius::circular(1.5)),
            );
            let name = Text::new(name.clone())
                .style(Theme::small(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let share = Text::new(format!("{:.0} %", share * 100.0))
                .style(Theme::small(theme.muted_foreground));
            Row::new([mark.into(), Widget::from(Expanded::new(name)), share.into()])
                .spacing(8.0)
                .into()
        });
        let side = std::iter::once(header(theme, &self.title, None)).chain(names);
        let side = Column::new(side)
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let content = Row::new([Widget::from(Expanded::new(side)), ring.into()]).spacing(24.0);
        let said = self
            .parts
            .iter()
            .map(|(name, share)| format!("{name} {:.0} %", share * 100.0));
        let said: Vec<String> = said.collect();
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Wide, content)))
            .role(SemanticRole::Image)
            .label(format!("{}, {}", self.title, self.total))
            .value(said.join(", "))
            .into()
    }
}

#[derive(PartialEq)]
struct Parts {
    shares: Vec<f32>,
    /// How much of the ring is there yet.
    shown: f32,
}

fn draw(parts: &Parts, canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 14.0;
    const GAP: f32 = 0.05;
    let oval = square(center(size), (size.width - WIDTH) / 2.0);
    let mut from = -FRAC_PI_2;
    for (index, share) in parts.shares.iter().enumerate() {
        let turn = share * parts.shown * TAU;
        if turn > GAP {
            let paint = Paint::new()
                .color(hue(index))
                .style(PaintStyle::Stroke)
                .stroke_width(WIDTH);
            canvas.draw_arc(oval, from + GAP / 2.0, turn - GAP, false, &paint);
        }
        from += turn;
    }
}

impl From<Portfolio> for Widget {
    fn from(value: Portfolio) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
