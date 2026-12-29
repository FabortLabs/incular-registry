# Box 3d

A box with six sides that is turned by dragging it.

```sh
cargo incular add fancy/box_3d
```

- Works with incular 0.1.6
- Also adds: motion, pressable

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::readable, fancy::box_3d::{Box3d, BoxSide},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Offset::new(-0.25, 0.4)),
        |view, _| {
            let side = |name: &str, color: u32| {
                let color = hex(color);
                let style = Theme::title(readable(color)).font_size(20.0);
                Container::new()
                    .color(color)
                    .alignment(Alignment::CENTER)
                    .child(Text::new(name.to_owned()).style(style))
                    .into()
            };
            let sides = [
                side("Front", 0x00f8_7171),
                side("Back", 0x00fb_bf24),
                side("Left", 0x0034_d399),
                side("Right", 0x0060_a5fa),
                side("Top", 0x00a7_8bfa),
                side("Bottom", 0x00f4_72b6),
            ];
            let size = Size::new(170.0, 130.0);
            let cube = Box3d::new("Parcel", size, 110.0, sides, view.clone());
            let buttons = [
                ("Front", BoxSide::Front),
                ("Back", BoxSide::Back),
                ("Top", BoxSide::Top),
            ];
            let buttons = buttons.map(|(name, side)| {
                let view = view.clone();
                Button::new(name)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small)
                    .on_press(move || {
                        view.set(side.view());
                    })
            });
            let buttons = Row::new(buttons)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            Column::new([Widget::from(cube), buttons.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(72.0)
                .into()
        },
    )
}
```

## ui/fancy/box_3d.rs

```rust
//! A box with six sides that is turned by dragging it.

use super::super::{motion::glide, pressable::Pressable};
use incular::{config::Clip, core::Matrix4, prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::FRAC_PI_2, rc::Rc, time::Duration};

/// The sides of a [`Box3d`], in this order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoxSide {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl BoxSide {
    const ALL: [Self; 6] = [
        Self::Front,
        Self::Back,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
        }
    }

    /// How the box is turned to show this side, around its level and its
    /// upright axis, in quarters of a turn.
    #[must_use]
    pub const fn view(self) -> Offset {
        match self {
            Self::Front => Offset::ZERO,
            Self::Back => Offset::new(0.0, 2.0),
            Self::Left => Offset::new(0.0, 1.0),
            Self::Right => Offset::new(0.0, -1.0),
            Self::Top => Offset::new(-1.0, 0.0),
            Self::Bottom => Offset::new(1.0, 0.0),
        }
    }

    /// Where this side lies, as seen from the middle of the box.
    const fn normal(self) -> [f32; 3] {
        match self {
            Self::Front => [0.0, 0.0, 1.0],
            Self::Back => [0.0, 0.0, -1.0],
            Self::Left => [-1.0, 0.0, 0.0],
            Self::Right => [1.0, 0.0, 0.0],
            Self::Top => [0.0, -1.0, 0.0],
            Self::Bottom => [0.0, 1.0, 0.0],
        }
    }
}

const EYE: f32 = 900.0;

/// With the keyboard, the arrows turn it.
///
/// `view` is how it is turned, around its level and its upright axis, in
/// quarters of a turn. It is a signal you own: set it to the
/// [`BoxSide::view`] of a side to show that one.
#[derive(Clone)]
pub struct Box3d {
    label: String,
    size: Size,
    depth: f32,
    sides: Rc<[Widget; 6]>,
    view: Signal<Offset>,
}

