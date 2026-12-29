# Box carousel

A box that turns to show its next side.

```sh
cargo incular add fancy/box_carousel
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, motion

## Usage

```rust
use crate::ui::{
    fancy::box_carousel::{BoxCarousel, Turn},
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    example(Turn::Sideways)
}

fn example(turn: Turn) -> Widget {
    let sides = [
        ("Dawn", 0x00fb_7185, 0x00fd_ba74),
        ("Noon", 0x0038_bdf8, 0x00a7_f3d0),
        ("Dusk", 0x0063_66f1, 0x00f4_72b6),
        ("Night", 0x000f_172a, 0x0033_4155),
    ];
    let sides = sides.map(|(name, from, to)| {
        let style = TextStyle::new()
            .font_size(28.0)
            .font_weight(FontWeight::W600)
            .color(Color::WHITE);
        let side = Container::new()
            .alignment(Alignment::CENTER)
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(220.0, 160.0),
                GradientStops::even(&[hex(from), hex(to)]),
            ))
            .child(Text::new(name).style(style));
        (name.to_owned(), side.into())
    });
    BoxCarousel::new("Times of day", Size::new(220.0, 160.0), sides)
        .turn(turn)
        .into()
}
```

## Examples

### Upwards

```rust
use crate::ui::{
    fancy::box_carousel::{BoxCarousel, Turn},
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn upwards() -> Widget {
    example(Turn::Upwards)
}

fn example(turn: Turn) -> Widget {
    let sides = [
        ("Dawn", 0x00fb_7185, 0x00fd_ba74),
        ("Noon", 0x0038_bdf8, 0x00a7_f3d0),
        ("Dusk", 0x0063_66f1, 0x00f4_72b6),
        ("Night", 0x000f_172a, 0x0033_4155),
    ];
    let sides = sides.map(|(name, from, to)| {
        let style = TextStyle::new()
            .font_size(28.0)
            .font_weight(FontWeight::W600)
            .color(Color::WHITE);
        let side = Container::new()
            .alignment(Alignment::CENTER)
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(220.0, 160.0),
                GradientStops::even(&[hex(from), hex(to)]),
            ))
            .child(Text::new(name).style(style));
        (name.to_owned(), side.into())
    });
    BoxCarousel::new("Times of day", Size::new(220.0, 160.0), sides)
        .turn(turn)
        .into()
}
```

## ui/fancy/box_carousel.rs

```rust
//! A box that turns to show its next side.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
};
use incular::{config::Clip, core::Matrix4, prelude::*, widgets::ExcludeSemantics};
use std::{f64::consts::FRAC_PI_2, rc::Rc, time::Duration};

/// How the box turns.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Turn {
    #[default]
    Sideways,
    Upwards,
}

/// It has four sides, onto which any number of pictures go.
#[derive(Clone)]
pub struct BoxCarousel {
    label: String,
    sides: Rc<[(String, Widget)]>,
    size: Size,
    turn: Turn,
}

impl BoxCarousel {
    /// `label` is the accessible name. Each side has a name and fills the
    /// `size`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        sides: impl IntoIterator<Item = (String, Widget)>,
    ) -> Self {
        Self {
            label: label.into(),
            sides: sides.into_iter().collect(),
            size,
            turn: Turn::default(),
        }
    }

    #[must_use]
    pub const fn turn(mut self, turn: Turn) -> Self {
        self.turn = turn;
        self
    }

    /// The box, turned by `at` sides.
    fn cube(&self, at: f32) -> Widget {
        let before = at.floor();
        let part = f64::from(at - before);
        let width = f64::from(self.size.width);
        let height = f64::from(self.size.height);
        let deep = match self.turn {
            Turn::Sideways => width / 2.0,
            Turn::Upwards => height / 2.0,
        };
        // Two sides can be seen at a time; the one that faces more is last.
        let mut seen = [(0.0, -part), (1.0, 1.0 - part)];
        if part < 0.5 {
            seen.reverse();
        }
        let count = position(self.sides.len()).max(1.0);
        let faces = seen.into_iter().filter_map(|(step, away): (f32, f64)| {
            if away.abs() > 0.999 {
                return None;
            }
            let wanted = (before + step).rem_euclid(count);
            let (_, side) = self
                .sides
                .iter()
                .enumerate()
                .min_by(|(one, _), (other, _)| {
                    let far = |index: usize| (position(index) - wanted).abs();
                    far(*one).total_cmp(&far(*other))
                })
                .map(|(_, side)| side)?;
            let angle = away * FRAC_PI_2;
            let turned = match self.turn {
                Turn::Sideways => Matrix4::rotation_y(angle),
                Turn::Upwards => Matrix4::rotation_x(-angle),
            };
            let place = eye()
                .multiply(Matrix4::translation(0.0, 0.0, -deep))
                .multiply(turned)
                .multiply(Matrix4::translation(0.0, 0.0, deep));
            let side = SizedBox::new()
                .width(self.size.width)
                .height(self.size.height)
                .child(side.clone());
            let side = Transform::from_matrix4(place, side)?.alignment(Alignment::CENTER);
            Some(Widget::from(side))
        });
        Stack::new(faces).clip_behavior(Clip::None).into()
    }

    fn build(&self, at: &Signal<i16>) -> Widget {
        let goal = f32::from(at.get());
        let own = self.clone();
        let cube = glide(goal, goal, Duration::from_millis(600), move |at| {
            own.cube(at)
        });
        let cube = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(ExcludeSemantics::new(cube));
        let count = i16::try_from(self.sides.len()).unwrap_or(i16::MAX).max(1);
        let shown = usize::try_from(at.get().rem_euclid(count)).unwrap_or_default();
        let name = self.sides.get(shown).map(|(name, _)| name.clone());
        let cube = Semantics::new(cube)
            .role(SemanticRole::Image)
            .label(name.unwrap_or_default())
            .live_region(true);
        let button = |label: &str, glyph: Glyph, step: i16| {
            let at = at.clone();
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Outline)
                .on_press(move || at.update(|at| *at = at.wrapping_add(step)))
        };
        let buttons = Row::new([
            button("Previous", Glyph::ChevronLeft, -1),
            button("Next", Glyph::ChevronRight, 1),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        let all = Column::new([Widget::from(cube), buttons.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

/// What makes things further away smaller.
fn eye() -> Matrix4 {
    let mut eye = [0.0; 16];
    for place in [0, 5, 10, 15] {
        eye[place] = 1.0;
    }
    eye[11] = -1.0 / 800.0;
    Matrix4::from_columns(eye)
}

impl From<BoxCarousel> for Widget {
    fn from(value: BoxCarousel) -> Self {
        Self::with_mounted_value(|| Signal::new(0), move |at, _| value.build(at))
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
