# World clocks

The time in a few places.

```sh
cargo incular add wigggle/world_clocks
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/tile, wigggle/time

## Usage

```rust
use crate::ui::{now::now, wigggle::{time::Time, world_clocks::{Place, WorldClocks}}};
use incular::prelude::*;

const HOUR: i32 = 3600;

pub fn preview() -> Widget {
    now(|now| {
        // How far their clocks are from UTC.
        let places = [("Tokyo", 9), ("Nairobi", 3), ("Lima", -5)].map(|(name, hours)| {
            let offset = hours * HOUR;
            let time = Time::from_seconds(now.unix() + i64::from(offset));
            let difference = f64::from(offset - now.offset()) / f64::from(HOUR);
            Place::new(name, time, format!("{difference:+} h"))
        });
        WorldClocks::new("World", places).into()
    })
}
```

## ui/wigggle/world_clocks.rs

```rust
//! The time in a few places.

use super::{
    super::theme::Theme,
    tile::{Shape, digits, header, tile},
    time::Time,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Place {
    name: String,
    time: Time,
    difference: String,
}

impl Place {
    /// `difference` compares it to the time here, such as `+3 h`.
    #[must_use]
    pub fn new(name: impl Into<String>, time: Time, difference: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            time,
            difference: difference.into(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let names = Column::new([
            Text::new(self.name.clone())
                .style(Theme::small(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
            Text::new(self.difference.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let time = self.time.hours_24();
        let row = Row::new([
            Widget::from(Expanded::new(names)),
            Text::new(time.clone())
                .style(digits(theme.card_foreground, 18.0))
                .into(),
        ])
        .spacing(8.0);
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::ListItem)
            .label(format!("{}, {time}, {}", self.name, self.difference))
            .into()
    }
}

/// Three places fit.
#[derive(Clone, Debug)]
pub struct WorldClocks {
    title: String,
    places: Rc<[Place]>,
}

impl WorldClocks {
    #[must_use]
    pub fn new(title: impl Into<String>, places: impl IntoIterator<Item = Place>) -> Self {
        Self {
            title: title.into(),
            places: places.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = Column::new(self.places.iter().map(|place| place.build(theme)))
            .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Semantics::new(rows)
            .role(SemanticRole::List)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true);
        let content = Column::new([
            Widget::from(ExcludeSemantics::new(header(theme, &self.title, None))),
            Expanded::new(list).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<WorldClocks> for Widget {
    fn from(value: WorldClocks) -> Self {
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
