# Sunburst

Parts of a whole, and the parts of those, in rings around each other.

```sh
cargo incular add bklit/sunburst
```

- Works with incular 0.1.6
- Also adds: bklit/caption, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::sunburst::{Sunburst, SunburstPart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let part = SunburstPart::new;
    let parts = [
        SunburstPart::of(
            "Food",
            [
                part("Groceries", 420.0),
                part("Eating out", 180.0),
                part("Coffee", 60.0),
            ],
        ),
        SunburstPart::of(
            "Home",
            [
                part("Rent", 900.0),
                SunburstPart::of("Energy", [part("Power", 90.0), part("Heating", 140.0)]),
            ],
        ),
        SunburstPart::of("Travel", [part("Trains", 160.0), part("Bike", 40.0)]),
    ];
    Sunburst::new("Spending in May", parts).into()
}
```

## ui/bklit/sunburst.rs

```rust
//! Parts of a whole, and the parts of those, in rings around each other.

use super::{
    super::{
        drawing::{center, fade, filling, square},
        evilcharts::chart::{color, float, number},
        theme::Theme,
    },
    caption::Captioned,
};
use incular::{prelude::*, widgets::MouseRegion};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
};

/// A part, with its own parts if it has any.
#[derive(Clone, Debug, PartialEq)]
pub struct SunburstPart {
    name: String,
    value: f32,
    parts: Vec<Self>,
}

impl SunburstPart {
    #[must_use]
    pub fn new(name: impl Into<String>, value: f32) -> Self {
        Self {
            name: name.into(),
            value: if value.is_finite() {
                value.max(0.0)
            } else {
                0.0
            },
            parts: Vec::new(),
        }
    }

    /// As much as all of `parts`.
    #[must_use]
    pub fn of(name: impl Into<String>, parts: impl IntoIterator<Item = Self>) -> Self {
        let parts: Vec<Self> = parts.into_iter().collect();
        Self {
            name: name.into(),
            value: parts.iter().map(|part| part.value).sum(),
            parts,
        }
    }
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a part to read its name and value.
#[derive(Clone, Debug)]
pub struct Sunburst {
    label: String,
    parts: Vec<SunburstPart>,
}

/// A part as a piece of a ring.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    text: String,
    /// The ring, counted from the inside.
    ring: usize,
    /// Where it begins and ends, from 0 to 1 around.
    from: f32,
    to: f32,
    color: Color,
    /// The piece on whose outside it lies.
    parent: Option<usize>,
}

impl Sunburst {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, parts: impl IntoIterator<Item = SunburstPart>) -> Self {
        Self {
            label: label.into(),
            parts: parts.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total: f32 = self.parts.iter().map(|part| part.value).sum();
        let mut pieces = Vec::new();
        let whole = Place {
            ring: 0,
            from: 0.0,
            total: total.max(f32::MIN_POSITIVE),
            above: "",
            parent: None,
        };
        let mut start = whole.from;
        for (index, part) in self.parts.iter().enumerate() {
            let place = Place {
                from: start,
                ..whole
            };
            collect(part, place, color(theme, index), &mut pieces);
            start += part.value / whole.total;
        }
        let texts = pieces.iter().map(|piece| piece.text.clone()).collect();
        let pieces: Rc<[Piece]> = pieces.into();
        let line = theme.background;
        Captioned {
            label: self.label.clone(),
            summary: format!("Total {}", number(total)),
            parts: texts,
            draw: Rc::new(move |_, hovered| {
                let scene = Scene {
                    pieces: pieces.clone(),
                    hovered: hovered.get(),
                    line,
                };
                let (pieces, point, exit) = (pieces.clone(), hovered.clone(), hovered.clone());
                LayoutBuilder::new(move |_, constraints| {
                    let size = Size::new(constraints.max_width(), constraints.max_height());
                    let (pieces, point, exit) = (pieces.clone(), point.clone(), exit.clone());
                    MouseRegion::new(filling(scene.clone(), draw))
                        .on_hover(move |event| {
                            point.set(piece_at(&pieces, size, event.local_position));
                        })
                        .on_exit(move |_| exit.set(None))
                        .into()
                })
                .into()
            }),
        }
        .into()
    }
}

