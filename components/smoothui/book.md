# Book

A book that opens a little when it is pointed at.

```sh
cargo incular add smoothui/book
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::smoothui::book::Book;
use incular::prelude::*;

pub fn preview() -> Widget {
    Book::new("The Quiet Harbour", "Ines Marlow").into()
}
```

## Examples

### Colours and pictures

```rust
use crate::ui::smoothui::book::Book;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn colors() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 130.0),
        GradientStops::even(&[
            Color::rgba(253, 186, 116, 255),
            Color::rgba(190, 24, 93, 255),
        ]),
    );
    let sky = Container::new().decoration(BoxDecoration::new().gradient(sky));
    let books = [
        Book::new("Small Fires", "Tom Ashby")
            .color(Color::rgba(76, 5, 25, 255))
            .picture(sky),
        Book::new("On Paper", "Lena Voss").color(Color::rgba(250, 204, 21, 255)),
        Book::new("Tides", "R. Okafor").color(Color::rgba(12, 74, 110, 255)),
    ];
    let books = books.map(|book| Widget::from(book.width(130.0)));
    Wrap::new(books).spacing(24.0).run_spacing(24.0).into()
}
```

## ui/smoothui/book.rs

```rust
//! A book that opens a little when it is pointed at.

use super::super::{
    drawing::{fade, readable},
    motion::glide,
    theme::{Theme, hex, mix},
};
use incular::{core::Matrix4, prelude::*};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Book {
    title: String,
    author: String,
    width: f32,
    color: Color,
    picture: Option<Widget>,
}

impl Book {
    #[must_use]
    pub fn new(title: impl Into<String>, author: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            author: author.into(),
            width: 170.0,
            color: hex(0x007c_2d12),
            picture: None,
        }
    }

    /// Defaults to 170. The height is half as much again.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// What is on the cover, above the title.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn cover(&self) -> Widget {
        let ink = readable(self.color);
        let title =
            Text::new(self.title.clone()).style(Theme::title(ink).font_size(self.width / 9.0));
        let author = Text::new(self.author.clone()).style(Theme::small(fade(ink, 0.8)));
        let words = Column::new([title, author])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
        let words = Padding::new(EdgeInsets::only(22.0, 14.0, 12.0, 14.0), words);
        let picture = self.picture.clone().unwrap_or_else(|| {
            let plain = Container::new().color(mix(self.color, Color::WHITE, 12));
            plain.into()
        });
        let cover = Column::new([Widget::from(Expanded::new(picture)), words.into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        // The dent beside the spine.
        let dent = [(6.0, 3.0, 0.25), (9.0, 2.0, 0.12), (4.0, 2.0, 0.08)];
        let dent = dent.map(|(left, width, dark)| {
            let line = Container::new().color(fade(Color::BLACK, dark));
            Widget::from(
                Positioned::new(line)
                    .left(left)
                    .top(0.0)
                    .bottom(0.0)
                    .width(width),
            )
        });
        let cover = Container::new().color(self.color).child(cover);
        let layers = std::iter::once(Positioned::fill(cover).into()).chain(dent);
        let corners = Radius::circular(6.0);
        let round = BorderRadius {
            top_right: corners,
            bottom_right: corners,
            top_left: Radius::circular(2.0),
            bottom_left: Radius::circular(2.0),
        };
        ClipRRect::new(round, Stack::new(layers)).into()
    }
}

/// `cover` turned around its left edge, nearer to the eye than the pages.
fn swung(cover: Widget, angle: f32) -> Widget {
    const NEAR: f64 = 1.0 / 900.0;
    let mut eye = [0.0; 16];
    for place in [0, 5, 10, 15] {
        eye[place] = 1.0;
    }
    eye[11] = -NEAR;
    let seen = Matrix4::from_columns(eye).multiply(Matrix4::rotation_y(angle.into()));
    let turned = Transform::from_matrix4(seen, cover.clone());
    turned.map_or(cover, |turned| {
        turned.alignment(Alignment::CENTER_LEFT).into()
    })
}

impl From<Book> for Widget {
    fn from(value: Book) -> Self {
        let (width, height) = (value.width, value.width * 1.5);
        let label = format!("{} by {}", value.title, value.author);
        let cover = value.cover();
        let book = Self::with_mounted_value(
            || Signal::new(false),
            move |open, _| {
                let goal = if open.get() { 1.0 } else { 0.0 };
                let (enter, leave) = (open.clone(), open.clone());
                let cover = cover.clone();
                let book = glide(goal, goal, Duration::from_millis(400), move |open: f32| {
                    let pages = (0..4_u8).rev().map(|page| {
                        let inset = 3.0;
                        let side = f32::from(page).mul_add(1.5, 1.0);
                        let shade = mix(Color::WHITE, Color::BLACK, 6 + page * 3);
                        let page = Container::new().decoration(
                            BoxDecoration::new()
                                .color(shade)
                                .border_radius(BorderRadius::circular(3.0)),
                        );
                        let page = Positioned::new(page).left(2.0).top(inset).bottom(inset);
                        Self::from(page.right(side - 4.0))
                    });
                    let cover = swung(cover.clone(), open * -0.6);
                    let layers = pages.chain(std::iter::once(Positioned::fill(cover).into()));
                    Stack::new(layers).into()
                });
                let book = SizedBox::new().width(width).height(height).child(book);
                MouseRegion::new(book)
                    .on_enter(move |_| {
                        enter.set(true);
                    })
                    .on_exit(move |_| {
                        leave.set(false);
                    })
                    .into()
            },
        );
        Semantics::new(book)
            .role(SemanticRole::Image)
            .label(label)
            .exclude_semantics(true)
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
