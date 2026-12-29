# Storage scan

What fills a disk, in a bar whose parts can be cleaned up.

```sh
cargo incular add smoothui/storage_scan
```

- Works with incular 0.1.6
- Also adds: button, motion, pointer, theme

## Usage

```rust
use crate::ui::smoothui::storage_scan::{StorageItem, StorageScan};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                StorageItem::new("Photos", 148.0, Color::rgba(59, 130, 246, 255)),
                StorageItem::new("Apps", 92.5, Color::rgba(16, 185, 129, 255)),
                StorageItem::new("System", 41.0, Color::rgba(139, 92, 246, 255)),
                StorageItem::new("Downloads", 36.2, Color::rgba(245, 158, 11, 255)).clearable(),
                StorageItem::new("Bin", 18.4, Color::rgba(236, 72, 153, 255)).clearable(),
            ])
        },
        |items, _| {
            let clear = items.clone();
            StorageScan::new("This computer", 512.0, items.get(), move |index| {
                clear.update(|items| {
                    items.remove(index);
                });
            })
            .into()
        },
    )
}
```

## ui/smoothui/storage_scan.rs

```rust
//! What fills a disk, in a bar whose parts can be cleaned up.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    motion::glide,
    pointer::Shown,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// Something that takes room.
#[derive(Clone, Debug, PartialEq)]
pub struct StorageItem {
    pub label: String,
    pub size: f32,
    pub color: Color,
    /// Whether it can be cleaned up.
    pub clearable: bool,
}

impl StorageItem {
    #[must_use]
    pub fn new(label: impl Into<String>, size: f32, color: Color) -> Self {
        Self {
            label: label.into(),
            size,
            color,
            clearable: false,
        }
    }

    /// It can be cleaned up.
    #[must_use]
    pub const fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }
}

type OnClear = Rc<dyn Fn(usize)>;

/// `on_clear` is told which item to clean up: give the others afterwards.
#[derive(Clone)]
pub struct StorageScan {
    label: String,
    capacity: f32,
    unit: String,
    items: Rc<[StorageItem]>,
    on_clear: OnClear,
}

impl StorageScan {
    /// The sizes of the `items` are in the same unit as the `capacity`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        capacity: f32,
        items: impl IntoIterator<Item = StorageItem>,
        on_clear: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            capacity,
            unit: "GB".to_owned(),
            items: items.into_iter().collect(),
            on_clear: Rc::new(on_clear),
        }
    }

    /// Defaults to "GB".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    fn amount(&self, size: f32) -> String {
        let decimals = usize::from(size < 100.0 && size.fract() > 0.05);
        format!("{size:.decimals$} {}", self.unit)
    }

    fn bar(&self, at: &Shown, theme: &Theme) -> Widget {
        let shown = at.get();
        let ground = theme.muted;
        let (value, at) = (self.clone(), at.clone());
        let bar = LayoutBuilder::new(move |_, room| {
            let unit = room.max_width() / value.capacity.max(f32::EPSILON);
            let parts = value.items.iter().enumerate().map(|(index, item)| {
                let color = item.color;
                let color = if shown.is_none_or(|shown| shown == index) {
                    color
                } else {
                    mix(ground, color, 35)
                };
                let wide = item.size * unit;
                let part = glide(0.0, wide, Duration::from_millis(500), move |wide: f32| {
                    let part = Container::new().color(color).height(28.0);
                    let part = part.width((wide - 2.0).max(1.0));
                    Padding::new(EdgeInsets::only(0.0, 0.0, 2.0_f32.min(wide), 0.0), part).into()
                });
                let part = KeyedSubtree::new(ValueKey::new(item.label.clone()), part);
                at.watch(index, part)
            });
            let parts = Row::new(parts).main_axis_size(MainAxisSize::Min);
            let parts = Stack::new([Positioned::new(parts).left(0.0).top(0.0)]);
            Container::new().color(ground).child(parts).into()
        });
        let bar = SizedBox::new().height(28.0).child(bar);
        ClipRRect::new(BorderRadius::circular(8.0), bar).into()
    }

    fn row(&self, index: usize, at: &Shown, theme: &Theme) -> Widget {
        let item = &self.items[index];
        let dot = Container::new().width(10.0).height(10.0).decoration(
            BoxDecoration::new()
                .color(item.color)
                .border_radius(BorderRadius::circular(3.0)),
        );
        let label = Text::new(item.label.clone()).style(Theme::text(theme.foreground));
        let size = Text::new(self.amount(item.size)).style(Theme::small(theme.muted_foreground));
        let clear = self.on_clear.clone();
        let clear = item.clearable.then(|| {
            Button::new("Clean up")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || clear(index))
        });
        let row = [dot.into(), Expanded::new(label).into(), Widget::from(size)];
        let row = Row::new(row.into_iter().chain(clear.map(Into::into))).spacing(10.0);
        let fill = if at.get() == Some(index) {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        let row = Container::new()
            .height(40.0)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row);
        at.watch(index, row)
    }

    fn build(&self, at: &Shown, theme: &Theme) -> Widget {
        let used: f32 = self.items.iter().map(|item| item.size).sum();
        let title = Text::new(self.label.clone()).style(Theme::label(theme.foreground));
        let free = self.amount((self.capacity - used).max(0.0));
        let said = format!("{} used, {free} free", self.amount(used));
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let said = Semantics::new(said).live_region(true);
        let head = Row::new([Widget::from(Expanded::new(title)), said.into()]);
        let rows = (0..self.items.len()).map(|index| self.row(index, at, theme));
        let rows = Column::new(rows).main_axis_size(MainAxisSize::Min);
        let bar = ExcludeSemantics::new(self.bar(at, theme));
        Column::new([Widget::from(head), bar.into(), rows.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0)
            .into()
    }
}

impl From<StorageScan> for Widget {
    fn from(value: StorageScan) -> Self {
        Self::with_mounted_value(Shown::default, move |at, context| {
            value.build(at, &Theme::of(context))
        })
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
