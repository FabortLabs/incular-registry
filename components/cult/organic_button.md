# Organic button

A button in two pieces with slanted ends, which fit into each other.

```sh
cargo incular add cult/organic_button
```

- Works with incular 0.1.6
- Also adds: drawing, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::cult::organic_button::OrganicButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    OrganicButton::new("Plan a visit", || {}).into()
}
```

## Examples

### Colors and icon

```rust
use crate::ui::{cult::organic_button::OrganicButton, icon::Glyph, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    OrganicButton::new("Add to list", || {})
        .glyph(Glyph::Plus)
        .colors(hex(0xd9_f9_9d), hex(0x1a_2e_05))
        .into()
}
```

## ui/cult/organic_button.rs

```rust
//! A button in two pieces with slanted ends, which fit into each other.

use super::super::{
    drawing::behind,
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc, time::Duration};

#[derive(Clone)]
pub struct OrganicButton {
    label: String,
    glyph: Glyph,
    colors: Option<(Color, Color)>,
    on_press: Rc<dyn Fn()>,
}

impl OrganicButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            glyph: Glyph::ChevronRight,
            colors: None,
            on_press: Rc::new(on_press),
        }
    }

    /// In the smaller piece.
    #[must_use]
    pub const fn glyph(mut self, glyph: Glyph) -> Self {
        self.glyph = glyph;
        self
    }

    /// Of the pieces and of what is on them. Defaults to the primary ones.
    #[must_use]
    pub const fn colors(mut self, fill: Color, ink: Color) -> Self {
        self.colors = Some((fill, ink));
        self
    }
}

const HEIGHT: f32 = 40.0;
/// How far an end leans.
const LEAN: f32 = 14.0;

#[derive(PartialEq)]
struct Piece {
    color: Color,
    /// Which end leans: the right one of the first piece, the left one of the
    /// second.
    first: bool,
}

fn draw(piece: &Piece, canvas: &mut Canvas, size: Size) {
    const ROUND: f32 = 6.0;
    // As the first piece, from the upper left corner.
    let corners = [
        (0.0, 0.0),
        (size.width, 0.0),
        (size.width - LEAN, size.height),
        (0.0, size.height),
    ];
    let corners = corners.map(|(x, y)| {
        if piece.first {
            Offset::new(x, y)
        } else {
            Offset::new(size.width - x, size.height - y)
        }
    });
    let mut path = Path::builder();
    for (place, corner) in corners.iter().enumerate() {
        let (before, after) = (corners[(place + 3) % 4], corners[(place + 1) % 4]);
        let toward = |other: Offset| {
            let away = (other.x - corner.x).hypot(other.y - corner.y);
            corner.lerp(&other, ROUND / away.max(ROUND * 2.0))
        };
        let start = toward(before);
        if place == 0 {
            path.move_to(start);
        } else {
            path.line_to(start);
        }
        path.quadratic_to(*corner, toward(after));
    }
    path.close();
    let path = Arc::new(path.build());
    canvas.draw_path(path, &Paint::new().color(piece.color), FillRule::NonZero);
}

impl From<OrganicButton> for Widget {
    fn from(value: OrganicButton) -> Self {
        let OrganicButton {
            label,
            glyph,
            colors,
            on_press,
        } = value;
        let text = label.clone();
        Pressable::new(label, move |theme, state| {
            let (fill, ink) = colors.unwrap_or((theme.primary, theme.primary_foreground));
            let piece = |first, child: Self| {
                let room = if first {
                    EdgeInsets::only(18.0, 0.0, 14.0 + LEAN, 0.0)
                } else {
                    EdgeInsets::only(10.0 + LEAN, 0.0, 14.0, 0.0)
                };
                let child = Container::new()
                    .height(HEIGHT)
                    .padding(room)
                    .child(Row::new([child]).main_axis_size(MainAxisSize::Min));
                behind(child, Piece { color: fill, first }, draw)
            };
            let text = Text::new(text.clone()).style(Theme::label(ink));
            let moved = if state.hovered { 3.0 } else { 0.0 };
            let arrow = glide(moved, moved, Duration::from_millis(150), move |moved| {
                let arrow = icon(glyph, 18.0, ink);
                Transform::translation(Offset::new(moved, 0.0), arrow).into()
            });
            let button = Row::new([
                piece(true, text.into()),
                // The leaning ends lie next to each other.
                Transform::translation(Offset::new(4.0 - LEAN, 0.0), piece(false, arrow)).into(),
            ])
            .main_axis_size(MainAxisSize::Min);
            let size = if state.pressed { 0.97 } else { 1.0 };
            Transform::scale(size, button).into()
        })
        .radius(6.0)
        .on_press(move || on_press())
        .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
