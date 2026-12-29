# Fixtures

Games to come.

```sh
cargo incular add wigggle/fixtures
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::fixtures::{Fixture, Fixtures};
use incular::prelude::*;

pub fn preview() -> Widget {
    Fixtures::new(
        "Next games",
        [
            Fixture::new("Harbour FC", "Old Mill", "Sat 6", "15:30"),
            Fixture::new("Northside", "Harbour FC", "Wed 10", "20:00"),
            Fixture::new("Harbour FC", "Railway", "Sun 14", "17:00"),
        ],
    )
    .into()
}
```

## ui/wigggle/fixtures.rs

```rust
//! Games to come.

use super::{
    super::theme::Theme,
    tile::{Shape, header, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixture {
    pub teams: [String; 2],
    pub day: String,
    pub time: String,
}

impl Fixture {
    #[must_use]
    pub fn new(
        home: impl Into<String>,
        away: impl Into<String>,
        day: impl Into<String>,
        time: impl Into<String>,
    ) -> Self {
        Self {
            teams: [home.into(), away.into()],
            day: day.into(),
            time: time.into(),
        }
    }

    fn row(&self, theme: &Theme) -> Widget {
        let [home, away] = self.teams.each_ref();
        let team = |name: &String, side: TextAlign| {
            Expanded::new(
                Text::new(name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .align(side)
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            )
        };
        let when = Column::new([
            Text::new(self.time.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(self.day.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let when = SizedBox::new().width(72.0).child(when);
        let row = Row::new([
            Widget::from(team(home, TextAlign::End)),
            when.into(),
            team(away, TextAlign::Start).into(),
        ]);
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::ListItem)
            .label(format!("{home} – {away}, {}, {}", self.day, self.time))
            .into()
    }
}

/// There is room for three.
#[derive(Clone, Debug)]
pub struct Fixtures {
    title: String,
    games: Vec<Fixture>,
}

impl Fixtures {
    #[must_use]
    pub fn new(title: impl Into<String>, games: impl IntoIterator<Item = Fixture>) -> Self {
        Self {
            title: title.into(),
            games: games.into_iter().take(3).collect(),
        }
    }
}

impl From<Fixtures> for Widget {
    fn from(value: Fixtures) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let games = value.games.iter().map(|game| game.row(&theme));
            let all = std::iter::once(header(&theme, &value.title, None)).chain(games);
            let all = Column::new(all)
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            Semantics::new(tile(&theme, Shape::Wide, all))
                .role(SemanticRole::List)
                .label(value.title.clone())
                .explicit_child_nodes(true)
                .into()
        })
        .into()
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
