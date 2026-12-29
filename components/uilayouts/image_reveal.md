# Image reveal

A list whose pictures show under the pointer.

```sh
cargo incular add uilayouts/image_reveal
```

- Works with incular 0.1.6
- Also adds: motion, pointer, pressable, separator, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::image_reveal::{ImageReveal, RevealRow}};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        Container::new().background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(180.0, 130.0),
            light,
        ))
    };
    ImageReveal::new(
        [
            RevealRow::new("Harbour", "Photos", picture(0x0e_74_90, 0x6e_e7_b7)),
            RevealRow::new("Night train", "Film", picture(0x31_2e_81, 0xf4_72_b6)),
            RevealRow::new("Salt flats", "Essay", picture(0xf9_73_17, 0xfd_e0_47)),
        ],
        |_| {},
    )
    .into()
}
```

## ui/uilayouts/image_reveal.rs

```rust
//! A list whose pictures show under the pointer.

use super::super::{
    motion::glide,
    pointer::{Shown, following},
    pressable::Pressable,
    separator::Separator,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, IgnorePointer},
};
use std::{cell::Cell, rc::Rc, time::Duration};

#[derive(Clone)]
pub struct RevealRow {
    title: String,
    note: String,
    picture: Widget,
}

impl RevealRow {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        note: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            note: note.into(),
            picture: picture.into(),
        }
    }
}

/// `on_press` is given the number of the row, counted from 0. It is as wide
/// as its parent.
#[derive(Clone)]
pub struct ImageReveal {
    rows: Rc<[RevealRow]>,
    picture: Size,
    on_press: Rc<dyn Fn(usize)>,
}

impl ImageReveal {
    #[must_use]
    pub fn new(
        rows: impl IntoIterator<Item = RevealRow>,
        on_press: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            rows: rows.into_iter().collect(),
            picture: Size::new(180.0, 130.0),
            on_press: Rc::new(on_press),
        }
    }

    /// How large a picture is. Defaults to 180 by 130.
    #[must_use]
    pub const fn picture(mut self, size: Size) -> Self {
        self.picture = size;
        self
    }

    fn row(&self, index: usize, row: &RevealRow, shown: &Shown) -> Widget {
        let (own, press) = (row.clone(), self.on_press.clone());
        let row = Pressable::new(row.title.clone(), move |theme, _| {
            let title = Text::new(own.title.clone())
                .style(
                    Theme::title(theme.foreground)
                        .font_size(26.0)
                        .line_height_absolute(32.0),
                )
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let note = Text::new(own.note.clone()).style(Theme::text(theme.muted_foreground));
            let row = Row::new([Widget::from(Expanded::new(title)), note.into()]).spacing(12.0);
            Padding::new(EdgeInsets::symmetric(4.0, 16.0), row).into()
        })
        .semantics({
            let note = row.note.clone();
            move |semantics| semantics.description(note.clone())
        })
        .on_press(move || press(index));
        shown.watch(index, row)
    }

    /// The pictures around `at`, of which only `current` shows.
    fn float(&self, at: Offset, current: Option<usize>) -> Widget {
        let quick = Duration::from_millis(200);
        let pictures = self.rows.iter().enumerate().map(|(index, row)| {
            let light = if current == Some(index) { 1.0 } else { 0.0 };
            Positioned::fill(AnimatedOpacity::new(light, quick, row.picture.clone()))
        });
        let pictures = ClipRRect::new(10.0, Stack::new(pictures));
        let pictures = SizedBox::new()
            .width(self.picture.width)
            .height(self.picture.height)
            .child(pictures);
        let from = Offset::new(
            at.x - self.picture.width / 2.0,
            at.y - self.picture.height / 2.0,
        );
        let pictures = Widget::from(IgnorePointer::new(ExcludeSemantics::new(pictures)));
        let moving = glide(from, from, Duration::from_millis(180), move |from| {
            Transform::translation(from, pictures.clone()).into()
        });
        Positioned::new(moving).left(0.0).top(0.0).into()
    }

    fn build(&self, over: &Shown, last: &Rc<Cell<Offset>>) -> Widget {
        let mut parts: Vec<Widget> = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            if index > 0 {
                parts.push(Separator::horizontal().into());
            }
            parts.push(self.row(index, row, over));
        }
        let rows: Widget = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into();
        let (own, over, last) = (self.clone(), over.clone(), last.clone());
        following(move |at| {
            // It fades out where it was last.
            let at = at.unwrap_or_else(|| last.get());
            last.set(at);
            let pictures = own.float(at, over.get());
            Stack::new([rows.clone(), pictures])
                .clip_behavior(Clip::None)
                .into()
        })
    }
}

impl From<ImageReveal> for Widget {
    fn from(value: ImageReveal) -> Self {
        Self::with_mounted_value(
            || (Shown::default(), Rc::new(Cell::new(Offset::ZERO))),
            move |(over, last), _| value.build(over, last),
        )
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
