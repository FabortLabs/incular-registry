# Candlestick chart

How a price moved in each period: where it opened and closed, and how far it went.

```sh
cargo incular add bklit/candlestick_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, motion, theme

## Usage

```rust
use crate::ui::bklit::candlestick_chart::{Candle, CandlestickChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        ("2", Candle::new(182.0, 188.0, 180.0, 186.0)),
        ("3", Candle::new(186.0, 191.0, 184.0, 190.0)),
        ("4", Candle::new(190.0, 192.0, 183.0, 185.0)),
        ("5", Candle::new(185.0, 187.0, 178.0, 180.0)),
        ("6", Candle::new(180.0, 189.0, 179.0, 188.0)),
        ("9", Candle::new(188.0, 196.0, 187.0, 195.0)),
        ("10", Candle::new(195.0, 199.0, 192.0, 193.0)),
        ("11", Candle::new(193.0, 201.0, 191.0, 200.0)),
    ];
    CandlestickChart::new("Share price in March", days).into()
}
```

## ui/bklit/candlestick_chart.rs

```rust
//! How a price moved in each period: where it opened and closed, and how far
//! it went.

use super::super::{
    drawing::{fade, filling},
    evilcharts::{
        chart::{Scale, color, float, number, swatch},
        frame::{BAR, Detail, Frame, grid},
    },
    motion::glide,
    theme::Theme,
};
use incular::{painting::CornerRadii, prelude::*};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candle {
    pub open: f32,
    pub high: f32,
    pub low: f32,
    pub close: f32,
}

impl Candle {
    #[must_use]
    pub const fn new(open: f32, high: f32, low: f32, close: f32) -> Self {
        Self {
            open,
            high,
            low,
            close,
        }
    }

    #[must_use]
    pub fn rises(&self) -> bool {
        self.close >= self.open
    }
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a candle to see its numbers.
#[derive(Clone, Debug)]
pub struct CandlestickChart {
    label: String,
    periods: Rc<[String]>,
    candles: Rc<[Candle]>,
}

impl CandlestickChart {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        candles: impl IntoIterator<Item = (impl Into<String>, Candle)>,
    ) -> Self {
        let (periods, candles): (Vec<String>, Vec<Candle>) = candles
            .into_iter()
            .map(|(period, candle)| (period.into(), candle))
            .unzip();
        Self {
            label: label.into(),
            periods: periods.into(),
            candles: candles.into(),
        }
    }

    fn build(&self, theme: Theme) -> Frame {
        let every = self
            .candles
            .iter()
            .flat_map(|candle| [candle.high, candle.low]);
        let scale = Scale::fitting(every);
        let spoken = self
            .periods
            .iter()
            .zip(&*self.candles)
            .map(|(period, candle)| {
                format!(
                    "{period}: from {} to {}",
                    number(candle.open),
                    number(candle.close)
                )
            });
        let (candles, shown) = (self.candles.clone(), self.candles.clone());
        let colors = [color(&theme, 0), color(&theme, 1)];
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: self.periods.clone(),
            scale,
            legend: Some(legend(&theme, colors)),
            marks: Rc::new(move |hovered| {
                let candles = candles.clone();
                glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
                    let scene = Scene {
                        candles: candles.clone(),
                        scale,
                        hovered,
                        grown,
                        colors,
                        grid: theme.border,
                    };
                    filling(scene, draw)
                })
            }),
            details: Rc::new(move |index| shown.get(index).map_or_else(Vec::new, details)),
        }
    }
}

fn legend(theme: &Theme, colors: [Color; 2]) -> Widget {
    let entries = colors.into_iter().zip(["Up", "Down"]).map(|(color, name)| {
        Row::new([
            swatch(color),
            Text::new(name)
                .style(Theme::small(theme.muted_foreground))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0)
    });
    Wrap::new(entries).spacing(16.0).into()
}

fn details(candle: &Candle) -> Vec<Detail> {
    [
        ("Open", candle.open),
        ("High", candle.high),
        ("Low", candle.low),
        ("Close", candle.close),
    ]
    .into_iter()
    .map(|(name, value)| Detail {
        color: None,
        name: name.into(),
        value: number(value),
    })
    .collect()
}

#[derive(PartialEq)]
struct Scene {
    candles: Rc<[Candle]>,
    scale: Scale,
    hovered: Option<usize>,
    grown: f32,
    /// Of candles that rise, and of those that fall.
    colors: [Color; 2],
    grid: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    const WICK: f32 = 1.5;
    grid(canvas, size, scene.scale, scene.grid);
    let band = size.width / float(scene.candles.len().max(1));
    let width = (band * 0.6).clamp(1.0, BAR);
    for (index, candle) in scene.candles.iter().enumerate() {
        let x = (float(index) + 0.5) * band;
        let color = scene.colors[usize::from(!candle.rises())];
        let faded = scene.hovered.is_some_and(|hovered| hovered != index);
        let paint = Paint::new().color(fade(color, if faded { 0.35 } else { 1.0 }));
        let middle = f32::midpoint(candle.open, candle.close);
        // Candles grow out of their middle.
        let y = |value: f32| {
            let value = (value - middle).mul_add(scene.grown, middle);
            (1.0 - scene.scale.share(value)) * size.height
        };
        let mut block = |from: f32, to: f32, width: f32, corner: f32| {
            let (top, bottom) = (y(from).min(y(to)), y(from).max(y(to)));
            let rect = Rect::from_origin_size(
                Offset::new(x - width / 2.0, top),
                Size::new(width, (bottom - top).max(1.0)),
            );
            canvas.draw_rrect(RRect::new(rect, CornerRadii::uniform(corner)), &paint);
        };
        block(candle.low, candle.open.min(candle.close), WICK, 0.0);
        block(candle.high, candle.open.max(candle.close), WICK, 0.0);
        block(candle.open, candle.close, width, 2.0);
    }
}

impl From<CandlestickChart> for Widget {
    fn from(value: CandlestickChart) -> Self {
        Builder::new(move |context| value.build(Theme::of(context)).into()).into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
