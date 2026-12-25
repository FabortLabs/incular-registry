# Bell button

A button to follow something, whose bell rings.

```sh
cargo incular add kokonutui/bell_button
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::bell_button::BellButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(false)
}

fn example(follows: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(follows),
        |follows, _| {
            BellButton::new("Notify me", follows.clone())
                .count(128)
                .into()
        },
    )
}
```

## Examples

### Following

```rust
use crate::ui::kokonutui::bell_button::BellButton;
use incular::prelude::*;

pub fn following() -> Widget {
    example(true)
}

fn example(follows: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(follows),
        |follows, _| {
            BellButton::new("Notify me", follows.clone())
                .count(128)
                .into()
        },
    )
}
```

## ui/kokonutui/bell_button.rs

```rust
//! A button to follow something, whose bell rings.

use super::super::{
    drawing::{drawing, square, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{prelude::*, rendering::FillRule};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

#[derive(Clone)]
pub struct BellButton {
    label: String,
    following: Signal<bool>,
    count: Option<u32>,
}

/// How often the bell has rung, for its next swing.
type Rings = Signal<usize>;

impl BellButton {
    /// `label` is what it says before: "Notify me".
    #[must_use]
    pub fn new(label: impl Into<String>, following: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            following,
            count: None,
        }
    }

    /// How many others follow it.
    #[must_use]
    pub const fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    fn build(&self, rings: &Rings, theme: &Theme) -> Widget {
        let on = self.following.get();
        let (fill, color, edge) = if on {
            (theme.muted, theme.foreground, theme.border)
        } else {
            (theme.primary, theme.primary_foreground, theme.primary)
        };
        let word = if on {
            "Following".to_owned()
        } else {
            self.label.clone()
        };
        let count = self.count.map(|count| (count + u32::from(on)).to_string());
        let goal = position(rings.get());
        let bell = glide(goal, goal, Duration::from_millis(1400), move |at: f32| {
            let part = at.fract();
            // It swings less and less.
            let left = 1.0 - part;
            let swing = (part * TAU * 4.0).sin() * left * left * 0.45;
            // The clapper comes a little later.
            let late = ((part - 0.04).max(0.0) * TAU * 4.0).sin() * left * left * 3.0;
            let bell = drawing(Size::new(18.0, 18.0), Bell { color, late, on }, draw);
            Transform::rotation(swing, bell)
                .alignment(Alignment::TOP_CENTER)
                .into()
        });
        let (follow, rings) = (self.following.clone(), rings.clone());
        let label = self.label.clone();
        Pressable::new(label, move |theme, state| {
            let words = Text::new(word.clone()).style(Theme::label(color));
            let count = count.clone().map(|count| {
                let faint = mix(fill, color, 65);
                Widget::from(Text::new(count).style(Theme::small(faint)))
            });
            let parts = [bell.clone(), words.into()].into_iter().chain(count);
            let row = Row::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            let fill = if state.hovered {
                mix(fill, color, 8)
            } else {
                fill
            };
            Container::new()
                .height(38.0)
                .padding(EdgeInsets::symmetric(16.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, edge))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(row)
                .into()
        })
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            follow.set(!on);
            if !on {
                rings.update(|rings| *rings += 1);
            }
        })
        .into()
    }
}

#[derive(PartialEq)]
struct Bell {
    color: Color,
    /// How far the clapper is to the side.
    late: f32,
    on: bool,
}

fn draw(bell: &Bell, canvas: &mut Canvas, _: Size) {
    let mut body = Path::builder();
    body.move_to(Offset::new(3.0, 13.0));
    body.cubic_to(
        Offset::new(5.0, 11.0),
        Offset::new(4.5, 9.0),
        Offset::new(4.5, 7.0),
    );
    body.arc_to(
        square(Offset::new(9.0, 6.5), 4.5),
        TAU / 2.0,
        TAU / 2.0,
        false,
    );
    body.cubic_to(
        Offset::new(13.5, 9.0),
        Offset::new(13.0, 11.0),
        Offset::new(15.0, 13.0),
    );
    body.close();
    let body = Arc::new(body.build());
    let fill = Paint::new().color(bell.color);
    if bell.on {
        canvas.draw_path(body.clone(), &fill, FillRule::NonZero);
    }
    canvas.draw_path(body, &stroke(bell.color, 1.5), FillRule::NonZero);
    canvas.draw_oval(square(Offset::new(9.0 + bell.late, 16.0), 1.4), &fill);
}

impl From<BellButton> for Widget {
    fn from(value: BellButton) -> Self {
        Self::with_mounted_value(
            || Signal::new(0),
            move |rings, context| value.build(rings, &Theme::of(context)),
        )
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
