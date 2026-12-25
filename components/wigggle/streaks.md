# Streaks

For how many days in a row habits were kept.

```sh
cargo incular add wigggle/streaks
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::streaks::Streaks;
use incular::prelude::*;

pub fn preview() -> Widget {
    Streaks::new("Streaks", [("Wake up early", 13), ("Go for a run", 6)]).into()
}
```

## ui/wigggle/streaks.rs

```rust
//! For how many days in a row habits were kept.

use super::{
    super::theme::Theme,
    tile::{Shape, digits, header, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Two habits fit.
#[derive(Clone, Debug)]
pub struct Streaks {
    title: String,
    habits: Rc<[(String, u32)]>,
}

impl Streaks {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        habits: impl IntoIterator<Item = (impl Into<String>, u32)>,
    ) -> Self {
        Self {
            title: title.into(),
            habits: habits
                .into_iter()
                .map(|(name, days)| (name.into(), days))
                .collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self
            .habits
            .iter()
            .map(|(name, days)| habit(theme, name, *days));
        let list = Column::new(rows)
            .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Semantics::new(list)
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

fn habit(theme: &Theme, name: &str, days: u32) -> Widget {
    let unit = if days == 1 { "day" } else { "days" };
    let count = Column::new([
        Text::new(days.to_string()).style(digits(theme.card_foreground, 18.0)),
        Text::new(unit).style(Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min);
    let row = Row::new([
        Widget::from(Expanded::new(
            Text::new(name)
                .style(Theme::text(theme.card_foreground))
                .max_lines(Some(2))
                .overflow(TextOverflow::Ellipsis),
        )),
        count.into(),
    ])
    .spacing(8.0);
    let card = Container::new()
        .padding(EdgeInsets::symmetric(10.0, 6.0))
        .decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(row);
    Semantics::new(ExcludeSemantics::new(card))
        .role(SemanticRole::ListItem)
        .label(format!("{name}: {days} {unit}"))
        .into()
}

impl From<Streaks> for Widget {
    fn from(value: Streaks) -> Self {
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
