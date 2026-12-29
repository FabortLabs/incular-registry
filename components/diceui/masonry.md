# Masonry

Columns of things with different heights, without gaps.

```sh
cargo incular add diceui/masonry
```

- Works with incular 0.1.6

## Usage

```rust
use crate::ui::{diceui::masonry::Masonry, theme::Theme};
use incular::prelude::*;

fn tiles() -> impl Iterator<Item = (f32, Widget)> {
    let heights = [1.2, 0.8, 1.5, 0.6, 1.0, 1.3, 0.7, 0.9];
    (1..).zip(heights).map(|(number, height)| {
        let tile = Builder::new(move |context| {
            let theme = Theme::of(context);
            Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(format!("{number}")).style(Theme::title(theme.muted_foreground)))
                .into()
        });
        (height, tile.into())
    })
}

pub fn preview() -> Widget {
    let masonry = Masonry::new(tiles()).column(90.0);
    SizedBox::new().width(400.0).child(masonry).into()
}
```

## Examples

### Narrow

The same tiles get fewer columns.

```rust
use crate::ui::{diceui::masonry::Masonry, theme::Theme};
use incular::prelude::*;

fn tiles() -> impl Iterator<Item = (f32, Widget)> {
    let heights = [1.2, 0.8, 1.5, 0.6, 1.0, 1.3, 0.7, 0.9];
    (1..).zip(heights).map(|(number, height)| {
        let tile = Builder::new(move |context| {
            let theme = Theme::of(context);
            Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(format!("{number}")).style(Theme::title(theme.muted_foreground)))
                .into()
        });
        (height, tile.into())
    })
}

pub fn narrow() -> Widget {
    let masonry = Masonry::new(tiles()).column(90.0).gap(8.0);
    SizedBox::new().width(200.0).child(masonry).into()
}
```

## ui/diceui/masonry.rs

```rust
//! Columns of things with different heights, without gaps.

use incular::prelude::*;

/// Each thing goes to the column that is the shortest so far. That needs their
/// heights, so you say how high each is for a width.
#[derive(Clone)]
pub struct Masonry {
    items: Vec<(f32, Widget)>,
    column: f32,
    gap: f32,
}

impl Masonry {
    /// `items` have the height of each for a width of 1: 1.5 for a picture
    /// that is half as high again as it is wide.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = (f32, Widget)>) -> Self {
        Self {
            items: items.into_iter().collect(),
            column: 160.0,
            gap: 12.0,
        }
    }

    /// The least width of a column. There are as many as have room.
    #[must_use]
    pub fn column(mut self, width: f32) -> Self {
        self.column = width.max(1.0);
        self
    }

    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    fn build(&self, width: f32) -> Widget {
        let fits = |count: &u8| {
            let count = f32::from(*count);
            count.mul_add(self.column, (count - 1.0) * self.gap) <= width
        };
        let count = (1..=24).rev().find(fits).unwrap_or(1);
        let each = (f32::from(count) - 1.0).mul_add(-self.gap, width) / f32::from(count);
        let mut columns: Vec<(f32, Vec<Widget>)> = (0..count).map(|_| (0.0, Vec::new())).collect();
        for (height, item) in &self.items {
            let height = height * each;
            // The first of those that are the shortest.
            let shortest = columns.iter_mut().min_by(|(a, _), (b, _)| a.total_cmp(b));
            if let Some((filled, column)) = shortest {
                *filled += height + self.gap;
                column.push(SizedBox::new().height(height).child(item.clone()).into());
            }
        }
        let columns = columns.into_iter().map(|(_, column)| {
            let column = Column::new(column)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(self.gap);
            SizedBox::new().width(each).child(column)
        });
        Row::new(columns.collect::<Vec<SizedBox>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(self.gap)
            .into()
    }
}

impl From<Masonry> for Widget {
    fn from(value: Masonry) -> Self {
        LayoutBuilder::new(move |_, constraints| value.build(constraints.max_width())).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
