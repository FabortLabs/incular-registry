# Score

How a game stands.

```sh
cargo incular add wigggle/score
```

- Works with incular 0.1.6
- Also adds: avatar, theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::score::{Score, Team};
use incular::prelude::*;

pub fn preview() -> Widget {
    let teams = [Team::new("River City", 2), Team::new("North End", 1)];
    Score::new("City cup", "78 min", teams).into()
}
```

## ui/wigggle/score.rs

```rust
//! How a game stands.

use super::{
    super::{avatar::initials, theme::Theme},
    tile::{Shape, digits, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone)]
pub struct Team {
    name: String,
    score: u32,
    crest: Option<Widget>,
}

impl Team {
    #[must_use]
    pub fn new(name: impl Into<String>, score: u32) -> Self {
        Self {
            name: name.into(),
            score,
            crest: None,
        }
    }

    /// Shown 32 wide and high. Without one, there are the initials.
    #[must_use]
    pub fn crest(mut self, crest: impl Into<Widget>) -> Self {
        self.crest = Some(crest.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const CREST: f32 = 32.0;
        let crest = self.crest.clone().unwrap_or_else(|| {
            Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(CREST / 2.0)),
                )
                .child(Text::new(initials(&self.name)).style(Theme::small(theme.foreground)))
                .into()
        });
        let crest = SizedBox::new().width(CREST).height(CREST).child(crest);
        Column::new([
            Center::new(crest).height_factor(1.0).into(),
            line(&self.name, Theme::small(theme.muted_foreground)),
            line(&self.score.to_string(), digits(theme.card_foreground, 32.0)),
        ])
        .main_axis_alignment(MainAxisAlignment::End)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0)
        .into()
    }
}

#[derive(Clone)]
pub struct Score {
    title: String,
    note: String,
    teams: [Team; 2],
}

impl Score {
    /// `note` is small, such as the date or the minute.
    #[must_use]
    pub fn new(title: impl Into<String>, note: impl Into<String>, teams: [Team; 2]) -> Self {
        Self {
            title: title.into(),
            note: note.into(),
            teams,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let teams = self.teams.each_ref();
        let columns = teams.map(|team| Expanded::new(team.build(theme)));
        let content = Column::new([
            header(theme, &self.title, Some(&self.note)),
            Expanded::new(
                Row::new(columns)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(8.0),
            )
            .into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let [home, away] = teams;
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Square, content)))
            .role(SemanticRole::Image)
            .label(format!("{}, {}", self.title, self.note))
            .value(format!(
                "{} {}, {} {}",
                home.name, home.score, away.name, away.score
            ))
            .into()
    }
}

impl From<Score> for Widget {
    fn from(value: Score) -> Self {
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
