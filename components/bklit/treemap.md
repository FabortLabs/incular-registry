# Treemap

Rectangles whose areas show the parts of a whole.

```sh
cargo incular add bklit/treemap
```

- Works with incular 0.1.6
- Also adds: bklit/caption, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::treemap::Treemap;
use incular::prelude::*;

pub fn preview() -> Widget {
    let folders = [
        ("Photos", 84.0),
        ("Videos", 61.0),
        ("Projects", 38.0),
        ("Music", 24.0),
        ("Documents", 17.0),
        ("Backups", 9.0),
        ("Other", 4.0),
    ];
    Treemap::new("Space in gigabytes", folders).into()
}
```

## ui/bklit/treemap.rs

```rust
//! Rectangles whose areas show the parts of a whole.

use super::{
    super::{
        drawing::fade,
        evilcharts::chart::{color, number},
        theme::{Theme, mix},
    },
    caption::{Captioned, Hovered},
};
use incular::prelude::*;
use std::rc::Rc;

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Parts without room for their name are named in
/// the line below on hover.
#[derive(Clone, Debug)]
pub struct Treemap {
    label: String,
    parts: Rc<[(String, f32)]>,
}

impl Treemap {
    /// `label` says what the chart shows, for assistive technology. The
    /// largest parts come first, whatever their order here.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        parts: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let mut parts: Vec<(String, f32)> = parts
            .into_iter()
            .map(|(name, value)| (name.into(), value))
            .filter(|(_, value)| value.is_finite() && *value > 0.0)
            .collect();
        parts.sort_by(|one, other| other.1.total_cmp(&one.1));
        Self {
            label: label.into(),
            parts: parts.into(),
        }
    }

    fn build(&self) -> Captioned {
        let sum: f32 = self.parts.iter().map(|part| part.1).sum();
        let lines = self.parts.iter().map(|(name, value)| {
            let share = (value / sum * 1000.0).round() / 10.0;
            format!("{name}: {} ({}%)", number(*value), number(share))
        });
        let map = self.clone();
        Captioned {
            label: self.label.clone(),
            summary: format!("Total: {}", number(sum)),
            parts: lines.collect(),
            draw: Rc::new(move |theme, hovered| map.lay_out(theme, hovered)),
        }
    }

    fn lay_out(&self, theme: &Theme, hovered: &Hovered) -> Widget {
        let (parts, theme, hovered) = (self.parts.clone(), *theme, hovered.clone());
        LayoutBuilder::new(move |_, constraints| {
            let room = Rect::from_origin_size(
                Offset::ZERO,
                Size::new(constraints.max_width(), constraints.max_height()),
            );
            let values: Vec<f32> = parts.iter().map(|part| part.1).collect();
            let at = hovered.get();
            let places = squarify(&values, room).into_iter().enumerate();
            Stack::new(places.zip(&*parts).map(|((index, place), part)| {
                let faded = at.is_some_and(|at| at != index);
                let cell = hovered.watch(index, cell(&theme, part, place.size, faded));
                Positioned::new(cell)
                    .left(place.origin.x)
                    .top(place.origin.y)
                    .width(place.size.width)
                    .height(place.size.height)
            }))
            .into()
        })
        .into()
    }
}

fn cell(theme: &Theme, (name, value): &(String, f32), size: Size, faded: bool) -> Widget {
    const GAP: f32 = 1.0;
    // Deep enough for white text on it.
    let fill = mix(color(theme, 0), Color::BLACK, 25);
    let line = |text: String, style: TextStyle| {
        Text::new(text)
            .style(style)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
    };
    let text: Widget = if size.width >= 64.0 && size.height >= 52.0 {
        Column::new([
            line(name.clone(), Theme::label(Color::WHITE)),
            line(number(*value), Theme::small(Color::WHITE)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .into()
    } else {
        SizedBox::shrink().into()
    };
    Padding::new(
        EdgeInsets::all(GAP),
        Container::new()
            .padding(EdgeInsets::symmetric(8.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(fade(fill, if faded { 0.6 } else { 1.0 }))
                    .border_radius(BorderRadius::circular(4.0)),
            )
            .child(text),
    )
    .into()
}

/// Divides `room` into areas in proportion to `values`, which fall, and
/// keeps them close to squares: it fills rows along the shorter side, each
/// for as long as that makes its rectangles squarer.
fn squarify(values: &[f32], mut room: Rect) -> Vec<Rect> {
    let mut places = Vec::with_capacity(values.len());
    let mut rest = values;
    while !rest.is_empty() {
        let sum: f32 = rest.iter().sum();
        let scale = room.size.width * room.size.height / sum;
        let side = room.size.width.min(room.size.height);
        // How far the worst rectangle of a row is from a square.
        let worst = |row: &[f32]| {
            let depth = row.iter().sum::<f32>() * scale / side;
            row.iter()
                .map(|value| {
                    let length = value * scale / depth;
                    (depth / length).max(length / depth)
                })
                .fold(0.0, f32::max)
        };
        let count = (1..rest.len())
            .find(|count| worst(&rest[..=*count]) > worst(&rest[..*count]))
            .unwrap_or(rest.len());
        let (row, later) = rest.split_at(count);
        let depth = row.iter().sum::<f32>() * scale / side;
        let across = room.size.width >= room.size.height;
        let mut along = 0.0;
        for value in row {
            let length = value * scale / depth;
            let (offset, size) = if across {
                (Offset::new(0.0, along), Size::new(depth, length))
            } else {
                (Offset::new(along, 0.0), Size::new(length, depth))
            };
            let origin = Offset::new(room.origin.x + offset.x, room.origin.y + offset.y);
            places.push(Rect::from_origin_size(origin, size));
            along += length;
        }
        room = if across {
            Rect::from_origin_size(
                Offset::new(room.origin.x + depth, room.origin.y),
                Size::new((room.size.width - depth).max(0.0), room.size.height),
            )
        } else {
            Rect::from_origin_size(
                Offset::new(room.origin.x, room.origin.y + depth),
                Size::new(room.size.width, (room.size.height - depth).max(0.0)),
            )
        };
        rest = later;
    }
    places
}

impl From<Treemap> for Widget {
    fn from(value: Treemap) -> Self {
        value.build().into()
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
