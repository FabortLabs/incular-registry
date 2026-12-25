# Bookshelf

Books on a shelf that turn to show their cover.

```sh
cargo incular add ncdai/bookshelf
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::ncdai::bookshelf::{Bookshelf, ShelfBook};
use incular::prelude::*;

fn cover(title: &str, author: &str, color: Color) -> Widget {
    let line = |text: &str, size: f32| {
        Text::new(text).style(TextStyle::new().color(Color::WHITE).font_size(size))
    };
    let texts = Column::new([
        Widget::from(line(title, 18.0)),
        Spacer::new().into(),
        line(author, 11.0).into(),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start);
    Container::new()
        .color(color)
        .padding(EdgeInsets::all(14.0))
        .child(texts)
        .into()
}

pub fn preview() -> Widget {
    let book = |title: &str, author: &str, color: Color, high: f32, thick: f32| {
        let size = Size::new(high * 0.68, high);
        ShelfBook::new(title, color, cover(title, author, color), size, thick)
    };
    Bookshelf::new(
        "Books",
        [
            book(
                "Tide Tables",
                "I. Marsh",
                Color::rgba(30, 64, 175, 255),
                200.0,
                32.0,
            ),
            book(
                "Small Engines",
                "R. Oduya",
                Color::rgba(153, 27, 27, 255),
                184.0,
                40.0,
            ),
            book(
                "Moss",
                "L. Fenn",
                Color::rgba(22, 101, 52, 255),
                170.0,
                26.0,
            ),
            book(
                "Night Trains",
                "A. Kovacs",
                Color::rgba(63, 63, 70, 255),
                206.0,
                36.0,
            ),
            book(
                "Salt",
                "M. Reyes",
                Color::rgba(146, 64, 14, 255),
                176.0,
                30.0,
            ),
        ],
        Signal::new(Some(2)),
    )
    .into()
}
```

## ui/ncdai/bookshelf.rs

```rust
//! Books on a shelf that turn to show their cover.

use super::super::{
    drawing::{fade, readable},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, OverflowBox},
};
use std::{f32::consts::FRAC_PI_2, rc::Rc, time::Duration};

/// A book, as thick and as high as you say.
#[derive(Clone)]
pub struct ShelfBook {
    title: String,
    color: Color,
    ink: Color,
    cover: Widget,
    size: Size,
    thick: f32,
}

impl ShelfBook {
    /// The `cover` fills `size`. The spine is `thick` wide.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        color: Color,
        cover: impl Into<Widget>,
        size: Size,
        thick: f32,
    ) -> Self {
        Self {
            title: title.into(),
            color,
            ink: readable(color),
            cover: cover.into(),
            size,
            thick,
        }
    }

    fn spine(&self) -> Widget {
        let title = Text::new(self.title.clone())
            .style(Theme::label(self.ink))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let title = SizedBox::new()
            .width((self.size.height - 24.0).max(0.0))
            .height(self.thick)
            .child(Center::new(title));
        let title = Transform::rotation(FRAC_PI_2, title);
        let title = OverflowBox::new(title)
            .min_width(0.0)
            .min_height(0.0)
            .max_width(self.size.height)
            .max_height(self.size.height);
        Container::new()
            .width(self.thick)
            .height(self.size.height)
            .decoration(
                BoxDecoration::new()
                    .color(self.color)
                    .border_radius(BorderRadius::circular(2.0)),
            )
            .child(title)
            .into()
    }

    /// The book turned by `turn`, from its spine at 0 to its cover at 1.
    fn draw(&self, turn: f32) -> Widget {
        // Each face is as wide as it looks from the front.
        let (cover, spine) = (turn * FRAC_PI_2).sin_cos();
        let face = |face: Widget, width: f32, share: f32, shade: f32| {
            // One that is seen from its edge is not there at all.
            if share < 0.01 {
                return SizedBox::shrink();
            }
            let shade = Container::new().color(fade(Color::BLACK, shade));
            let face = Stack::new([Positioned::fill(face), Positioned::fill(shade)]);
            let face = SizedBox::new()
                .width(width)
                .height(self.size.height)
                .child(face);
            let seen =
                Transform::scale_non_uniform(share, 1.0, face).alignment(Alignment::TOP_LEFT);
            let seen = OverflowBox::new(seen)
                .alignment(Alignment::TOP_LEFT)
                .min_width(0.0)
                .max_width(width);
            SizedBox::new()
                .width(width * share)
                .height(self.size.height)
                .child(seen)
        };
        let faces = [
            face(self.spine(), self.thick, spine, turn * 0.5),
            face(
                self.cover.clone(),
                self.size.width,
                cover,
                (1.0 - turn) * 0.4,
            ),
        ];
        Row::new(faces).main_axis_size(MainAxisSize::Min).into()
    }
}

/// `open` is the book whose cover shows, counted from 0. Opening one closes
/// the other, and Escape closes it.
#[derive(Clone)]
pub struct Bookshelf {
    label: String,
    books: Rc<[ShelfBook]>,
    open: Signal<Option<usize>>,
}

impl Bookshelf {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        books: impl IntoIterator<Item = ShelfBook>,
        open: Signal<Option<usize>>,
    ) -> Self {
        Self {
            label: label.into(),
            books: books.into_iter().collect(),
            open,
        }
    }

    fn book(&self, index: usize, open: bool) -> Widget {
        let (book, toggle, close) = (
            self.books[index].clone(),
            self.open.clone(),
            self.open.clone(),
        );
        let title = book.title.clone();
        Pressable::new(title, move |_, state| {
            let book = book.clone();
            // The one that is pointed at stands out, and an open one stays up.
            let up = if open || state.hovered || state.focus_visible {
                -8.0
            } else {
                0.0
            };
            let goal = if open { 1.0 } else { 0.0 };
            let time = Duration::from_millis(380);
            let book = glide(goal, goal, time, move |turn: f32| book.draw(turn));
            let book = glide(up, up, Duration::from_millis(200), move |up: f32| {
                Transform::translation(Offset::new(0.0, up), book.clone()).into()
            });
            ExcludeSemantics::new(book).into()
        })
        .radius(2.0)
        .semantics(move |semantics| semantics.expanded(open))
        .on_key(move |event| {
            let used = open && event.code == Code::Escape;
            if used {
                close.set(None);
            }
            used
        })
        .on_press(move || {
            toggle.set((!open).then_some(index));
        })
        .into()
    }
}

impl From<Bookshelf> for Widget {
    fn from(value: Bookshelf) -> Self {
        Builder::new(move |_| {
            let open = value.open.get();
            let books = (0..value.books.len()).map(|index| value.book(index, open == Some(index)));
            let books: Vec<Self> = books.collect();
            let books = Row::new(books)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::End)
                .spacing(4.0);
            Semantics::new(books)
                .role(SemanticRole::Group)
                .label(value.label.clone())
                .explicit_child_nodes(true)
                .into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
