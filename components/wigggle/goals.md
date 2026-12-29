# Goals

How far some goals of the week are, each with a gauge.

```sh
cargo incular add wigggle/goals
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme, wigggle/hues, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::goals::Goals;
use incular::prelude::*;

pub fn preview() -> Widget {
    Goals::new("This week")
        .goal("Kilometres", 32, 40)
        .goal("Pages", 210, 250)
        .goal("Early nights", 2, 7)
        .into()
}
```

## ui/wigggle/goals.rs

```rust
//! How far some goals of the week are, each with a gauge.

use super::{
    super::{
        drawing::{drawing, square, stroke},
        motion::glide,
        theme::Theme,
    },
    hues::hue,
    tile::{Shape, digits, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::PI, time::Duration};

/// There is room for three.
#[derive(Clone, Debug)]
pub struct Goals {
    title: String,
    goals: Vec<(String, u32, u32)>,
}

impl Goals {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            goals: Vec::new(),
        }
    }

    /// `done` of `aim`, such as 32 of 40 kilometres.
    #[must_use]
    pub fn goal(mut self, name: impl Into<String>, done: u32, aim: u32) -> Self {
        if self.goals.len() < 3 {
            self.goals.push((name.into(), done, aim));
        }
        self
    }

    fn gauge(index: usize, goal: &(String, u32, u32), theme: &Theme) -> Widget {
        let (name, done, aim) = goal;
        let share = super::super::letters::position(usize::try_from(*done).unwrap_or(usize::MAX))
            / super::super::letters::position(usize::try_from(*aim).unwrap_or(usize::MAX)).max(1.0);
        let share = share.min(1.0);
        let colors = [hue(index), theme.muted];
        let arc = glide(0.0, share, Duration::from_millis(900), move |share| {
            drawing(Size::new(88.0, 50.0), Gauge { share, colors }, draw)
        });
        let number = line(&done.to_string(), digits(theme.card_foreground, 20.0));
        let gauge = Stack::new([
            arc,
            Positioned::new(number)
                .left(0.0)
                .right(0.0)
                .bottom(-4.0)
                .into(),
        ])
        .clip_behavior(incular::config::Clip::None);
        let column = Column::new([
            Widget::from(gauge),
            SizedBox::new().height(8.0).into(),
            line(&format!("of {aim}"), Theme::small(theme.muted_foreground)),
            line(name, Theme::small(theme.card_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        Expanded::new(column).into()
    }
}

#[derive(PartialEq)]
struct Gauge {
    share: f32,
    colors: [Color; 2],
}

fn draw(gauge: &Gauge, canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 9.0;
    let middle = Offset::new(size.width / 2.0, size.height - WIDTH / 2.0);
    let oval = square(middle, (size.width - WIDTH) / 2.0);
    for (share, color) in [(1.0, gauge.colors[1]), (gauge.share, gauge.colors[0])] {
        if share > 0.0 {
            canvas.draw_arc(oval, PI, share * PI, false, &stroke(color, WIDTH));
        }
    }
}

impl From<Goals> for Widget {
    fn from(value: Goals) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let goals = value.goals.iter().enumerate();
            let goals = goals.map(|(index, goal)| Goals::gauge(index, goal, &theme));
            let content = Column::new([
                header(&theme, &value.title, None),
                Expanded::new(Center::new(Row::new(goals))).into(),
            ]);
            let said = value.goals.iter();
            let said = said.map(|(name, done, aim)| format!("{name} {done} of {aim}"));
            let said: Vec<String> = said.collect();
            Semantics::new(ExcludeSemantics::new(tile(&theme, Shape::Wide, content)))
                .role(SemanticRole::Image)
                .label(value.title.clone())
                .value(said.join(", "))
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
