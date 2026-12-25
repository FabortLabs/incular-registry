# Pong

The game of Pong on a board of lights.

```sh
cargo incular add elevenlabs/pong
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/matrix, pressable, theme, timer

## Usage

```rust
use crate::ui::elevenlabs::pong::Pong;
use incular::prelude::*;

pub fn preview() -> Widget {
    Pong.into()
}
```

## ui/elevenlabs/pong.rs

```rust
//! The game of Pong on a board of lights.

use super::{
    super::{button::Button, pressable::focus_ring, theme::Theme, timer::every},
    matrix::{Lights, Matrix},
};
use incular::{gestures::KeyEventResult, prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

const COLUMNS: u16 = 25;
const ROWS: u16 = 13;
/// How many lights high a bat is.
const BAT: f32 = 3.0;
/// How many points win.
const GOAL: u32 = 5;
const TICK: Duration = Duration::from_millis(70);

/// A game that is going on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Game {
    ball: Offset,
    speed: Offset,
    /// The middle of each bat: yours, at the left, and the other one.
    bats: [f32; 2],
    points: [u32; 2],
}

impl Game {
    const fn new() -> Self {
        Self {
            ball: Offset::new(12.0, 6.0),
            speed: Offset::new(-0.6, 0.35),
            bats: [6.0, 6.0],
            points: [0, 0],
        }
    }

    fn over(&self) -> bool {
        self.points.iter().any(|points| *points >= GOAL)
    }

    fn move_bat(&mut self, by: f32) {
        self.bats[0] = kept(self.bats[0] + by);
    }

    fn tick(&mut self) {
        if self.over() {
            return;
        }
        let (right, low) = (f32::from(COLUMNS) - 1.0, f32::from(ROWS) - 1.0);
        self.ball.x += self.speed.x;
        self.ball.y += self.speed.y;
        if self.ball.y < 0.0 || self.ball.y > low {
            self.speed.y = -self.speed.y;
            self.ball.y = self.ball.y.clamp(0.0, low);
        }
        // The other one only sees the ball in its own half, and is slow.
        if self.ball.x > right / 2.0 {
            let away = self.ball.y - self.bats[1];
            self.bats[1] = kept(self.bats[1] + away.clamp(-0.28, 0.28));
        }
        for (side, edge) in [(0, 1.0), (1, right - 1.0)] {
            let toward = if side == 0 {
                self.speed.x < 0.0 && self.ball.x <= edge
            } else {
                self.speed.x > 0.0 && self.ball.x >= edge
            };
            let off = self.ball.y - self.bats[side];
            if toward && off.abs() <= BAT / 2.0 + 0.5 {
                // It goes off at an angle, a little faster.
                let faster = (self.speed.x.abs() * 1.04).min(1.0);
                self.speed.x = if side == 0 { faster } else { -faster };
                self.speed.y = (off * 0.35).clamp(-0.7, 0.7);
                self.ball.x = edge;
            }
        }
        if self.ball.x < 0.0 {
            self.score(1);
        } else if self.ball.x > right {
            self.score(0);
        }
    }

    fn score(&mut self, side: usize) {
        self.points[side] += 1;
        self.ball = Self::new().ball;
        // It goes to the one who lost the point.
        self.speed = Offset::new(if side == 1 { -0.6 } else { 0.6 }, 0.35);
    }

    fn lights(&self) -> Lights {
        let mut lights = Lights::new(COLUMNS, ROWS);
        for y in 0..ROWS {
            let row = f32::from(y);
            if y % 2 == 0 {
                lights.set(COLUMNS / 2, y, 0.2);
            }
            for (bat, x) in self.bats.into_iter().zip([0, COLUMNS - 1]) {
                if (row - bat).abs() <= BAT / 2.0 {
                    lights.set(x, y, 1.0);
                }
            }
            for x in 0..COLUMNS {
                let near = Offset::new(f32::from(x) - self.ball.x, row - self.ball.y);
                if near.x.abs().max(near.y.abs()) < 0.5 {
                    lights.set(x, y, 1.0);
                }
            }
        }
        lights
    }
}

/// Keeps a bat on the board.
fn kept(bat: f32) -> f32 {
    let half = (BAT / 2.0).floor();
    bat.clamp(half, f32::from(ROWS) - 1.0 - half)
}

/// The up and down arrows, or the pointer, move the left bat. It waits until
/// it is started, and while it has no focus.
#[derive(Clone, Debug, Default)]
pub struct Pong;

struct Local {
    game: Signal<Game>,
    running: Signal<bool>,
    focused: Signal<bool>,
    node: FocusNode,
}

impl Pong {
    fn build(local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let game = local.game.get();
        let score = format!("{} to {}", game.points[0], game.points[1]);
        let board = Matrix::new(format!("Pong, {score}"), game.lights()).dot(9.0);
        let pointed = local.game.clone();
        let board = MouseRegion::new(board).on_hover(move |event| {
            let row = (event.local_position.y / 11.0).round();
            pointed.update(|game| game.bats[0] = kept(row));
        });
        let running = local.running.get();
        let say = if game.over() {
            let won = game.points[0] >= GOAL;
            if won { "You won" } else { "You lost" }
        } else if running {
            "Move with the arrows or the pointer"
        } else {
            "First to five"
        };
        let say = Text::new(say).style(Theme::small(theme.muted_foreground));
        let score = Text::new(score).style(Theme::label(theme.foreground));
        let (start, on, node) = (
            local.game.clone(),
            local.running.clone(),
            local.node.clone(),
        );
        let word = if running && !game.over() {
            "Pause"
        } else {
            "Play"
        };
        let button = Button::new(word).on_press(move || {
            if start.get_untracked().over() {
                start.set(Game::new());
                on.set(true);
            } else {
                on.update(|on| *on = !*on);
            }
            node.request_focus();
        });
        let low = Row::new([
            Widget::from(score),
            Expanded::new(Semantics::new(say).live_region(true)).into(),
            button.into(),
        ])
        .spacing(12.0);
        let low = SizedBox::new().width(273.0).child(low);
        let board = Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(board);
        let board = focus_ring(&theme, theme.radius, local.focused.get(), board);
        let (moved, focused) = (local.game.clone(), local.focused.clone());
        let board = Focus::new(board)
            .node(local.node.clone())
            .on_focus_change(move |on| {
                focused.set(on);
            })
            .on_key_event(move |_, event| {
                let by = match event.code {
                    Code::ArrowUp => -1.0,
                    Code::ArrowDown => 1.0,
                    _ => return KeyEventResult::Ignored,
                };
                if event.state.is_down() {
                    moved.update(|game| game.move_bat(by));
                }
                KeyEventResult::Handled
            });
        let parts = Column::new([Widget::from(board), low.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let ticking = local.game.clone();
        every(
            TICK,
            local.running.clone(),
            move || ticking.update(Game::tick),
            parts,
        )
    }
}

impl From<Pong> for Widget {
    fn from(_: Pong) -> Self {
        Self::with_mounted_value_and_deactivate(
            || {
                Rc::new(Local {
                    game: Signal::new(Game::new()),
                    running: Signal::new(false),
                    focused: Signal::new(false),
                    node: FocusNode::new(),
                })
            },
            move |local, context| Pong::build(local, context),
            |_| {},
        )
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