#[derive(Clone, Copy)]
struct Place<'a> {
    ring: usize,
    from: f32,
    total: f32,
    /// The names of the parts that it is in.
    above: &'a str,
    parent: Option<usize>,
}

fn collect(part: &SunburstPart, place: Place<'_>, color: Color, pieces: &mut Vec<Piece>) {
    let share = part.value / place.total;
    let name = if place.above.is_empty() {
        part.name.clone()
    } else {
        format!("{} › {}", place.above, part.name)
    };
    let percent = (share * 100.0).round();
    let index = pieces.len();
    pieces.push(Piece {
        text: format!("{name}: {} ({percent}%)", number(part.value)),
        ring: place.ring,
        from: place.from,
        to: place.from + share,
        color: fade(color, float(place.ring).mul_add(-0.22, 1.0).max(0.3)),
        parent: place.parent,
    });
    let mut from = place.from;
    for inner in &part.parts {
        let place = Place {
            ring: place.ring + 1,
            from,
            total: place.total,
            above: &name,
            parent: Some(index),
        };
        collect(inner, place, color, pieces);
        from += inner.value / place.total;
    }
}

/// The radius of the hole and the width of a ring.
fn rings(pieces: &[Piece], size: Size) -> (f32, f32) {
    let count = pieces.iter().map(|piece| piece.ring + 1).max();
    let radius = size.width.min(size.height) / 2.0;
    let hole = radius * 0.3;
    (hole, (radius - hole) / float(count.unwrap_or(1)))
}

fn piece_at(pieces: &[Piece], size: Size, at: Offset) -> Option<usize> {
    let middle = center(size);
    let (x, y) = (at.x - middle.x, at.y - middle.y);
    let (hole, width) = rings(pieces, size);
    let away = x.hypot(y) - hole;
    let around = (x.atan2(-y) / TAU).rem_euclid(1.0);
    pieces.iter().position(|piece| {
        let start = float(piece.ring) * width;
        (start..start + width).contains(&away) && (piece.from..piece.to).contains(&around)
    })
}

#[derive(Clone, PartialEq)]
struct Scene {
    pieces: Rc<[Piece]>,
    hovered: Option<usize>,
    line: Color,
}

impl Scene {
    /// Whether it is the piece under the pointer, or one that it is in.
    fn is_lit(&self, index: usize) -> bool {
        let mut next = self.hovered;
        if next.is_none() {
            return true;
        }
        while let Some(piece) = next {
            if piece == index {
                return true;
            }
            next = self.pieces.get(piece).and_then(|piece| piece.parent);
        }
        false
    }
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    /// The space between the pieces.
    const GAP: f32 = 2.0;
    let middle = center(size);
    let (hole, width) = rings(&scene.pieces, size);
    for (index, piece) in scene.pieces.iter().enumerate() {
        let radius = (float(piece.ring) + 0.5).mul_add(width, hole);
        let gap = GAP / radius.max(1.0);
        let sweep = (piece.to - piece.from).mul_add(TAU, -gap);
        if sweep <= 0.0 {
            continue;
        }
        let light = if scene.is_lit(index) { 1.0 } else { 0.35 };
        let start = piece.from.mul_add(TAU, gap / 2.0) - FRAC_PI_2;
        // What is behind does not shine through where the rings meet.
        for color in [scene.line, fade(piece.color, light)] {
            let paint = Paint::new().color(color).stroke().stroke_width(width - GAP);
            canvas.draw_arc(square(middle, radius), start, sweep, false, &paint);
        }
    }
}

impl From<Sunburst> for Widget {
    fn from(value: Sunburst) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
