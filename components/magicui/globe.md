# Globe

A globe in dots that turns by itself, or with the pointer.

```sh
cargo incular add magicui/globe
```

- Works with incular 0.1.6
- Also adds: drawing, magicui/dotted_map, motion, theme, world

## Usage

```rust
use crate::ui::{
    magicui::{dotted_map::Place, globe::Globe},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let places = [
        Place::new("New York", 40.7, -74.0),
        Place::new("Lagos", 6.5, 3.4),
        Place::new("Berlin", 52.5, 13.4),
        Place::new("Mumbai", 19.1, 72.9),
        Place::new("Sydney", -33.9, 151.2),
    ];
    SizedBox::new()
        .width(340.0)
        .child(Globe::new(places).color(hex(0xfb_64_15)))
        .into()
}
```

## Examples

### From below

```rust
use crate::ui::magicui::{dotted_map::Place, globe::Globe};
use incular::prelude::*;

pub fn below() -> Widget {
    let globe = Globe::new([Place::new("Punta Arenas", -53.2, -70.9)]).tilt(-50.0);
    SizedBox::new().width(240.0).child(globe).into()
}
```

## ui/magicui/globe.rs

```rust
//! A globe in dots that turns by itself, or with the pointer.

use super::{
    super::{
        drawing::{center, fade, filling},
        motion::Looping,
        theme::Theme,
        world::is_land,
    },
    dotted_map::{Place, description},
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

/// A square as large as its parent lets it be. Drag it to turn it.
#[derive(Clone, Debug)]
pub struct Globe {
    places: Rc<[Place]>,
    period: Duration,
    tilt: f32,
    color: Option<Color>,
}

impl Globe {
    #[must_use]
    pub fn new(places: impl IntoIterator<Item = Place>) -> Self {
        Self {
            places: places.into_iter().collect(),
            period: Duration::from_secs(40),
            tilt: 20.0,
            color: None,
        }
    }

    /// How long one turn takes.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The latitude in the middle.
    #[must_use]
    pub const fn tilt(mut self, degrees: f32) -> Self {
        self.tilt = degrees;
        self
    }

    /// The colour of the places. The default is the primary one.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Ball {
    places: Rc<[Place]>,
    /// The longitude in the middle.
    turned: f32,
    tilt: f32,
    land: Color,
    marker: Color,
}

impl Ball {
    /// Where a place is on a ball with a radius of 1, and how much it faces
    /// us, which is less than 0 on the other side.
    fn project(&self, latitude: f32, longitude: f32) -> ([f32; 2], f32) {
        let (up, out) = latitude.to_radians().sin_cos();
        let (side, front) = (longitude - self.turned).to_radians().sin_cos();
        let (sin, cos) = self.tilt.to_radians().sin_cos();
        let depth = out * front;
        let y = up.mul_add(cos, -depth * sin);
        ([out * side, -y], up.mul_add(sin, depth * cos))
    }
}

fn draw(ball: &Ball, canvas: &mut Canvas, size: Size) {
    /// The distance between two rows of dots, in degrees.
    const STEP: f32 = 3.6;
    let middle = center(size);
    let radius = size.width.min(size.height) / 2.0;
    let glow = GradientStops::even(&[fade(ball.land, 0.02), fade(ball.land, 0.16)]);
    let glow = Paint::new().brush(RadialGradient::new(middle, radius, glow));
    canvas.draw_circle(middle, radius, &glow);
    let at =
        |[x, y]: [f32; 2]| Offset::new(x.mul_add(radius, middle.x), y.mul_add(radius, middle.y));
    for row in 1_u8..50 {
        let latitude = f32::from(row).mul_add(STEP, -90.0);
        // Rows near the poles are shorter, with as much space between dots.
        let around = (latitude.to_radians().cos() * 360.0 / STEP)
            .max(1.0)
            .round();
        let dots = (0_u8..).map(f32::from).take_while(|dot| *dot < around);
        for longitude in dots.map(|dot| (dot / around).mul_add(360.0, -180.0)) {
            let (place, facing) = ball.project(latitude, longitude);
            if facing > 0.0 && is_land(longitude, latitude) {
                let paint = Paint::new().color(fade(ball.land, facing.mul_add(0.8, 0.1)));
                canvas.draw_circle(at(place), radius * 0.013, &paint);
            }
        }
    }
    for place in ball.places.iter() {
        let (place, facing) = ball.project(place.latitude(), place.longitude());
        if facing > 0.0 {
            let mut spot = |size: f32, light: f32| {
                let paint = Paint::new().color(fade(ball.marker, light * (facing * 3.0).min(1.0)));
                canvas.draw_circle(at(place), radius * size, &paint);
            };
            spot(0.05, 0.25);
            spot(0.028, 1.0);
        }
    }
}

impl From<Globe> for Widget {
    fn from(value: Globe) -> Self {
        Self::with_mounted_value(
            || (Signal::new(0.0_f32), Signal::new(false)),
            move |(dragged, held), context| {
                let theme = Theme::of(context);
                let marker = value.color.unwrap_or(theme.primary);
                let label = description(&value.places).replacen("Map", "Globe", 1);
                let (globe, shown) = (value.clone(), dragged.clone());
                let turning = Looping::new(value.period, move |phase| {
                    let ball = Ball {
                        places: globe.places.clone(),
                        turned: phase.mul_add(-360.0, shown.get()),
                        tilt: globe.tilt,
                        land: theme.muted_foreground,
                        marker,
                    };
                    filling(ball, draw)
                })
                .paused(held.get());
                let (start, moved) = (held.clone(), dragged.clone());
                let (end, cancel) = (held.clone(), held.clone());
                let ball = GestureDetector::new(AspectRatio::new(1.0, turning))
                    .on_horizontal_drag_start(move |_| {
                        start.set(true);
                    })
                    .on_horizontal_drag_update(move |drag| {
                        moved.update(|turned| *turned = drag.delta.x.mul_add(-0.4, *turned));
                    })
                    .on_horizontal_drag_end(move |_| {
                        end.set(false);
                    })
                    .on_horizontal_drag_cancel(move || {
                        cancel.set(false);
                    });
                Semantics::new(MouseRegion::new(ball).cursor(MouseCursor::Grab))
                    .role(SemanticRole::Image)
                    .label(label)
                    .into()
            },
        )
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
