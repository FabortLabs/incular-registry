# End screen

What is shown when a game is over, or won.

```sh
cargo incular add eightbit/end_screen
```

- Works with incular 0.1.6
- Also adds: eightbit/button, eightbit/pixel, letters, motion, theme

## Usage

```rust
use crate::ui::eightbit::end_screen::{EndScreen, Outcome};
use incular::prelude::*;

pub fn preview() -> Widget {
    EndScreen::new(Outcome::Lost, || {})
        .stat("Score", "18 420")
        .stat("Best", "31 950")
        .on_leave(|| {})
        .into()
}
```

## Examples

### Won

```rust
use crate::ui::eightbit::end_screen::{EndScreen, Outcome};
use incular::prelude::*;

pub fn won() -> Widget {
    EndScreen::new(Outcome::Won, || {})
        .stat("Time", "04:38")
        .stat("Coins", "96 of 100")
        .into()
}
```

## ui/eightbit/end_screen.rs

```rust
//! What is shown when a game is over, or won.

use super::{
    super::{
        letters::run,
        motion::Looping,
        theme::{Theme, hex},
    },
    button::{Button, ButtonVariant},
    pixel::{frame, sprite, words},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Won,
    Lost,
}

const CUP: [&str; 11] = [
    "00000000000",
    "0.0000000.0",
    "0.0000000.0",
    "0.0000000.0",
    ".000000000.",
    "...00000...",
    "....000....",
    ".....0.....",
    ".....0.....",
    "...11111...",
    "..1111111..",
];

const SKULL: [&str; 11] = [
    "..0000000..",
    ".000000000.",
    "00000000000",
    "00000000000",
    "0...000...0",
    "0...000...0",
    "00000.00000",
    ".0000.0000.",
    "..0000000..",
    "..0.0.0.0..",
    "..0.0.0.0..",
];

#[derive(Clone)]
pub struct EndScreen {
    outcome: Outcome,
    stats: Vec<(String, String)>,
    again: Rc<dyn Fn()>,
    leave: Option<Rc<dyn Fn()>>,
}

impl EndScreen {
    /// `again` is called for another game.
    #[must_use]
    pub fn new(outcome: Outcome, again: impl Fn() + 'static) -> Self {
        Self {
            outcome,
            stats: Vec::new(),
            again: Rc::new(again),
            leave: None,
        }
    }

    /// A line such as the score.
    #[must_use]
    pub fn stat(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.stats.push((name.into(), value.into()));
        self
    }

    /// Adds a button to stop.
    #[must_use]
    pub fn on_leave(mut self, leave: impl Fn() + 'static) -> Self {
        self.leave = Some(Rc::new(leave));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let won = self.outcome == Outcome::Won;
        let size = Size::new(66.0, 66.0);
        let (title, color, picture) = if won {
            let gold = [hex(0x00fa_cc15), hex(0x00ca_8a04)];
            ("Victory!", hex(0x00ca_8a04), sprite(&CUP, &gold, size))
        } else {
            let red = theme.destructive_text();
            ("Game over", red, sprite(&SKULL, &[theme.foreground], size))
        };
        // It drops in, and then goes up and down by whole pixels.
        let picture = Looping::new(Duration::from_millis(1200), move |phase| {
            let up = if phase < 0.5 { 0.0 } else { -4.0 };
            Transform::translation(Offset::new(0.0, up), picture.clone()).into()
        });
        let picture = Widget::from(picture);
        let picture = run(1.0, Duration::from_millis(400), move |phase| {
            let up = ((1.0 - phase) * 8.0).round() * -4.0;
            Transform::translation(Offset::new(0.0, up), picture.clone()).into()
        });
        let title = words(title, color, 26.0).align(TextAlign::Center);
        let mut parts = vec![
            Widget::from(Center::new(picture).height_factor(1.0)),
            Semantics::new(title).header(true).into(),
        ];
        parts.extend(self.stats.iter().map(|(name, value)| {
            let name = words(name.clone(), theme.muted_foreground, 13.0);
            let value = words(value.clone(), theme.card_foreground, 13.0);
            Row::new([Widget::from(Expanded::new(name)), value.into()]).into()
        }));
        let again = self.again.clone();
        let mut buttons = vec![Widget::from(
            Button::new(if won { "Play again" } else { "Try again" }).on_press(move || again()),
        )];
        buttons.extend(self.leave.clone().map(|leave| {
            Button::new("Quit")
                .variant(ButtonVariant::Outline)
                .on_press(move || leave())
                .into()
        }));
        let buttons = Row::new(buttons)
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(10.0);
        parts.push(buttons.into());
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        frame(
            Padding::new(EdgeInsets::all(20.0), all),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<EndScreen> for Widget {
    fn from(value: EndScreen) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
