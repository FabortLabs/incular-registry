# Masked picture

A picture cut into a shape: a flower, an arch, a ticket and others.

```sh
cargo incular add uilayouts/masked_picture
```

- Works with incular 0.1.6

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::masked_picture::{MaskedPicture, PictureShape}};
use incular::prelude::*;

fn picture() -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(160.0, 200.0),
        GradientStops::even(&[hex(0x7c_3a_ed), hex(0xf4_72_b6), hex(0xfb_bf_24)]),
    );
    Container::new().background(light).into()
}

fn sample(shape: PictureShape, size: Size) -> Widget {
    MaskedPicture::new("A sunset", picture(), shape)
        .size(size)
        .into()
}

pub fn preview() -> Widget {
    sample(PictureShape::Flower, Size::new(200.0, 200.0))
}
```

## Examples

### Every shape

```rust
use crate::ui::{theme::hex, uilayouts::masked_picture::{MaskedPicture, PictureShape}};
use incular::prelude::*;

fn picture() -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(160.0, 200.0),
        GradientStops::even(&[hex(0x7c_3a_ed), hex(0xf4_72_b6), hex(0xfb_bf_24)]),
    );
    Container::new().background(light).into()
}

fn sample(shape: PictureShape, size: Size) -> Widget {
    MaskedPicture::new("A sunset", picture(), shape)
        .size(size)
        .into()
}

pub fn shapes() -> Widget {
    let size = Size::new(110.0, 110.0);
    Wrap::new([
        sample(PictureShape::Blob, size),
        sample(PictureShape::Flower, size),
        sample(PictureShape::Hexagon, size),
        sample(PictureShape::Arch, size),
        sample(PictureShape::Leaf, size),
        sample(PictureShape::Ticket, size),
    ])
    .spacing(20.0)
    .run_spacing(20.0)
    .into()
}
```

## ui/uilayouts/masked_picture.rs

```rust
//! A picture cut into a shape: a flower, an arch, a ticket and others.

use incular::{
    prelude::*,
    rendering::PathBuilder,
    widgets::{ClipPath, ClipShape, CustomClipper},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Each is stretched to the size of the picture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PictureShape {
    /// Round, but not quite.
    Blob,
    /// Eight round petals.
    Flower,
    Hexagon,
    /// Round at the top, like a door.
    Arch,
    /// Two opposite corners are round.
    Leaf,
    /// A notch in the middle of each side.
    Ticket,
}

impl PictureShape {
    /// Its corners, in a box from 0 to 1.
    fn outline(self) -> Vec<Offset> {
        /// `count` points around the middle, as far from it as `radius` says.
        fn around(count: u16, radius: impl Fn(f32) -> f32) -> Vec<Offset> {
            let points = (0..count).map(|point| {
                let angle = f32::from(point) * TAU / f32::from(count) - FRAC_PI_2;
                let (up, along) = angle.sin_cos();
                let radius = radius(angle);
                Offset::new(radius.mul_add(along, 0.5), radius.mul_add(up, 0.5))
            });
            points.collect()
        }
        /// A piece of a circle, from one angle to another.
        fn arc(middle: Offset, radius: f32, from: f32, to: f32) -> impl Iterator<Item = Offset> {
            const POINTS: u16 = 24;
            (0..=POINTS).map(move |point| {
                let part = f32::from(point) / f32::from(POINTS);
                let (up, along) = (to - from).mul_add(part, from).sin_cos();
                Offset::new(
                    radius.mul_add(along, middle.x),
                    radius.mul_add(up, middle.y),
                )
            })
        }
        let at = Offset::new;
        match self {
            Self::Blob => around(120, |angle: f32| {
                let wave = angle.mul_add(3.0, 0.6).sin().mul_add(0.035, 0.44);
                angle.mul_add(2.0, -1.1).sin().mul_add(0.025, wave)
            }),
            Self::Flower => around(240, |angle| (angle * 4.0).sin().abs().mul_add(0.09, 0.41)),
            Self::Hexagon => around(6, |_| 0.5),
            Self::Arch => arc(at(0.5, 0.5), 0.5, -PI, 0.0)
                .chain([at(1.0, 1.0), at(0.0, 1.0)])
                .collect(),
            Self::Leaf => arc(at(0.5, 0.5), 0.5, -PI, -FRAC_PI_2)
                .chain([at(1.0, 0.0)])
                .chain(arc(at(0.5, 0.5), 0.5, 0.0, FRAC_PI_2))
                .chain([at(0.0, 1.0)])
                .collect(),
            Self::Ticket => {
                let notch = 0.08;
                [at(0.0, 0.0), at(1.0, 0.0)]
                    .into_iter()
                    .chain(arc(at(1.0, 0.5), notch, -FRAC_PI_2, -FRAC_PI_2 - PI))
                    .chain([at(1.0, 1.0), at(0.0, 1.0)])
                    .chain(arc(at(0.0, 0.5), notch, FRAC_PI_2, -FRAC_PI_2))
                    .collect()
            }
        }
    }
}

impl CustomClipper for PictureShape {
    fn get_clip(&self, size: Size) -> ClipShape {
        let mut path = PathBuilder::default();
        for (index, point) in self.outline().into_iter().enumerate() {
            let point = Offset::new(point.x * size.width, point.y * size.height);
            if index == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
        path.close();
        ClipShape::Path(path.build().into())
    }
}

/// `label` says what is in the picture, which fills the size it is given.
#[derive(Clone)]
pub struct MaskedPicture {
    label: String,
    picture: Widget,
    shape: PictureShape,
    size: Size,
}

impl MaskedPicture {
    #[must_use]
    pub fn new(label: impl Into<String>, picture: impl Into<Widget>, shape: PictureShape) -> Self {
        Self {
            label: label.into(),
            picture: picture.into(),
            shape,
            size: Size::new(200.0, 200.0),
        }
    }

    /// Defaults to 200 by 200.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl From<MaskedPicture> for Widget {
    fn from(value: MaskedPicture) -> Self {
        let picture = SizedBox::new()
            .width(value.size.width)
            .height(value.size.height)
            .child(value.picture);
        Semantics::new(
            ClipPath::new(PathBuilder::default().build(), picture).custom_clipper(value.shape),
        )
        .role(SemanticRole::Image)
        .label(value.label)
        .container(true)
        .into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
