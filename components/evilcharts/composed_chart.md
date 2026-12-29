# Composed chart

Bars, lines and areas together, with textures, glows and moving dashes.

```sh
cargo incular add evilcharts/composed_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/curve, evilcharts/frame, evilcharts/texture, motion, theme

## Usage

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Dots, Drawn},
    curve::Curve, texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn preview() -> Widget {
    let series = [
        Drawn::bars("Visitors", DESKTOP).texture(Texture::Fading),
        Drawn::line("Orders", MOBILE).dots(Dots::Rings),
    ];
    chart(series).curve(Curve::Monotone).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

## Examples

### Glowing

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    curve::Curve, texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn glowing() -> Widget {
    let series = [
        Drawn::bars("Visitors", DESKTOP).texture(Texture::Capped),
        Drawn::line("Orders", MOBILE).glows(),
    ];
    chart(series).curve(Curve::Smooth).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Marching dashes

The dashes run along the line, for what is live.

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn, Stroking},
    curve::Curve,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn marching() -> Widget {
    let series = [
        Drawn::area("Visitors", DESKTOP).stroking(Stroking::Marching),
        Drawn::area("Orders", MOBILE).stroking(Stroking::Marching),
    ];
    chart(series).curve(Curve::Monotone).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Ping

A wave on the last value.

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Dots, Drawn},
    curve::Curve, texture::Backdrop,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn ping() -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Ping);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(Backdrop::Dots)
        .into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Two colours

```rust
use crate::ui::{
    evilcharts::{
        composed_chart::{ComposedChart, Drawn},
        curve::Curve,
    },
    theme::hex,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn two_colors() -> Widget {
    let line = Drawn::area("Visitors", DESKTOP)
        .colors(hex(0x6a_4c_e2), hex(0xf4_72_30))
        .glows();
    chart([line]).curve(Curve::Smooth).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Hatched

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn hatched() -> Widget {
    textured(Texture::Hatched)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn textured(texture: Texture) -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP).texture(texture),
        Drawn::bars("Mobile", MOBILE).texture(texture),
    ];
    chart(series).into()
}
```

### Two tones

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn duotone() -> Widget {
    textured(Texture::Duotone)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn textured(texture: Texture) -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP).texture(texture),
        Drawn::bars("Mobile", MOBILE).texture(texture),
    ];
    chart(series).into()
}
```

### Capped

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn capped() -> Widget {
    textured(Texture::Capped)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn textured(texture: Texture) -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP).texture(texture),
        Drawn::bars("Mobile", MOBILE).texture(texture),
    ];
    chart(series).into()
}
```

### Blocks

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn blocks() -> Widget {
    textured(Texture::Blocks)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn textured(texture: Texture) -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP).texture(texture),
        Drawn::bars("Mobile", MOBILE).texture(texture),
    ];
    chart(series).into()
}
```

### Dotted area

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    curve::Curve, texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn dotted_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Dotted);
    chart([area]).curve(Curve::Monotone).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Lined area

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    curve::Curve, texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn lined_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Lines);
    chart([area]).curve(Curve::Step).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Hatched area

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn hatched_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Hatched);
    chart([area]).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Shares

How much of each month every series has.

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn, Stacking},
    texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn shares() -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP),
        Drawn::bars("Mobile", MOBILE).texture(Texture::Hatched),
    ];
    chart(series).stacking(Stacking::Shares).into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Shares as areas

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn, Stacking},
    curve::Curve, texture::Texture,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn share_areas() -> Widget {
    let series = [
        Drawn::area("Desktop", DESKTOP).texture(Texture::Solid),
        Drawn::area("Mobile", MOBILE).texture(Texture::Solid),
    ];
    chart(series)
        .stacking(Stacking::Shares)
        .curve(Curve::Monotone)
        .into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Best month

Only the highest one has its full colour, until you point at another.

```rust
use crate::ui::evilcharts::composed_chart::{ComposedChart, Drawn, Emphasis, Stacking};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn best_month() -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP),
        Drawn::bars("Mobile", MOBILE),
    ];
    chart(series)
        .stacking(Stacking::Stacked)
        .emphasis(Emphasis::Highest)
        .into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Reveal

What is right of the pointer fades.

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Drawn, Emphasis},
    curve::Curve,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn reveal() -> Widget {
    let series = [
        Drawn::area("Desktop", DESKTOP),
        Drawn::area("Mobile", MOBILE),
    ];
    chart(series)
        .curve(Curve::Monotone)
        .emphasis(Emphasis::UpToHovered)
        .into()
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}
```

### Crosses behind

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Dots, Drawn},
    curve::Curve, texture::Backdrop,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn crosses_behind() -> Widget {
    backed(Backdrop::Crosses)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn backed(backdrop: Backdrop) -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Filled);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(backdrop)
        .into()
}
```

### Plusses behind

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Dots, Drawn},
    curve::Curve, texture::Backdrop,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn plusses_behind() -> Widget {
    backed(Backdrop::Plusses)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn backed(backdrop: Backdrop) -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Filled);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(backdrop)
        .into()
}
```