impl Box3d {
    /// `label` is the accessible name. The `sides` are in the order of
    /// [`BoxSide`] and are stretched to their places.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        depth: f32,
        sides: [Widget; 6],
        view: Signal<Offset>,
    ) -> Self {
        Self {
            label: label.into(),
            size,
            depth,
            sides: Rc::new(sides),
            view,
        }
    }

    /// One side of the box, unless it faces away.
    fn side(&self, side: BoxSide, content: &Widget, view: Offset) -> Option<Widget> {
        let (level, upright) = (view.x * FRAC_PI_2, view.y * FRAC_PI_2);
        let (size, far) = match side {
            BoxSide::Front | BoxSide::Back => (self.size, self.depth / 2.0),
            BoxSide::Left | BoxSide::Right => (
                Size::new(self.depth, self.size.height),
                self.size.width / 2.0,
            ),
            BoxSide::Top | BoxSide::Bottom => (
                Size::new(self.size.width, self.depth),
                self.size.height / 2.0,
            ),
        };
        let [x, y, z] = side.normal();
        let (sin, cos) = upright.sin_cos();
        let (x, z) = (cos.mul_add(x, sin * z), cos.mul_add(z, -sin * x));
        let (sin, cos) = level.sin_cos();
        let (y, z) = (cos.mul_add(y, -sin * z), sin.mul_add(y, cos * z));
        // From the middle of the side to the eye.
        let back = self.depth / 2.0;
        let eye = [-x * far, -y * far, z.mul_add(-far, EYE + back)];
        if x.mul_add(eye[0], y.mul_add(eye[1], z * eye[2])) <= 0.0 {
            return None;
        }
        let quarter = f64::from(FRAC_PI_2);
        let outwards = match side {
            BoxSide::Front => Matrix4::rotation_y(0.0),
            BoxSide::Back => Matrix4::rotation_y(quarter * 2.0),
            BoxSide::Left => Matrix4::rotation_y(-quarter),
            BoxSide::Right => Matrix4::rotation_y(quarter),
            BoxSide::Top => Matrix4::rotation_x(quarter),
            BoxSide::Bottom => Matrix4::rotation_x(-quarter),
        };
        let place = perspective()
            .multiply(Matrix4::translation(0.0, 0.0, -f64::from(back)))
            .multiply(Matrix4::rotation_x(f64::from(level)))
            .multiply(Matrix4::rotation_y(f64::from(upright)))
            .multiply(outwards)
            .multiply(Matrix4::translation(0.0, 0.0, f64::from(far)));
        let content = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(content.clone());
        let content = Transform::from_matrix4(place, content)?.alignment(Alignment::CENTER);
        Some(OverflowBox::new(content).into())
    }

    fn build(&self) -> Widget {
        let goal = self.view.get();
        let own = self.clone();
        let turning = glide(goal, goal, Duration::from_millis(350), move |view| {
            let sides = BoxSide::ALL.iter().zip(own.sides.iter());
            let sides = sides.filter_map(|(side, content)| own.side(*side, content, view));
            Stack::new(sides)
                .alignment(Alignment::CENTER)
                .clip_behavior(Clip::None)
                .into()
        });
        let shown = BoxSide::ALL
            .into_iter()
            .max_by(|one, other| facing(*one, goal).total_cmp(&facing(*other, goal)));
        let shown = shown.map_or("", BoxSide::name);
        let (keys, view, size) = (self.view.clone(), self.view.clone(), self.size);
        let turning = Pressable::new(self.label.clone(), move |_, _| {
            SizedBox::new()
                .width(size.width)
                .height(size.height)
                .child(ExcludeSemantics::new(turning.clone()))
                .into()
        })
        .on_key(move |event| {
            let by = match event.code {
                Code::ArrowLeft => Offset::new(0.0, -0.5),
                Code::ArrowRight => Offset::new(0.0, 0.5),
                Code::ArrowUp => Offset::new(0.5, 0.0),
                Code::ArrowDown => Offset::new(-0.5, 0.0),
                _ => return false,
            };
            keys.update(|view| *view = Offset::new(view.x + by.x, view.y + by.y));
            true
        })
        .semantics(move |own| own.role(SemanticRole::Image).value(shown));
        let turning = GestureDetector::new(turning)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                view.update(|view| {
                    *view = Offset::new(
                        event.delta.y.mul_add(-0.006, view.x),
                        event.delta.x.mul_add(0.006, view.y),
                    );
                });
            });
        MouseRegion::new(turning).cursor(MouseCursor::Grab).into()
    }
}

/// How much `side` faces the front when the box is turned to `view`.
fn facing(side: BoxSide, view: Offset) -> f32 {
    let [x, y, z] = side.normal();
    let (level, upright) = (view.x * FRAC_PI_2, view.y * FRAC_PI_2);
    let depth = upright.cos().mul_add(z, -upright.sin() * x);
    level.sin().mul_add(y, level.cos() * depth)
}

/// What makes things further away smaller.
fn perspective() -> Matrix4 {
    let mut eye = [0.0; 16];
    for place in [0, 5, 10, 15] {
        eye[place] = 1.0;
    }
    eye[11] = -1.0 / f64::from(EYE);
    Matrix4::from_columns(eye)
}

impl From<Box3d> for Widget {
    fn from(value: Box3d) -> Self {
        Builder::new(move |_| value.build()).into()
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
