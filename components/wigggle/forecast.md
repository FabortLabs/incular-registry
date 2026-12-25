# Forecast

The weather of the next days.

```sh
cargo incular add wigggle/forecast
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/sky, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::{
    forecast::{Day, Forecast},
    sky::Sky,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        Day::new("Mon", Sky::Clear, "24°", "14°"),
        Day::new("Tue", Sky::PartlyCloudy, "22°", "13°"),
        Day::new("Wed", Sky::Storm, "19°", "12°"),
        Day::new("Thu", Sky::Rain, "16°", "11°"),
        Day::new("Fri", Sky::Snow, "2°", "−4°"),
    ];
    Forecast::new("Hamburg", days).into()
}
```

## ui/wigggle/forecast.rs

```rust
//! The weather of the next days.

use super::{
    super::theme::Theme,
    sky::Sky,
    tile::{Shape, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Day {
    name: String,
    sky: Sky,
    high: String,
    low: String,
}

impl Day {
    /// The temperatures are shown as given, such as `18°`.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        sky: Sky,
        high: impl Into<String>,
        low: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            sky,
            high: high.into(),
            low: low.into(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let column = Column::new([
            line(&self.name, Theme::small(theme.muted_foreground)),
            Center::new(self.sky.picture(theme, 32.0))
                .height_factor(1.0)
                .into(),
            line(&self.high, Theme::label(theme.card_foreground)),
            line(&self.low, Theme::small(theme.muted_foreground)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(ExcludeSemantics::new(column))
            .role(SemanticRole::ListItem)
            .label(format!(
                "{}: {}, {} to {}",
                self.name,
                self.sky.name(),
                self.low,
                self.high
            ))
            .into()
    }
}

/// Six days fit.
#[derive(Clone, Debug)]
pub struct Forecast {
    place: String,
    days: Rc<[Day]>,
}

impl Forecast {
    #[must_use]
    pub fn new(place: impl Into<String>, days: impl IntoIterator<Item = Day>) -> Self {
        Self {
            place: place.into(),
            days: days.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let days = self.days.iter();
        let days = Row::new(days.map(|day| Expanded::new(day.build(theme))))
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Semantics::new(days)
            .role(SemanticRole::List)
            .label(format!("Weather in {}", self.place))
            .container(true)
            .explicit_child_nodes(true);
        let content = Column::new([
            Widget::from(ExcludeSemantics::new(header(theme, &self.place, None))),
            Expanded::new(list).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }
}

impl From<Forecast> for Widget {
    fn from(value: Forecast) -> Self {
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