### Squares behind

```rust
use crate::ui::evilcharts::{
    composed_chart::{ComposedChart, Dots, Drawn},
    curve::Curve, texture::Backdrop,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];

pub fn squares_behind() -> Widget {
    backed(Backdrop::Squares)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn backed(backdrop: Backdrop) -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Filled);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(backdrop)
        .into()
}
```

## ui/evilcharts/composed_chart.rs

```rust
//! Bars, lines and areas together, with textures, glows and moving dashes.

use super::{
    super::{
        drawing::{dashes, fade, filling, stroke},
        motion::{Looping, glide},
        theme::Theme,
    },
    chart::{Scale, Series, color, description, float, legend, number},
    curve::{Curve, follow, sampled, trace},
    frame::{BAR, Detail, Frame, GAP, grid},
    texture::{Backdrop, Texture, backdrop, fill},
};
use incular::{
    config::StackFit,
    painting::{CornerRadii, GradientStop, GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
    widgets::ImageFiltered,
};
use std::{rc::Rc, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mark {
    Bars,
    Line,
    Area,
}

/// The line of a line or an area.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Stroking {
    #[default]
    Solid,
    Dashed,
    /// Dashes that run along the line.
    Marching,
    /// No line, only the area.
    Hidden,
}

/// The dots on the values of a line or an area.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Dots {
    /// Only under the pointer.
    #[default]
    Hovered,
    Filled,
    /// Rings around the background.
    Rings,
    /// With a wave on the last value, for one that is live.
    Ping,
}

/// One named row of numbers and how to draw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    values: Series,
    mark: Mark,
    colors: Option<[Color; 2]>,
    texture: Texture,
    stroking: Stroking,
    dots: Dots,
    glows: bool,
}

impl Drawn {
    fn with(mark: Mark, name: String, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            values: Series::new(name, values),
            mark,
            colors: None,
            texture: if mark == Mark::Area {
                Texture::Fading
            } else {
                Texture::Solid
            },
            stroking: Stroking::default(),
            dots: Dots::default(),
            glows: false,
        }
    }

    #[must_use]
    pub fn bars(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Bars, name.into(), values)
    }

    #[must_use]
    pub fn line(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Line, name.into(), values)
    }

    #[must_use]
    pub fn area(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Area, name.into(), values)
    }

    /// A colour of its own, in place of the one for its place in the chart.
    #[must_use]
    pub const fn color(self, color: Color) -> Self {
        self.colors(color, color)
    }

    /// Goes from one colour at the left to another at the right.
    #[must_use]
    pub const fn colors(mut self, left: Color, right: Color) -> Self {
        self.colors = Some([left, right]);
        self
    }

    /// Fills bars and areas. Bars are solid and areas fade otherwise.
    #[must_use]
    pub const fn texture(mut self, texture: Texture) -> Self {
        self.texture = texture;
        self
    }

    #[must_use]
    pub const fn stroking(mut self, stroking: Stroking) -> Self {
        self.stroking = stroking;
        self
    }

    #[must_use]
    pub const fn dots(mut self, dots: Dots) -> Self {
        self.dots = dots;
        self
    }

    /// Puts a soft light behind it.
    #[must_use]
    pub const fn glows(mut self) -> Self {
        self.glows = true;
        self
    }

    fn ends(&self, theme: &Theme, index: usize) -> [Color; 2] {
        self.colors.unwrap_or_else(|| [color(theme, index); 2])
    }
}

/// Whether bars and areas are on top of each other.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Stacking {
    #[default]
    Apart,
    /// For the parts of a whole. Values below 0 count as 0.
    Stacked,
    /// Each category is as high as the others, and the axis is in percent.
    Shares,
}

/// Which categories stand out, by fading the others.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Emphasis {
    #[default]
    None,
    /// The one with the highest sum, or the one under the pointer.
    Highest,
    /// The one under the pointer.
    Hovered,
    /// Everything up to the pointer.
    UpToHovered,
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct ComposedChart {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Drawn]>,
    look: Look,
}

/// What is the same for all series.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Look {
    curve: Curve,
    stacking: Stacking,
    emphasis: Emphasis,
    backdrop: Backdrop,
}

impl ComposedChart {
    /// `label` says what the chart shows, for assistive technology. Give the
    /// chart a visible title too.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Drawn>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            look: Look::default(),
        }
    }

    #[must_use]
    pub const fn curve(mut self, curve: Curve) -> Self {
        self.look.curve = curve;
        self
    }

    #[must_use]
    pub const fn stacking(mut self, stacking: Stacking) -> Self {
        self.look.stacking = stacking;
        self
    }

    #[must_use]
    pub const fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.look.emphasis = emphasis;
        self
    }

    #[must_use]
    pub const fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.look.backdrop = backdrop;
        self
    }

    /// The sum of what is stacked at each place.
    fn sums(&self) -> Vec<f32> {
        let stacked = || self.series.iter().filter(|drawn| drawn.mark != Mark::Line);
        (0..self.categories.len())
            .map(|place| stacked().map(|drawn| drawn.values.at(place).max(0.0)).sum())
            .collect()
    }

    /// Each series, from where to where at each place.
    fn shapes(&self, theme: &Theme) -> Vec<Shape> {
        let count = self.categories.len();
        let whole = self.sums();
        let mut sums = [vec![0.0_f32; count], vec![0.0_f32; count]];
        let series = self.series.iter().enumerate();
        series
            .map(|(index, drawn)| {
                let pile = match drawn.mark {
                    Mark::Bars => Some(&mut sums[0]),
                    Mark::Area => Some(&mut sums[1]),
                    Mark::Line => None,
                };
                let mut pile = pile.filter(|_| self.look.stacking != Stacking::Apart);
                let span = |place| {
                    let value = drawn.values.at(place);
                    let pile = pile.as_mut().and_then(|pile| pile.get_mut(place));
                    let Some(sum) = pile else {
                        return [0.0, value];
                    };
                    let scale = match self.look.stacking {
                        Stacking::Shares if whole[place] > 0.0 => 100.0 / whole[place],
                        _ => 1.0,
                    };
                    let from = *sum;
                    *sum = value.max(0.0).mul_add(scale, from);
                    [from, *sum]
                };
                let spans = (0..count).map(span).collect();
                Shape {
                    mark: drawn.mark,
                    colors: drawn.ends(theme, index),
                    texture: drawn.texture,
                    stroking: drawn.stroking,
                    dots: drawn.dots,
                    glows: drawn.glows,
                    spans,
                }
            })
            .collect()
    }

    fn build(&self, theme: Theme) -> Frame {
        let shapes: Rc<[Shape]> = self.shapes(&theme).into();
        let scale = if self.look.stacking == Stacking::Shares {
            Scale {
                low: 0.0,
                high: 100.0,
                step: 25.0,
            }
        } else {
            let spans = shapes.iter().flat_map(|shape| shape.spans.iter());
            Scale::around(spans.flatten().copied())
        };
        let highest = {
            let sums = self.sums().into_iter().enumerate();
            let best = sums.max_by(|(_, one), (_, other)| one.total_cmp(other));
            best.map(|(place, _)| place)
        };
        let values: Vec<Series> = self.series.iter().map(|one| one.values.clone()).collect();
        // One series is named by the title of the chart.
        let own = self.series.iter().all(|one| one.colors.is_none());
        let legend = (self.series.len() > 1).then(|| {
            if own {
                legend(&theme, values.iter().map(|one| (one.name.clone(), None)))
            } else {
                self.legend(&theme)
            }
        });
        let live = self
            .series
            .iter()
            .any(|drawn| drawn.stroking == Stroking::Marching || drawn.dots == Dots::Ping);
        let (count, look) = (self.categories.len(), self.look);
        let (details, sums) = (self.clone(), self.sums());
        Frame {
            label: self.label.clone(),
            spoken: description(&self.categories, &values),
            categories: self.categories.clone(),
            scale,
            legend,
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    shapes: shapes.clone(),
                    count,
                    scale,
                    look,
                    hovered,
                    highest,
                    grown: 1.0,
                    phase: 0.0,
                    only_light: false,
                    theme,
                };
                moving(scene, live)
            }),
            details: Rc::new(move |place| {
                let series = details.series.iter().enumerate();
                let details = series.map(|(index, drawn)| {
                    let value = drawn.values.at(place);
                    let mut text = number(value);
                    if details.look.stacking == Stacking::Shares
                        && drawn.mark != Mark::Line
                        && sums[place] > 0.0
                    {
                        let share = (value.max(0.0) / sums[place] * 100.0).round();
                        text = format!("{text} ({share}%)");
                    }
                    Detail {
                        color: Some(drawn.ends(&theme, index)[0]),
                        name: drawn.values.name.clone(),
                        value: text,
                    }
                });
                details.collect()
            }),
        }
    }

    fn legend(&self, theme: &Theme) -> Widget {
        let entries = self.series.iter().enumerate().map(|(index, drawn)| {
            let name = Text::new(drawn.values.name.clone());
            Row::new([
                super::chart::swatch(drawn.ends(theme, index)[0]),
                name.style(Theme::small(theme.muted_foreground)).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
        });
        Wrap::new(entries).spacing(16.0).run_spacing(4.0).into()
    }
}

impl From<ComposedChart> for Widget {
    fn from(value: ComposedChart) -> Self {
        Builder::new(move |context| value.build(Theme::of(context)).into()).into()
    }
}

/// Grows the marks at first, and keeps moving what is `live`.
fn moving(scene: Scene, live: bool) -> Widget {
    glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
        let scene = Scene {
            grown,
            ..scene.clone()
        };
        if live {
            Looping::new(Duration::from_millis(1600), move |phase| {
                layers(Scene {
                    phase,
                    ..scene.clone()
                })
            })
            .into()
        } else {
            layers(scene)
        }
    })
}

fn layers(scene: Scene) -> Widget {
    if !scene.shapes.iter().any(|shape| shape.glows) {
        return filling(scene, draw);
    }
    let light = Scene {
        only_light: true,
        ..scene.clone()
    };
    let light = Opacity::new(0.7, ImageFiltered::blur(7.0, filling(light, draw)));
    Stack::new([Widget::from(light), filling(scene, draw)])
        .fit(StackFit::Expand)
        .into()
}

#[derive(Debug, PartialEq)]
struct Shape {
    mark: Mark,
    colors: [Color; 2],
    texture: Texture,
    stroking: Stroking,
    dots: Dots,
    glows: bool,
    /// Where each value starts and ends.
    spans: Vec<[f32; 2]>,
}

impl Shape {
    /// The colour at `share` of the way from the left to the right.
    fn at(&self, share: f32) -> Color {
        self.colors[0].lerp_unclamped(self.colors[1], share.clamp(0.0, 1.0))
    }

    /// Paints with its colours from the left to the right, at `opacity`.
    fn brush(&self, width: f32, opacity: f32) -> LinearGradient {
        let stops = [0.0, 1.0].into_iter().zip(self.colors);
        let stops = stops.map(|(offset, color)| GradientStop {
            offset,
            color: fade(color, opacity),
        });
        let stops = GradientStops::new(stops.collect());
        LinearGradient::new(Offset::ZERO, Offset::new(width, 0.0), stops)
    }
}

#[derive(Clone, PartialEq)]
struct Scene {
    shapes: Rc<[Shape]>,
    count: usize,
    scale: Scale,
    look: Look,
    hovered: Option<usize>,
    highest: Option<usize>,
    /// How far the marks have grown, from 0 to 1.
    grown: f32,
    /// Of what moves on and on.
    phase: f32,
    /// Draws only what glows, to be blurred.
    only_light: bool,
    theme: Theme,
}

impl Scene {
    fn band(&self, size: Size) -> f32 {
        size.width / float(self.count.max(1))
    }

    fn y(&self, value: f32, size: Size) -> f32 {
        (1.0 - self.scale.share(value * self.grown)) * size.height
    }

    /// How strong the bars of a category are.
    fn strength(&self, index: usize) -> f32 {
        let faded = match self.look.emphasis {
            Emphasis::None => false,
            Emphasis::Highest => self.hovered.or(self.highest) != Some(index),
            Emphasis::Hovered => self.hovered.is_some_and(|at| at != index),
            Emphasis::UpToHovered => self.hovered.is_some_and(|at| at < index),
        };
        if faded { 0.25 } else { 1.0 }
    }

    /// One of the two edges of a shape.
    fn points(&self, shape: &Shape, edge: usize, size: Size) -> Vec<Offset> {
        let band = self.band(size);
        let spans = shape.spans.iter().enumerate();
        spans
            .map(|(index, span)| Offset::new((float(index) + 0.5) * band, self.y(span[edge], size)))
            .collect()
    }

    fn shown(&self, mark: impl Fn(Mark) -> bool) -> Vec<&Shape> {
        let shapes = self.shapes.iter();
        shapes
            .filter(|shape| mark(shape.mark) && (shape.glows || !self.only_light))
            .collect()
    }
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    if !scene.only_light {
        behind(scene, canvas, size);
    }
    bars(scene, canvas, size);
    let reveals = scene.look.emphasis == Emphasis::UpToHovered;
    let Some(index) = scene.hovered.filter(|_| reveals) else {
        lines(scene, canvas, size);
        return;
    };
    // What is right of the pointer is there again, but faint.
    let split = (float(index) + 0.5) * scene.band(size);
    for (left, right, opacity) in [(0.0, split, 1.0), (split, size.width, 0.2)] {
        let part =
            Rect::from_origin_size(Offset::new(left, 0.0), Size::new(right - left, size.height));
        canvas.save();
        canvas.clip_rect(part, incular::rendering::ClipOp::Intersect, true);
        canvas.save_opacity_layer(None, opacity);
        lines(scene, canvas, size);
        canvas.restore();
        canvas.restore();
    }
}

/// The backdrop and the mark of the category under the pointer.
fn behind(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    if scene.look.backdrop == Backdrop::Rules {
        grid(canvas, size, scene.scale, scene.theme.border);
    } else {
        backdrop(canvas, size, scene.theme.border, scene.look.backdrop);
    }
    let Some(index) = scene.hovered else { return };
    let x = float(index) * band;
    if scene.shapes.iter().any(|shape| shape.mark == Mark::Bars) {
        if scene.look.emphasis == Emphasis::None {
            let wash = Rect::from_origin_size(Offset::new(x, 0.0), Size::new(band, size.height));
            canvas.draw_rect(wash, &Paint::new().color(fade(scene.theme.accent, 0.7)));
        }
    } else {
        let from = Offset::new(x + band / 2.0, 0.0);
        let line = stroke(scene.theme.input, 1.0);
        canvas.draw_line(from, Offset::new(from.x, size.height), &line);
    }
}

fn bars(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let bars = scene.shown(|mark| mark == Mark::Bars);
    let every = scene.shapes.iter().filter(|shape| shape.mark == Mark::Bars);
    let every: Vec<&Shape> = every.collect();
    let stacked = scene.look.stacking != Stacking::Apart;
    let band = scene.band(size);
    let across = if stacked {
        1.0
    } else {
        float(every.len().max(1))
    };
    let most = if across > 1.0 { BAR } else { 2.0 * BAR };
    let width = (band * 0.72 / across - GAP).clamp(1.0, most);
    let first = across.mul_add(-(width + GAP), band + GAP) / 2.0;
    for shape in bars {
        let place = every.iter().position(|one| std::ptr::eq(*one, shape));
        let place = if stacked {
            0.0
        } else {
            float(place.unwrap_or_default())
        };
        for (index, [from, to]) in shape.spans.iter().copied().enumerate() {
            let gap = if from > 0.0 { GAP } else { 0.0 };
            let (base, end) = (scene.y(from, size) - gap, scene.y(to, size));
            let (top, bottom) = (base.min(end), base.max(end));
            if bottom - top < 0.5 || (stacked && end >= base) {
                continue;
            }
            let x = float(index).mul_add(band, place.mul_add(width + GAP, first));
            let area = Rect::from_origin_size(Offset::new(x, top), Size::new(width, bottom - top));
            let corner = 4.0_f32.min(width / 2.0).min(bottom - top);
            let above = every
                .iter()
                .skip_while(|one| !std::ptr::eq(**one, shape))
                .skip(1);
            let covered = stacked
                && above.into_iter().any(|one| {
                    let span = one.spans.get(index);
                    span.is_some_and(|[from, to]| to > from)
                });
            let (up, down) = match (covered, end <= base) {
                (true, _) => (0.0, 0.0),
                (false, true) => (corner, 0.0),
                (false, false) => (0.0, corner),
            };
            let mut outline = Path::builder();
            outline.rounded_rect(
                area,
                CornerRadii {
                    top_left: up,
                    top_right: up,
                    bottom_left: down,
                    bottom_right: down,
                },
            );
            let share = float(index) / float(scene.count.saturating_sub(1).max(1));
            let color = fade(shape.at(share), scene.strength(index));
            fill(canvas, outline.build(), area, color, shape.texture);
        }
    }
}

fn lines(scene: &Scene, canvas: &mut Canvas, size: Size) {
    if !scene.only_light {
        for shape in scene.shown(|mark| mark == Mark::Area) {
            area(scene, shape, canvas, size);
        }
    }
    for shape in scene.shown(|mark| mark != Mark::Bars) {
        line(scene, shape, canvas, size);
    }
}

fn area(scene: &Scene, shape: &Shape, canvas: &mut Canvas, size: Size) {
    let upper = scene.points(shape, 1, size);
    let mut lower = scene.points(shape, 0, size);
    lower.reverse();
    let (Some(start), Some(end)) = (upper.first(), upper.last()) else {
        return;
    };
    let top = upper
        .iter()
        .map(|point| point.y)
        .fold(f32::INFINITY, f32::min);
    let bottom = lower.iter().map(|point| point.y).fold(top, f32::max);
    let mut outline = trace(&upper, scene.look.curve);
    if let Some(first) = lower.first() {
        outline.line_to(*first);
    }
    follow(&mut outline, &lower, scene.look.curve);
    outline.close();
    let reach = Rect::from_origin_size(
        Offset::new(start.x, top),
        Size::new(end.x - start.x, bottom - top),
    );
    let color = fade(shape.at(0.5), 0.45);
    fill(canvas, outline.build(), reach, color, shape.texture);
}

fn line(scene: &Scene, shape: &Shape, canvas: &mut Canvas, size: Size) {
    const ON: f32 = 5.0;
    const OFF: f32 = 6.0;
    let points = scene.points(shape, 1, size);
    let paint = stroke(shape.colors[0], 2.0).brush(shape.brush(size.width, 1.0));
    match shape.stroking {
        Stroking::Hidden => {}
        Stroking::Solid => {
            let path = trace(&points, scene.look.curve).build();
            canvas.draw_path(Arc::new(path), &paint, FillRule::NonZero);
        }
        Stroking::Dashed | Stroking::Marching => {
            let mut points = sampled(&points, scene.look.curve);
            if let Some(first) = points.first().copied() {
                // Starts early, so that dashes come in from the left.
                let early = (1.0 - scene.phase) * (ON + OFF);
                points.insert(0, Offset::new(first.x - early, first.y));
            }
            let start = points.get(1).map_or(0.0, |point| point.x);
            for [from, to] in dashes(&points, ON, OFF) {
                if to.x > start {
                    let from = Offset::new(from.x.max(start), from.y);
                    canvas.draw_line(from, to, &paint);
                }
            }
        }
    }
    if scene.only_light {
        return;
    }
    let last = points.len().saturating_sub(1);
    for (index, point) in points.iter().enumerate() {
        let color = shape.at(point.x / size.width.max(1.0));
        let hovered = scene.hovered == Some(index);
        let fills = Paint::new().color(color);
        let back = Paint::new().color(scene.theme.background);
        match shape.dots {
            Dots::Rings => {
                canvas.draw_circle(*point, 4.5, &fills);
                canvas.draw_circle(*point, if hovered { 1.5 } else { 2.5 }, &back);
            }
            Dots::Ping if index == last => {
                let wave = Paint::new().color(fade(color, (1.0 - scene.phase) * 0.5));
                canvas.draw_circle(*point, scene.phase.mul_add(10.0, 4.0), &wave);
                canvas.draw_circle(*point, 4.0, &fills);
            }
            Dots::Filled => {
                canvas.draw_circle(*point, 5.0, &back);
                canvas.draw_circle(*point, if hovered { 4.5 } else { 3.5 }, &fills);
            }
            Dots::Hovered | Dots::Ping if hovered => {
                canvas.draw_circle(*point, 6.0, &back);
                canvas.draw_circle(*point, 4.0, &fills);
            }
            Dots::Hovered | Dots::Ping => {}
        }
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
