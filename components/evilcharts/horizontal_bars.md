# Horizontal bars

Bars from left to right, for long names or many of them.

```sh
cargo incular add evilcharts/horizontal_bars
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/texture, motion, theme

## Usage

```rust
use crate::ui::evilcharts::{chart::Series, horizontal_bars::HorizontalBars};
use incular::prelude::*;

const PLACES: [&str; 5] = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan"];

pub fn preview() -> Widget {
    chart().into()
}

fn chart() -> HorizontalBars {
    let ships = [
        Series::new("Arrived", [41.0, 34.0, 28.0, 19.0, 12.0]),
        Series::new("Left", [37.0, 36.0, 21.0, 14.0, 15.0]),
    ];
    HorizontalBars::new("Ships per port", PLACES, ships)
}
```

## Examples

### Stacked

```rust
use crate::ui::evilcharts::{chart::Series, horizontal_bars::HorizontalBars};
use incular::prelude::*;

const PLACES: [&str; 5] = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan"];

pub fn stacked() -> Widget {
    chart().stacked().into()
}

fn chart() -> HorizontalBars {
    let ships = [
        Series::new("Arrived", [41.0, 34.0, 28.0, 19.0, 12.0]),
        Series::new("Left", [37.0, 36.0, 21.0, 14.0, 15.0]),
    ];
    HorizontalBars::new("Ships per port", PLACES, ships)
}
```

### Hatched

```rust
use crate::ui::evilcharts::{
    chart::Series, horizontal_bars::HorizontalBars, texture::Texture,
};
use incular::prelude::*;

const PLACES: [&str; 5] = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan"];

pub fn hatched() -> Widget {
    let ships = [Series::new("Ships", [41.0, 34.0, 28.0, 19.0, 12.0])];
    HorizontalBars::new("Ships per port", PLACES, ships)
        .texture(Texture::Hatched)
        .into()
}
```

## ui/evilcharts/horizontal_bars.rs

```rust
//! Bars from left to right, for long names or many of them.

use super::{
    super::{drawing::filling, motion::glide, theme::Theme},
    chart::{Scale, Series, color, description, float, legend, number},
    texture::{Texture, fill},
};
use incular::{
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::{rc::Rc, time::Duration};

const BAR: f32 = 14.0;
const GAP: f32 = 2.0;

/// As wide as its parent and as high as its bars need. Values below 0 count
/// as 0.
#[derive(Clone, Debug)]
pub struct HorizontalBars {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    stacked: bool,
    texture: Texture,
    names: f32,
}

impl HorizontalBars {
    /// `label` says what the chart shows, for assistive technology. Give the
    /// chart a visible title too.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            stacked: false,
            texture: Texture::Solid,
            names: 72.0,
        }
    }

    /// One bar for each category, for the parts of a whole.
    #[must_use]
    pub const fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    #[must_use]
    pub const fn texture(mut self, texture: Texture) -> Self {
        self.texture = texture;
        self
    }

    /// The width of the names. Defaults to 72.
    #[must_use]
    pub const fn names(mut self, width: f32) -> Self {
        self.names = width;
        self
    }

    fn sum(&self, place: usize) -> f32 {
        let values = self.series.iter().map(|series| series.at(place).max(0.0));
        values.sum()
    }

    fn row(&self, theme: &Theme, place: usize, scale: Scale, hovered: Option<usize>) -> Widget {
        let faded = hovered.is_some_and(|other| other != place);
        let values: Vec<f32> = self
            .series
            .iter()
            .map(|one| one.at(place).max(0.0))
            .collect();
        let lines = if self.stacked { 1 } else { values.len().max(1) };
        let height = float(lines).mul_add(BAR + GAP, -GAP);
        let colors: Vec<Color> = (0..values.len()).map(|index| color(theme, index)).collect();
        let (stacked, texture) = (self.stacked, self.texture);
        let bars = glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
            let bars = Bars {
                shares: values.iter().map(|value| scale.share(*value)).collect(),
                colors: colors.clone(),
                stacked,
                texture,
                grown,
            };
            filling(bars, draw)
        });
        let name = Text::new(self.categories[place].clone())
            .style(Theme::small(theme.muted_foreground))
            .align(TextAlign::Right)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let ink = if hovered == Some(place) {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let sum = Text::new(number(self.sum(place)))
            .style(Theme::small(ink).font_weight(FontWeight::MEDIUM))
            .align(TextAlign::Right);
        let row = Row::new([
            Widget::from(SizedBox::new().width(self.names).child(name)),
            Expanded::new(SizedBox::new().height(height).child(bars)).into(),
            SizedBox::new().width(44.0).child(sum).into(),
        ])
        .spacing(10.0);
        Opacity::new(if faded { 0.4 } else { 1.0 }, row).into()
    }

    fn build(&self, theme: &Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let count = self.categories.len();
        let scale = if self.stacked {
            Scale::around((0..count).map(|place| self.sum(place)))
        } else {
            let values = self.series.iter().flat_map(|one| one.values.iter());
            Scale::around(values.copied())
        };
        let now = hovered.get();
        let rows = (0..count).map(|place| {
            let (enter, leave) = (hovered.clone(), hovered.clone());
            let row = self.row(theme, place, scale, now);
            let row = Padding::new(EdgeInsets::symmetric(0.0, 5.0), row);
            MouseRegion::new(row)
                .on_enter(move |_| {
                    enter.set(Some(place));
                })
                .on_exit(move |_| {
                    leave.set(None);
                })
                .into()
        });
        let mut parts: Vec<Widget> = Vec::new();
        if self.series.len() > 1 {
            let names = self.series.iter().map(|series| (series.name.clone(), None));
            let legend = legend(theme, names);
            parts.push(Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 8.0), legend).into());
        }
        parts.extend(rows);
        let chart = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(description(&self.categories, &self.series))
            .into()
    }
}

#[derive(PartialEq)]
struct Bars {
    shares: Vec<f32>,
    colors: Vec<Color>,
    stacked: bool,
    texture: Texture,
    grown: f32,
}

fn draw(bars: &Bars, canvas: &mut Canvas, size: Size) {
    let mut at = Offset::ZERO;
    for (share, color) in bars.shares.iter().zip(&bars.colors) {
        let width = share * size.width * bars.grown;
        if width >= 1.0 {
            let area = Rect::from_origin_size(at, Size::new(width, BAR));
            let mut shape = Path::builder();
            shape.rounded_rect(area, CornerRadii::uniform(4.0_f32.min(width / 2.0)));
            fill(canvas, shape.build(), area, *color, bars.texture);
        }
        if bars.stacked {
            at.x += width + GAP;
        } else {
            at.y += BAR + GAP;
        }
    }
}

impl From<HorizontalBars> for Widget {
    fn from(value: HorizontalBars) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(&Theme::of(context), hovered),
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
