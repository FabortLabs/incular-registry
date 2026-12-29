# Trace bars

Bars with a line that goes to the height of the one under the pointer.

```sh
cargo incular add evilcharts/trace_bars
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/single_bars, motion, theme

## Usage

```rust
use crate::ui::evilcharts::{chart::number, trace_bars::TraceBars};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 342.0),
        ("February", 676.0),
        ("March", 512.0),
        ("April", 629.0),
        ("May", 458.0),
        ("June", 781.0),
        ("July", 394.0),
        ("August", 924.0),
        ("September", 647.0),
        ("October", 532.0),
        ("November", 803.0),
        ("December", 271.0),
    ];
    TraceBars::new("Sales per month", "[sales]", months)
        .written(|value| format!("${}", number(value)))
        .into()
}
```

## ui/evilcharts/trace_bars.rs

```rust
//! Bars with a line that goes to the height of the one under the pointer.

use super::{
    super::{
        drawing::{dashes, fade, filling, stroke},
        motion::glide,
        theme::Theme,
    },
    chart::{HEIGHT, float, number},
    single_bars::Bars,
};
use incular::{painting::CornerRadii, prelude::*};
use std::{rc::Rc, time::Duration};

/// The room for the number beside the line.
const SIDE: f32 = 44.0;

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. It shows the highest bar until you point at another.
#[derive(Clone)]
pub struct TraceBars {
    bars: Bars,
    caption: String,
    written: Rc<dyn Fn(f32) -> String>,
}

impl TraceBars {
    /// `label` says what the chart shows, for assistive technology, and
    /// `caption` stands over the value.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        caption: impl Into<String>,
        bars: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            bars: Bars::new(label.into(), bars),
            caption: caption.into(),
            written: Rc::new(number),
        }
    }

    /// Writes the large value, such as with a currency.
    #[must_use]
    pub fn written(mut self, written: impl Fn(f32) -> String + 'static) -> Self {
        self.written = Rc::new(written);
        self
    }

    fn head(&self, theme: &Theme, place: usize) -> Widget {
        let quiet = Theme::mono(Theme::small(theme.muted_foreground));
        let value = (self.written)(self.bars.values[place]);
        let large = Theme::mono(Theme::text(theme.foreground))
            .font_size(28.0)
            .line_height(Some(1.2));
        let left = Column::new([
            Text::new(self.caption.clone()).style(quiet),
            Text::new(value).style(large),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let name = Text::new(self.bars.names[place].clone())
            .style(Theme::mono(Theme::small(theme.foreground)));
        Row::new([Widget::from(left), name.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .into()
    }

    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let Some(shown) = hovered.get().or_else(|| self.bars.best()) else {
            return SizedBox::shrink().into();
        };
        let (shares, most) = (self.bars.shares(), self.bars.most());
        let height = shares[shown];
        let marks = glide(0.0, height, Duration::from_millis(350), move |level| {
            let bars = Traced {
                shares: shares.clone(),
                shown,
                level,
                ink: theme.foreground,
            };
            let tag = tag(&theme, level * most);
            let tag = Align::new(Alignment::new(-1.0, 2.0_f32.mul_add(-level, 1.0)), tag);
            Stack::new([
                Widget::from(
                    Positioned::new(filling(bars, draw))
                        .left(0.0)
                        .right(0.0)
                        .top(TAG / 2.0)
                        .bottom(TAG / 2.0),
                ),
                Positioned::new(tag)
                    .left(-SIDE)
                    .width(SIDE)
                    .top(0.0)
                    .bottom(0.0)
                    .into(),
            ])
            .clip_behavior(incular::config::Clip::None)
            .into()
        });
        let chart = Column::new([
            self.head(&theme, shown),
            Expanded::new(Padding::new(
                EdgeInsets::only(SIDE, 0.0, 0.0, 0.0),
                self.bars.framed(&theme, marks, hovered),
            ))
            .into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
        LimitedBox::new(self.bars.told(chart))
            .max_height(HEIGHT)
            .into()
    }
}

const TAG: f32 = 18.0;

fn tag(theme: &Theme, value: f32) -> Widget {
    let text = Text::new(number(value.round())).style(
        Theme::mono(Theme::small(theme.background))
            .font_size(11.0)
            .line_height_absolute(TAG),
    );
    Container::new()
        .height(TAG)
        .padding(EdgeInsets::symmetric(5.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.foreground)
                .border_radius(BorderRadius::circular(4.0)),
        )
        .child(text)
        .into()
}

#[derive(PartialEq)]
struct Traced {
    shares: Rc<[f32]>,
    shown: usize,
    level: f32,
    ink: Color,
}

fn draw(bars: &Traced, canvas: &mut Canvas, size: Size) {
    let band = size.width / float(bars.shares.len().max(1));
    let width = (band * 0.7).clamp(1.0, 40.0);
    for (place, share) in bars.shares.iter().enumerate() {
        let height = (share * size.height).max(1.0);
        let left = float(place).mul_add(band, (band - width) / 2.0);
        let bar = Rect::from_origin_size(
            Offset::new(left, size.height - height),
            Size::new(width, height),
        );
        let opacity = if place == bars.shown { 1.0 } else { 0.2 };
        let bar = RRect::new(bar, CornerRadii::uniform(4.0_f32.min(width / 2.0)));
        canvas.draw_rrect(bar, &Paint::new().color(fade(bars.ink, opacity)));
    }
    let y = (1.0 - bars.level) * size.height;
    let line = [Offset::new(0.0, y), Offset::new(size.width, y)];
    for [from, to] in dashes(&line, 3.0, 4.0) {
        canvas.draw_line(from, to, &stroke(bars.ink, 1.0));
    }
}

impl From<TraceBars> for Widget {
    fn from(value: TraceBars) -> Self {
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
