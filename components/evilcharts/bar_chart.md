# Bar chart

Bars to compare values, side by side or stacked.

```sh
cargo incular add evilcharts/bar_chart
```

- Works with incular 0.1.6
- Also adds: evilcharts/cartesian, evilcharts/chart

## Usage

```rust
use crate::ui::evilcharts::{bar_chart::BarChart, chart::Series};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    BarChart::new("Visitors per month", months, visitors).into()
}
```

## Examples

### Stacked

On top of one another, to compare the sums.

```rust
use crate::ui::evilcharts::{bar_chart::BarChart, chart::Series};
use incular::prelude::*;

pub fn stacked() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    BarChart::stacked("All visitors per month", months, visitors).into()
}
```

### One series

```rust
use crate::ui::evilcharts::{bar_chart::BarChart, chart::Series};
use incular::prelude::*;

pub fn single() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [Series::new(
        "Visitors",
        [186.0, 305.0, 237.0, 173.0, 209.0, 214.0],
    )];
    BarChart::new("Visitors per month", months, visitors).into()
}
```

## ui/evilcharts/bar_chart.rs

```rust
//! Bars to compare values, side by side or stacked.

use super::{
    cartesian::{Cartesian, Mark},
    chart::Series,
};
use incular::prelude::*;

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct BarChart(Cartesian);

impl BarChart {
    /// `label` says what the chart shows, for assistive technology. Give the
    /// chart a visible title too.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self(Cartesian::new(Mark::Bar, label, categories, series))
    }

    /// Bars on top of each other, for the parts of a whole. Values below 0
    /// count as 0.
    #[must_use]
    pub fn stacked(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self(Cartesian::new(Mark::StackedBar, label, categories, series))
    }
}

impl From<BarChart> for Widget {
    fn from(value: BarChart) -> Self {
        value.0.into()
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
