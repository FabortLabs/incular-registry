# Leaderboard

The best players and their scores.

```sh
cargo incular add eightbit/leaderboard
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::leaderboard::{Leaderboard, Score};
use incular::prelude::*;

pub fn preview() -> Widget {
    Leaderboard::new(
        "High scores",
        [
            Score::new("grog", 31_950),
            Score::new("pixelpaula", 42_100),
            Score::new("you", 18_420).own(),
            Score::new("moth_lamp", 27_300),
            Score::new("oldtimer", 9_870),
        ],
    )
    .into()
}
```

## ui/eightbit/leaderboard.rs

```rust
//! The best players and their scores.

use super::{
    super::theme::{Theme, hex, mix},
    pixel::{frame, sprite, words},
};
use incular::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub player: String,
    pub points: u32,
    /// Whether it is the one who looks at it.
    pub own: bool,
}

impl Score {
    #[must_use]
    pub fn new(player: impl Into<String>, points: u32) -> Self {
        Self {
            player: player.into(),
            points,
            own: false,
        }
    }

    #[must_use]
    pub const fn own(mut self) -> Self {
        self.own = true;
        self
    }
}

/// It puts the best first.
#[derive(Clone, Debug)]
pub struct Leaderboard {
    title: String,
    scores: Vec<Score>,
}

const CROWN: [&str; 6] = [
    "0...0...0",
    "0..000..0",
    "00.000.00",
    "000000000",
    "000000000",
    "111111111",
];

/// A number with a space between its thousands.
fn written(points: u32) -> String {
    let digits = points.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(' ');
        }
        text.push(digit);
    }
    text
}

impl Leaderboard {
    #[must_use]
    pub fn new(title: impl Into<String>, scores: impl IntoIterator<Item = Score>) -> Self {
        let mut scores: Vec<Score> = scores.into_iter().collect();
        scores.sort_by_key(|score| std::cmp::Reverse(score.points));
        Self {
            title: title.into(),
            scores,
        }
    }

    fn row(place: usize, score: &Score, theme: &Theme) -> Widget {
        let medals = [hex(0x00ca_8a04), hex(0x0071_717a), hex(0x00b4_5309)];
        let color = theme.card_foreground;
        let medal = medals.get(place).copied().unwrap_or(theme.muted_foreground);
        let number = words(format!("{}.", place + 1), medal, 13.0);
        let mut name = vec![Widget::from(Flexible::new(
            words(score.player.clone(), color, 13.0).max_lines(Some(1)),
        ))];
        if place == 0 {
            let gold = [hex(0x00fa_cc15), hex(0x00ca_8a04)];
            name.push(sprite(&CROWN, &gold, Size::new(18.0, 12.0)));
        }
        let row = Row::new([
            Widget::from(SizedBox::new().width(30.0).child(number)),
            Expanded::new(Row::new(name).spacing(8.0)).into(),
            words(written(score.points), color, 13.0).into(),
        ]);
        let fill = if score.own {
            mix(theme.card, theme.foreground, 14)
        } else {
            Color::TRANSPARENT
        };
        let row = Container::new()
            .padding(EdgeInsets::symmetric(8.0, 5.0))
            .color(fill)
            .child(row);
        let you = if score.own { ", you" } else { "" };
        let said = format!(
            "{}. {}{you}, {} points",
            place + 1,
            score.player,
            score.points
        );
        Semantics::new(row)
            .role(SemanticRole::ListItem)
            .label(said)
            .exclude_semantics(true)
            .into()
    }
}

impl From<Leaderboard> for Widget {
    fn from(value: Leaderboard) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let title = words(value.title.clone(), theme.card_foreground, 16.0);
            let rows = value.scores.iter().enumerate();
            let rows = rows.map(|(place, score)| Leaderboard::row(place, score, &theme));
            let rows = Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(2.0);
            let rows = Semantics::new(rows)
                .role(SemanticRole::List)
                .label(value.title.clone())
                .explicit_child_nodes(true);
            let all = Column::new([title.align(TextAlign::Center).into(), Self::from(rows)])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0);
            frame(
                Padding::new(EdgeInsets::all(14.0), all),
                theme.card,
                theme.foreground,
            )
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
