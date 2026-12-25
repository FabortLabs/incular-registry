# Gravity letters

Letters that fall, bounce and come to rest, and rise into place again.

```sh
cargo incular add smoothui/gravity_letters
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::gravity_letters::GravityLetters,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |fallen, _| {
            let toggle = fallen.clone();
            let label = if fallen.get() { "Stand up" } else { "Let go" };
            let button = Button::new(label)
                .variant(ButtonVariant::Outline)
                .on_press(move || toggle.update(|fallen| *fallen = !*fallen));
            let letters = GravityLetters::new("Gravity", fallen.clone());
            Column::new([letters.into(), Widget::from(button)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
```

## ui/smoothui/gravity_letters.rs

```rust
//! Letters that fall, bounce and come to rest, and rise into place again.

use super::super::{
    drawing::scatter,
    letters::{letters, places, run, spoken},
    theme::Theme,
};
use incular::{config::Clip, prelude::*, widgets::HitTestBehavior};
use std::time::Duration;

/// `fallen` says whether the letters are down.
#[derive(Clone)]
pub struct GravityLetters {
    text: String,
    size: f32,
    drop: f32,
    fallen: Signal<bool>,
}

/// The seconds that everything takes.
const TIME: f32 = 2.2;
/// How much of its speed a letter keeps when it bounces.
const BOUNCE: f32 = 0.45;

/// How high above the ground something is that falls from `height`, `time`
/// seconds after it was let go, and how many times it bounced.
fn above(height: f32, time: f32) -> (f32, u16) {
    const GRAVITY: f32 = 1600.0;
    let mut left = time - (2.0 * height / GRAVITY).sqrt();
    if left < 0.0 {
        return (GRAVITY.mul_add(-time * time / 2.0, height), 0);
    }
    let mut speed = (2.0 * GRAVITY * height).sqrt();
    for bounce in 1..6 {
        speed *= BOUNCE;
        let air = 2.0 * speed / GRAVITY;
        if left < air {
            return (GRAVITY.mul_add(-left * left / 2.0, speed * left), bounce);
        }
        left -= air;
    }
    (0.0, 6)
}

impl GravityLetters {
    #[must_use]
    pub fn new(text: impl Into<String>, fallen: Signal<bool>) -> Self {
        Self {
            text: text.into(),
            size: 44.0,
            drop: 110.0,
            fallen,
        }
    }

    /// Defaults to 44.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How far the letters fall. Defaults to 110.
    #[must_use]
    pub const fn drop(mut self, drop: f32) -> Self {
        self.drop = drop;
        self
    }

    /// Letter `index` this many seconds into the fall: how far down it is, how
    /// far to the side, and its turn.
    fn at(&self, index: usize, time: f32) -> (f32, f32, f32) {
        let seed = u16::try_from(index).unwrap_or(0);
        let random = |salt: u16| scatter(seed.wrapping_mul(17) ^ salt) - 0.5;
        let own = scatter(seed.wrapping_mul(7).wrapping_add(3))
            .mul_add(-0.35, time)
            .max(0.0);
        let (above, bounces) = above(self.drop, own);
        let done = (own / 1.1).min(1.0);
        let slow = (2.0 - done) * done;
        let kick = if bounces % 2 == 1 && bounces < 6 {
            0.08
        } else {
            0.0
        };
        (
            self.drop - above,
            random(0x35) * self.size * 0.7 * slow,
            random(0x4d).mul_add(1.1 * slow, kick),
        )
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.2;
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let width = places.last().copied().unwrap_or_default();
        let (value, fallen) = (self.clone(), self.fallen.get());
        let goal = if fallen { 1.0 } else { 0.0 };
        // Up again is quicker than down.
        let time = Duration::from_secs_f32(if fallen { TIME } else { 0.5 });
        let drawn = run(goal, time, move |phase| {
            let all = letters.iter().enumerate().map(|(index, letter)| {
                let (down, side, turn) = if fallen {
                    value.at(index, phase * TIME)
                } else {
                    let (down, side, turn) = value.at(index, TIME);
                    let ease = phase * phase;
                    (down * ease, side * ease, turn * ease)
                };
                let letter = Text::new(letter.clone())
                    .style(style.clone())
                    .max_lines(Some(1));
                let letter = Transform::rotation(turn, letter);
                Positioned::new(letter).left(places[index] + side).top(down)
            });
            let all = Stack::new(all).clip_behavior(Clip::None);
            SizedBox::new()
                .width(width)
                .height(height + value.drop)
                .child(all)
                .into()
        });
        let toggle = self.fallen.clone();
        let drawn = GestureDetector::new(drawn)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_tap_up(move |_| toggle.update(|fallen| *fallen = !*fallen));
        spoken(self.text.clone(), drawn)
    }
}

impl From<GravityLetters> for Widget {
    fn from(value: GravityLetters) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
