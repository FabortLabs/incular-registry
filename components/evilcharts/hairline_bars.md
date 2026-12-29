# Hairline bars

Bars as thin as hairs, which grow wide under the pointer.

```sh
cargo incular add evilcharts/hairline_bars
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/single_bars, motion, theme

## Usage

```rust
use crate::ui::{drawing::scatter, evilcharts::hairline_bars::HairlineBars};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let sales = (0_u16..).zip(days.into_iter().cycle().take(14));
    let sales = sales.map(|(place, day)| (day, scatter(place).mul_add(600.0, 300.0).round()));
    HairlineBars::new("Sales per day", sales).into()
}
```

## ui/evilcharts/hairline_bars.rs

```rust
//! Bars as thin as hairs, which grow wide under the pointer.

use super::{
    super::{drawing::filling, motion::glide, theme::Theme},
    chart::{HEIGHT, float, number},
    single_bars::Bars,
};
use incular::{
    config::{Clip, StackFit},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct HairlineBars(Bars);

impl HairlineBars {
    /// `label` says what the chart shows, for assistive technology. Give the
    /// chart a visible title too.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        bars: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self(Bars::new(label.into(), bars))
    }

    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let (shares, values) = (self.0.shares(), self.0.values.clone());
        let at = hovered.get();
        let layers = shares.iter().copied().enumerate().map(|(place, share)| {
            let wide = if at == Some(place) { 1.0 } else { 0.0 };
            let count = shares.len();
            let value = Text::new(number(values[place]))
                .style(Theme::mono(Theme::small(theme.foreground)))
                .align(TextAlign::Center);
            glide(0.0, wide, Duration::from_millis(220), move |wide| {
                let hair = Hair {
                    place,
                    count,
                    share,
                    wide,
                    ink: theme.foreground,
                };
                let hair = filling(hair, draw);
                if wide <= 0.0 {
                    return hair;
                }
                let value = value.clone();
                let value = LayoutBuilder::new(move |_, room| {
                    let band = room.max_width() / float(count);
                    let value = Opacity::new(wide, value.clone());
                    let top = (1.0 - share).mul_add(room.max_height() - TOP, 4.0);
                    let value = Positioned::new(value)
                        .left((float(place) + 0.5).mul_add(band, -WIDTH / 2.0))
                        .width(WIDTH)
                        .top(4.0_f32.mul_add(-wide, top));
                    Stack::new([value]).clip_behavior(Clip::None).into()
                });
                Stack::new([hair, value.into()])
                    .fit(StackFit::Expand)
                    .into()
            })
        });
        let layers: Rc<[Widget]> = layers.collect();
        let marks = Stack::new(layers.iter().cloned())
            .fit(StackFit::Expand)
            .clip_behavior(Clip::None);
        let chart = self.0.framed(&theme, marks.into(), hovered);
        LimitedBox::new(self.0.told(chart))
            .max_height(HEIGHT)
            .into()
    }
}

/// The room for a value, over the highest bar and beside it.
const TOP: f32 = 22.0;
const WIDTH: f32 = 60.0;

#[derive(PartialEq)]
struct Hair {
    place: usize,
    count: usize,
    share: f32,
    /// From a hair at 0 to a bar at 1.
    wide: f32,
    ink: Color,
}

fn draw(hair: &Hair, canvas: &mut Canvas, size: Size) {
    let band = size.width / float(hair.count.max(1));
    let width = (band - 2.0 - 1.5).max(0.0).mul_add(hair.wide, 1.5);
    let height = (hair.share * (size.height - TOP)).max(1.0);
    let left = float(hair.place).mul_add(band, (band - width) / 2.0);
    let bar = Rect::from_origin_size(
        Offset::new(left, size.height - height),
        Size::new(width, height),
    );
    canvas.draw_rect(bar, &Paint::new().color(hair.ink));
}

impl From<HairlineBars> for Widget {
    fn from(value: HairlineBars) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        )
    }
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
