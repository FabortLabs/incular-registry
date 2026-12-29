//! How a game of cricket stands.

use super::{
    super::theme::Theme,
    tile::{Shape, header, tile},
};
use incular::prelude::*;

/// One side of an [`Innings`].
#[derive(Clone, Debug)]
pub struct Batting {
    team: String,
    runs: u16,
    wickets: u8,
    overs: String,
}

impl Batting {
    /// `overs` is such as "30.4".
    #[must_use]
    pub fn new(team: impl Into<String>, runs: u16, wickets: u8, overs: impl Into<String>) -> Self {
        Self {
            team: team.into(),
            runs,
            wickets,
            overs: overs.into(),
        }
    }
}

/// The side that batted first, and the one that chases it.
#[derive(Clone, Debug)]
pub struct Innings {
    game: String,
    sides: [Batting; 2],
    balls: u16,
}

impl Innings {
    /// `balls` is how many the second side still has.
    #[must_use]
    pub fn new(game: impl Into<String>, first: Batting, second: Batting, balls: u16) -> Self {
        Self {
            game: game.into(),
            sides: [first, second],
            balls,
        }
    }

    /// What the second side has to do, or what became of it.
    #[must_use]
    pub fn status(&self) -> String {
        const ALL_OUT: u8 = 10;
        let [first, second] = &self.sides;
        let over = self.balls == 0 || second.wickets >= ALL_OUT;
        if second.runs > first.runs {
            format!("{} won", second.team)
        } else if over && second.runs == first.runs {
            "A tie".to_owned()
        } else if over {
            format!("{} won", first.team)
        } else {
            let needed = first.runs - second.runs + 1;
            format!("{} needs {needed} from {}", second.team, self.balls)
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let sides = self.sides.iter().map(|side| {
            let team = Text::new(side.team.clone()).style(Theme::label(theme.card_foreground));
            let score = format!("{}/{}", side.runs, side.wickets);
            let score = Text::new(score).style(Theme::label(theme.card_foreground));
            let overs = format!("({})", side.overs);
            let overs = Text::new(overs).style(Theme::small(theme.muted_foreground));
            Row::new([
                Expanded::new(team).into(),
                score.into(),
                Widget::from(overs),
            ])
            .spacing(4.0)
        });
        let sides = Column::new(sides)
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        let status = Text::new(self.status()).style(Theme::small(theme.muted_foreground));
        let content = Column::new([header(theme, &self.game, None), sides.into(), status.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Innings> for Widget {
    fn from(value: Innings) -> Self {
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
