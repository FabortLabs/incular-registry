# Plucked text

Words on a string that can be plucked.

```sh
cargo incular add kokonutui/plucked_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::kokonutui::plucked_text::PluckedText;
use incular::prelude::*;

pub fn preview() -> Widget {
    PluckedText::new("Pluck the string").into()
}
```

## ui/kokonutui/plucked_text.rs

```rust
//! Words on a string that can be plucked.

use super::super::{
    drawing::{filling, stroke},
    letters::{letters, places, run, spoken},
    theme::Theme,
};
use incular::{config::Clip, prelude::*, rendering::FillRule, widgets::HitTestBehavior};
use std::{cell::Cell, f32::consts::PI, rc::Rc, sync::Arc, time::Duration};

/// Pull the string and let go, or just strum it with the pointer.
#[derive(Clone, Debug)]
pub struct PluckedText {
    text: String,
    size: f32,
}

/// Where the string is, as a triangle or as the sound that it makes.
#[derive(Clone, Copy, PartialEq)]
struct Pull {
    /// Along the string, from 0 to 1.
    at: f32,
    far: f32,
}

impl Pull {
    /// How far the string is out at `x`, from 0 to 1, `time` after it was let
    /// go, in seconds.
    fn at(self, x: f32, time: Option<f32>) -> f32 {
        let at = self.at.clamp(0.05, 0.95);
        let Some(time) = time else {
            // Straight to the finger from both ends.
            return if x < at {
                self.far * x / at
            } else {
                self.far * (1.0 - x) / (1.0 - at)
            };
        };
        // The sum of the standing waves of a plucked string.
        let waves = (1..=12_u8).map(|wave| {
            let n = f32::from(wave);
            let loud = 2.0 / (PI * PI * n * n * at * (1.0 - at)) * (n * PI * at).sin();
            let fading = (-time * n.mul_add(0.7, 1.8)).exp();
            loud * (n * PI * x).sin() * (n * time * 34.0).cos() * fading
        });
        self.far * waves.sum::<f32>()
    }
}

struct Local {
    held: Signal<Option<Pull>>,
    /// The last pull, with how many there were.
    rings: Signal<(u16, Pull)>,
}

impl PluckedText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        const TIME: f32 = 2.4;
        let height = self.size * 1.2;
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let edge = self.size * 0.6;
        let width = edge.mul_add(2.0, places.last().copied().unwrap_or_default());
        let color = theme.muted_foreground;
        let string = height * 1.5;
        let shape = move |pull: Pull, time: Option<f32>| {
            let glyphs = letters.iter().enumerate().map(|(index, letter)| {
                let middle = f32::midpoint(places[index], places[index + 1]) + edge;
                let down = pull.at(middle / width, time);
                let next = pull.at((middle + 4.0) / width, time);
                let letter = Text::new(letter.clone())
                    .style(style.clone())
                    .max_lines(Some(1));
                // It leans with the string that it stands on.
                let letter = Transform::rotation(((next - down) / 4.0).atan(), letter)
                    .alignment(Alignment::BOTTOM_CENTER);
                let letter = IgnorePointer::new(letter);
                Widget::from(
                    Positioned::new(letter)
                        .left(places[index] + edge)
                        .top(standing(string, height) + down),
                )
            });
            let line = filling(
                Line {
                    pull,
                    time,
                    string,
                    color,
                },
                draw,
            );
            let line = Widget::from(Positioned::fill(IgnorePointer::new(line)));
            SizedBox::new()
                .width(width)
                .height(string * 1.5)
                .child(Stack::new(std::iter::once(line).chain(glyphs)).clip_behavior(Clip::None))
        };
        let (count, last) = local.rings.get();
        let drawn: Widget = match local.held.get() {
            Some(pull) => shape(pull, None).into(),
            None => run(
                f32::from(count),
                Duration::from_secs_f32(TIME),
                move |phase| {
                    let part = 1.0 - (f32::from(count) - phase).clamp(0.0, 1.0);
                    shape(last, Some(part * TIME)).into()
                },
            ),
        };
        let (hold, free, cancel) = (local.held.clone(), local.held.clone(), local.held.clone());
        let ring = local.rings.clone();
        let strum = local.rings.clone();
        let (busy, moved) = (local.held.clone(), Rc::new(Cell::new(None::<f32>)));
        let left = moved.clone();
        let pull = move |at: Offset| Pull {
            at: at.x / width,
            far: (at.y - string).clamp(-string * 0.6, string * 0.45),
        };
        let drawn = GestureDetector::new(drawn)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                hold.set(Some(pull(event.local_position)));
            })
            .on_pan_end(move |_| {
                if let Some(pull) = free.get_untracked() {
                    free.set(None);
                    ring.update(|rings| *rings = (rings.0.wrapping_add(1), pull));
                }
            })
            .on_pan_cancel(move || {
                cancel.set(None);
            });
        let drawn = MouseRegion::new(drawn)
            .on_hover(move |event| {
                let at = event.local_position;
                let before = moved.replace(Some(at.y - string));
                // It went across the string.
                let crossed = before.is_some_and(|before| (before < 0.0) != (at.y < string));
                if crossed && busy.get_untracked().is_none() {
                    let far = before.map_or(0.0, |before| -before.signum() * 7.0);
                    let pull = Pull {
                        at: at.x / width,
                        far,
                    };
                    strum.update(|rings| *rings = (rings.0.wrapping_add(1), pull));
                }
            })
            .on_exit(move |_| left.set(None));
        spoken(self.text.clone(), drawn)
    }
}

/// Where the letters are, so that they stand on the string.
fn standing(string: f32, height: f32) -> f32 {
    height.mul_add(-0.8, string)
}

#[derive(PartialEq)]
struct Line {
    pull: Pull,
    time: Option<f32>,
    string: f32,
    color: Color,
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    const PARTS: u8 = 60;
    let mut path = Path::builder();
    for part in 0..=PARTS {
        let x = f32::from(part) / f32::from(PARTS);
        let at = Offset::new(x * size.width, line.string + line.pull.at(x, line.time));
        if part == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    let path = Arc::new(path.build());
    canvas.draw_path(path, &stroke(line.color, 1.5), FillRule::NonZero);
}

impl From<PluckedText> for Widget {
    fn from(value: PluckedText) -> Self {
        let local = || Local {
            held: Signal::new(None),
            rings: Signal::new((0, Pull { at: 0.5, far: 0.0 })),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
