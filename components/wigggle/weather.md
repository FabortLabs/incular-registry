# Weather

The weather in one place.

```sh
cargo incular add wigggle/weather
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/sky, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::{sky::Sky, weather::Weather};
use incular::prelude::*;

pub fn preview() -> Widget {
    Weather::new("Hamburg", Sky::PartlyCloudy, "18°").into()
}
```

## Examples

### Details

```rust
use crate::ui::wigggle::{sky::Sky, weather::Weather};
use incular::prelude::*;

pub fn details() -> Widget {
    let details = [
        ("Wind", "12 km/h"),
        ("Feels like", "17°"),
        ("Rain", "10%"),
        ("Humidity", "62%"),
    ];
    Weather::new("Hamburg", Sky::PartlyCloudy, "18°")
        .details(details)
        .into()
}
```

## ui/wigggle/weather.rs

```rust
//! The weather in one place.

use super::{
    super::theme::Theme,
    sky::Sky,
    tile::{Shape, digits, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Your app looks up the weather. With details, it is a wide tile.
#[derive(Clone, Debug)]
pub struct Weather {
    place: String,
    sky: Sky,
    temperature: String,
    details: Rc<[(String, String)]>,
}

impl Weather {
    /// `temperature` is shown as given, such as `18°`.
    #[must_use]
    pub fn new(place: impl Into<String>, sky: Sky, temperature: impl Into<String>) -> Self {
        Self {
            place: place.into(),
            sky,
            temperature: temperature.into(),
            details: Rc::default(),
        }
    }

    /// Up to four names with values, such as the wind.
    #[must_use]
    pub fn details(
        mut self,
        details: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        self.details = details
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let now = Column::new([
            Center::new(self.sky.picture(theme, 56.0))
                .height_factor(1.0)
                .into(),
            line(&self.temperature, digits(theme.card_foreground, 36.0)),
            line(&self.place, Theme::text(theme.muted_foreground)),
        ])
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0);
        let (shape, content) = if self.details.is_empty() {
            (Shape::Square, now.into())
        } else {
            (Shape::Wide, self.wide(theme, now))
        };
        let details = self.details.iter();
        let spoken = [self.temperature.clone(), self.sky.name().into()]
            .into_iter()
            .chain(details.map(|(name, value)| format!("{name} {value}")));
        Semantics::new(ExcludeSemantics::new(tile(theme, shape, content)))
            .role(SemanticRole::Image)
            .label(format!("Weather in {}", self.place))
            .value(spoken.collect::<Vec<_>>().join(", "))
            .into()
    }

    fn wide(&self, theme: &Theme, now: impl Into<Widget>) -> Widget {
        let rows = self.details.chunks(2).map(|pair| {
            Row::new(pair.iter().map(|(name, value)| {
                Expanded::new(
                    Column::new([
                        line(value, Theme::label(theme.card_foreground)),
                        line(name, Theme::small(theme.muted_foreground)),
                    ])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
                )
            }))
        });
        let rows = Column::new(rows).main_axis_alignment(MainAxisAlignment::SpaceEvenly);
        Row::new([Expanded::new(now), Expanded::new(rows)])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

impl From<Weather> for Widget {
    fn from(value: Weather) -> Self {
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
