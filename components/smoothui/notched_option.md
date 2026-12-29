# Notched option

A choice whose outline bends around its tick.

```sh
cargo incular add smoothui/notched_option
```

- Works with incular 0.1.6
- Also adds: drawing, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::notched_option::NotchedOption;
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = [
        (
            "Dry storage",
            "Under a roof from October to April.",
            "$90",
            true,
        ),
        (
            "New paint",
            "Two coats below the water line.",
            "$240",
            false,
        ),
    ];
    let options = options.map(|(name, about, price, on)| {
        let option = NotchedOption::new(name, about, Signal::new(on)).price(price);
        SizedBox::new().width(280.0).child(option)
    });
    Wrap::new(options).spacing(16.0).run_spacing(16.0).into()
}
```

## ui/smoothui/notched_option.rs

```rust
//! A choice whose outline bends around its tick.

use super::super::{
    drawing::{behind, fade, stroke},
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{
    f32::consts::{PI, SQRT_2},
    time::Duration,
};

/// The size of the tick, and how round the bend around it is.
const TICK: f32 = 32.0;
const ROUND: f32 = TICK / 2.0 + 5.0;
const MIDDLE: f32 = ROUND.mul_add(SQRT_2, 2.0);

/// Whether it is chosen is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct NotchedOption {
    name: String,
    about: String,
    price: String,
    chosen: Signal<bool>,
}

impl NotchedOption {
    #[must_use]
    pub fn new(name: impl Into<String>, about: impl Into<String>, chosen: Signal<bool>) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            price: String::new(),
            chosen,
        }
    }

    /// Shown in its corner.
    #[must_use]
    pub fn price(mut self, price: impl Into<String>) -> Self {
        self.price = price.into();
        self
    }

    fn draw(&self, theme: &Theme, on: f32, hovered: bool) -> Widget {
        let tick = Container::new()
            .width(TICK)
            .height(TICK)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(if on > 0.5 { theme.primary } else { theme.card })
                    .border(Border::new(
                        1.0,
                        if on > 0.5 { theme.primary } else { theme.input },
                    ))
                    .border_radius(BorderRadius::circular(TICK / 2.0)),
            )
            .child(Opacity::new(
                on,
                icon(Glyph::Check, 16.0, theme.primary_foreground),
            ));
        let tick = Transform::scale(on.mul_add(0.15, 0.85), tick);
        let price = Text::new(self.price.clone())
            .style(Theme::label(theme.card_foreground).font_weight(FontWeight::W600));
        let texts = Column::new([
            Text::new(self.name.clone())
                .style(Theme::label(theme.card_foreground).font_weight(FontWeight::W600)),
            Text::new(self.about.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        let texts = Container::new()
            .width(f32::INFINITY)
            .padding(EdgeInsets::only(24.0, 68.0, 24.0, 20.0))
            .child(texts);
        let place = MIDDLE - TICK / 2.0;
        let inside = Stack::new([
            Widget::from(texts),
            Positioned::new(tick).left(place).top(place).into(),
            Positioned::new(price).right(24.0).top(22.0).into(),
        ]);
        let edge = if hovered {
            theme.muted_foreground
        } else {
            theme.input
        };
        let value = (on, [theme.card, theme.primary, edge]);
        behind(
            inside,
            value,
            |&(on, [back, chosen, edge]), canvas, size| {
                let path = || outline(size, on).build();
                let fill = |color| Paint::new().color(color);
                canvas.draw_path(path().into(), &fill(back), FillRule::NonZero);
                let tint = fill(fade(chosen, on * 0.06));
                canvas.draw_path(path().into(), &tint, FillRule::NonZero);
                canvas.draw_path(path().into(), &stroke(edge, 1.0), FillRule::NonZero);
                let line = stroke(fade(chosen, on), 2.0);
                canvas.draw_path(path().into(), &line, FillRule::NonZero);
            },
        )
    }
}

type Point = (f32, f32);

/// The two control points and the end of an arc around `middle`.
fn arc(middle: f32, radius: f32, from: f32, to: f32) -> [Point; 3] {
    let reach = ((to - from) / 4.0).tan() * radius * 4.0 / 3.0;
    let at = |angle: f32| {
        (
            radius.mul_add(angle.cos(), middle),
            radius.mul_add(angle.sin(), middle),
        )
    };
    let (start, end) = (at(from), at(to));
    [
        (
            from.sin().mul_add(-reach, start.0),
            from.cos().mul_add(reach, start.1),
        ),
        (
            to.sin().mul_add(reach, end.0),
            to.cos().mul_add(-reach, end.1),
        ),
        end,
    ]
}

/// A round rectangle whose first corner, as `on` goes to 1, bends in around
/// the tick.
fn outline(size: Size, on: f32) -> PathBuilder {
    let slant = |angle: f32| {
        (
            ROUND.mul_add(angle.cos(), MIDDLE),
            ROUND.mul_add(angle.sin(), MIDDLE),
        )
    };
    let (enter, exit) = (slant(PI * 0.75), slant(-PI * 0.25));
    let bent = [
        [(1.0, 52.0), (enter.0 - 9.0, enter.1 - 9.0), enter],
        arc(MIDDLE, ROUND, PI * 0.75, PI * 0.25),
        arc(MIDDLE, ROUND, PI * 0.25, -PI * 0.25),
        [(exit.0 - 9.0, exit.1 - 9.0), (52.0, 1.0), (64.0, 1.0)],
    ];
    let between = |from: Point, to: Point| {
        Offset::new(
            (to.0 - from.0).mul_add(on, from.0),
            (to.1 - from.1).mul_add(on, from.1),
        )
    };
    let mut path = PathBuilder::default();
    path.move_to(between((1.0, 19.0), (1.0, 64.0)));
    for (index, bend) in (0_u8..).zip(bent) {
        let start = PI + f32::from(index) * PI / 8.0;
        let plain = arc(19.0, 18.0, start, start + PI / 8.0);
        let [first, second, end] = [0, 1, 2].map(|at| between(plain[at], bend[at]));
        path.cubic_to(first, second, end);
    }
    let (right, bottom) = (size.width - 1.0, size.height - 1.0);
    let point = Offset::new;
    path.line_to(point(right - 17.0, 1.0))
        .quadratic_to(point(right, 1.0), point(right, 18.0))
        .line_to(point(right, bottom - 17.0))
        .quadratic_to(point(right, bottom), point(right - 17.0, bottom))
        .line_to(point(18.0, bottom))
        .quadratic_to(point(1.0, bottom), point(1.0, bottom - 17.0))
        .close();
    path
}

impl From<NotchedOption> for Widget {
    fn from(value: NotchedOption) -> Self {
        Builder::new(move |_| {
            let on = value.chosen.get();
            let (drawn, signal) = (value.clone(), value.chosen.clone());
            Pressable::new(value.name.clone(), move |theme, state| {
                let (drawn, theme, hovered) = (drawn.clone(), *theme, state.hovered);
                let to = if on { 1.0 } else { 0.0 };
                glide(to, to, Duration::from_millis(260), move |on: f32| {
                    drawn.draw(&theme, on, hovered)
                })
            })
            .radius(20.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Checkbox).checked(on))
            .on_press(move || {
                signal.set(!on);
            })
            .into()
        })
        .into()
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
