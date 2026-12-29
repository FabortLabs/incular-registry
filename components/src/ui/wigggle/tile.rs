//! The square, the wide and the large box of a tile.

use super::super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    Square,
    /// As wide as two squares and the gap between them.
    Wide,
    /// As large as four squares and the gaps between them.
    Large,
}

/// The height of every tile but the large ones.
pub const HEIGHT: f32 = 176.0;
/// The gap between tiles that makes a wide one line up with two squares.
pub const GAP: f32 = 16.0;

/// A box around `child`, which fills it.
#[must_use]
pub fn tile(theme: &Theme, shape: Shape, child: impl Into<Widget>) -> Widget {
    let two = HEIGHT.mul_add(2.0, GAP);
    let [width, height] = match shape {
        Shape::Square => [HEIGHT, HEIGHT],
        Shape::Wide => [two, HEIGHT],
        Shape::Large => [two, two],
    };
    Container::new()
        .width(width)
        .height(height)
        .padding(EdgeInsets::all(16.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius * 2.5)),
        )
        .child(child)
        .into()
}

/// The name of a tile at the top, with something small at the right.
#[must_use]
pub fn header(theme: &Theme, title: &str, note: Option<&str>) -> Widget {
    let mut parts: Vec<Widget> = vec![
        Expanded::new(
            Text::new(title)
                .style(Theme::label(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        )
        .into(),
    ];
    parts.extend(note.map(|note| {
        Text::new(note)
            .style(Theme::small(theme.muted_foreground))
            .into()
    }));
    Row::new(parts).spacing(8.0).into()
}

/// Text in one line in the middle.
#[must_use]
pub fn line(text: &str, style: TextStyle) -> Widget {
    Text::new(text)
        .style(style)
        .align(TextAlign::Center)
        .max_lines(Some(1))
        .overflow(TextOverflow::Ellipsis)
        .into()
}

/// Large, light digits.
#[must_use]
pub fn digits(color: Color, size: f32) -> TextStyle {
    Theme::title(color)
        .font_size(size)
        .line_height_multiplier(1.1)
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
