# Dotted map

A map of the world in dots, with places on it.

```sh
cargo incular add magicui/dotted_map
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme, world

## Usage

```rust
use crate::ui::magicui::dotted_map::{DottedMap, Place};
use incular::prelude::*;

pub fn preview() -> Widget {
    DottedMap::new([
        Place::new("San Francisco", 37.8, -122.4),
        Place::new("São Paulo", -23.6, -46.6),
        Place::new("Lisbon", 38.7, -9.1),
        Place::new("Nairobi", -1.3, 36.8),
        Place::new("Tokyo", 35.7, 139.7),
    ])
    .into()
}
```

## Examples

### One place

```rust
use crate::ui::{
    magicui::dotted_map::{DottedMap, Place},
    theme::hex,
};
use incular::prelude::*;

pub fn one() -> Widget {
    DottedMap::new([Place::new("Reykjavik", 64.1, -21.9)])
        .color(hex(0xef_44_44))
        .into()
}
```

### No places

```rust
use crate::ui::magicui::dotted_map::DottedMap;
use incular::prelude::*;

pub fn plain() -> Widget {
    DottedMap::new([]).into()
}
```

## ui/magicui/dotted_map.rs

```rust
//! A map of the world in dots, with places on it.

use super::super::{
    drawing::{fade, filling},
    motion::Looping,
    theme::Theme,
    world::is_land,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A place on a map or globe.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    name: String,
    longitude: f32,
    latitude: f32,
}

impl Place {
    /// Degrees: east and north are positive.
    #[must_use]
    pub fn new(name: impl Into<String>, latitude: f32, longitude: f32) -> Self {
        Self {
            name: name.into(),
            longitude,
            latitude,
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn latitude(&self) -> f32 {
        self.latitude
    }

    #[must_use]
    pub const fn longitude(&self) -> f32 {
        self.longitude
    }
}

/// As wide as its parent, and a bit less than half as high.
#[derive(Clone, Debug)]
pub struct DottedMap {
    places: Rc<[Place]>,
    pulse: bool,
    color: Option<Color>,
}

impl DottedMap {
    #[must_use]
    pub fn new(places: impl IntoIterator<Item = Place>) -> Self {
        Self {
            places: places.into_iter().collect(),
            pulse: true,
            color: None,
        }
    }

    /// Whether rings spread from the places.
    #[must_use]
    pub const fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    /// The colour of the places. The default is the primary one.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// The part of the world that is shown: nobody lives further south.
const NORTH: f32 = 84.0;
const SOUTH: f32 = -57.0;
const STEP: f32 = 3.0;

#[derive(PartialEq)]
struct Map {
    places: Rc<[Place]>,
    pulse: Option<f32>,
    land: Color,
    marker: Color,
}

fn at(latitude: f32, longitude: f32, size: Size) -> Offset {
    Offset::new(
        (longitude + 180.0) / 360.0 * size.width,
        (NORTH - latitude) / (NORTH - SOUTH) * size.height,
    )
}

fn draw(map: &Map, canvas: &mut Canvas, size: Size) {
    let dot = size.width / 360.0 * STEP * 0.32;
    let land = Paint::new().color(map.land);
    let steps = |from: f32, to: f32| {
        (0_u8..)
            .map(move |index| (f32::from(index) + 0.5).mul_add(STEP, from))
            .take_while(move |place| *place < to)
    };
    for latitude in steps(SOUTH, NORTH) {
        for longitude in steps(-180.0, 180.0) {
            if is_land(longitude, latitude) {
                canvas.draw_circle(at(latitude, longitude, size), dot, &land);
            }
        }
    }
    for place in map.places.iter() {
        let middle = at(place.latitude, place.longitude, size);
        if let Some(phase) = map.pulse {
            let ring = Paint::new().color(fade(map.marker, (1.0 - phase) * 0.5));
            canvas.draw_circle(middle, phase.mul_add(5.0, 1.5) * dot * 1.4, &ring);
        }
        canvas.draw_circle(middle, dot * 2.0, &Paint::new().color(map.marker));
    }
}

/// What assistive technology says of a map with `places`.
pub(super) fn description(places: &[Place]) -> String {
    let names: Vec<&str> = places.iter().map(Place::name).collect();
    if names.is_empty() {
        "Map of the world".into()
    } else {
        format!("Map of the world: {}", names.join(", "))
    }
}

impl From<DottedMap> for Widget {
    fn from(value: DottedMap) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let marker = value.color.unwrap_or(theme.primary);
            let land = fade(theme.muted_foreground, 0.55);
            let places = value.places.clone();
            let map = move |pulse| {
                let places = places.clone();
                let map = Map {
                    places,
                    pulse,
                    land,
                    marker,
                };
                filling(map, draw)
            };
            let drawn = if value.pulse && !value.places.is_empty() {
                Looping::new(Duration::from_secs(2), move |phase| map(Some(phase))).into()
            } else {
                map(None)
            };
            Semantics::new(AspectRatio::new(360.0 / (NORTH - SOUTH), drawn))
                .role(SemanticRole::Image)
                .label(description(&value.places))
                .into()
        })
        .into()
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
