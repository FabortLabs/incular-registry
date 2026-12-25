# Pinned list

A list whose rows move to the top when they are pinned.

```sh
cargo incular add smoothui/pinned_list
```

- Works with incular 0.1.6
- Also adds: letters, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::pinned_list::{PinItem, PinnedList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        PinItem::new("Harbour", "12 boats"),
        PinItem::new("Workshop", "3 people"),
        PinItem::new("Kitchen", "Closed today"),
        PinItem::new("Library", "Open until six"),
    ];
    let list = PinnedList::new(items, Signal::new(vec![2])).most(3);
    SizedBox::new().width(340.0).child(list).into()
}
```

## ui/smoothui/pinned_list.rs

```rust
//! A list whose rows move to the top when they are pinned.

use super::super::{
    letters::position,
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{AnimatedPositioned, KeyedSubtree, ValueKey},
};
use std::{f32::consts::FRAC_PI_4, rc::Rc, time::Duration};

const ROW: f32 = 56.0;
const GAP: f32 = 6.0;
const HEAD: f32 = 28.0;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PinItem {
    pub title: String,
    pub about: String,
}

impl PinItem {
    #[must_use]
    pub fn new(title: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
        }
    }
}

/// The pinned items are a signal you own, as places counted from 0. The list
/// is as wide as its parent.
#[derive(Clone)]
pub struct PinnedList {
    items: Rc<[PinItem]>,
    pinned: Signal<Vec<usize>>,
    most: usize,
}

impl PinnedList {
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = PinItem>, pinned: Signal<Vec<usize>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            pinned,
            most: 5,
        }
    }

    /// How many can be pinned at once. Defaults to 5.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    fn row(&self, index: usize, pinned: bool, full: bool) -> Pressable {
        let item = self.items[index].clone();
        let signal = self.pinned.clone();
        let label = item.title.clone();
        Pressable::new(label, move |theme, state| {
            draw(theme, &item, pinned, state.hovered && state.enabled)
        })
        .enabled(pinned || !full)
        .semantics(move |semantics| semantics.toggled(pinned))
        .on_press(move || {
            signal.update(|places| {
                if pinned {
                    places.retain(|place| *place != index);
                } else {
                    places.push(index);
                }
            });
        })
    }

    fn build(&self, theme: &Theme) -> Widget {
        let pinned = self.pinned.get();
        let count = self.items.len();
        let on = |index: &usize| pinned.contains(index);
        let above: Vec<usize> = (0..count).filter(on).collect();
        let full = above.len() >= self.most;
        let head = |text: &str| {
            Text::new(text)
                .style(Theme::small(theme.muted_foreground).font_weight(FontWeight::W600))
        };
        let move_time = Duration::from_millis(320);
        // The heads take room even when nothing is under them.
        let lower = position(above.len().max(1)).mul_add(ROW + GAP, HEAD);
        let none = if above.is_empty() { 1.0 } else { 0.0 };
        let hint =
            Text::new("Press an item to keep it here.").style(Theme::text(theme.muted_foreground));
        let mut layers: Vec<Widget> = vec![
            Positioned::new(head("Pinned")).left(4.0).top(4.0).into(),
            Positioned::new(Opacity::new(none, hint))
                .left(12.0)
                .top(HEAD + 18.0)
                .into(),
            AnimatedPositioned::new(move_time, head("All"))
                .left(4.0)
                .top(lower + 4.0)
                .into(),
        ];
        let (mut up, mut down) = (0, 0);
        for index in 0..count {
            let there = on(&index);
            let (place, start) = if there {
                (&mut up, HEAD)
            } else {
                (&mut down, lower + HEAD)
            };
            let top = position(*place).mul_add(ROW + GAP, start);
            *place += 1;
            let row = SizedBox::new()
                .height(ROW)
                .child(self.row(index, there, full));
            let row = AnimatedPositioned::new(move_time, row)
                .left(0.0)
                .right(0.0)
                .top(top);
            layers.push(KeyedSubtree::new(ValueKey::new(index), row).into());
        }
        let height = position(down).mul_add(ROW + GAP, lower + HEAD);
        SizedBox::new()
            .width(f32::INFINITY)
            .height(height)
            .child(Stack::new(layers))
            .into()
    }
}

fn draw(theme: &Theme, item: &PinItem, pinned: bool, hovered: bool) -> Widget {
    let line = |text: &str, style| {
        Text::new(text)
            .style(style)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
    };
    let texts = Column::new([
        line(&item.title, Theme::label(theme.card_foreground)),
        line(&item.about, Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start);
    let color = if pinned || hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let turn = if pinned { 0.0 } else { FRAC_PI_4 };
    let pin = glide(turn, turn, Duration::from_millis(200), move |turn: f32| {
        Transform::rotation(turn, mark(Mark::Pin, 16.0, color)).into()
    });
    let edge = if pinned || hovered {
        theme.input
    } else {
        theme.border
    };
    let mut frame = BoxDecoration::new()
        .color(if pinned { theme.card } else { theme.background })
        .border(Border::new(1.0, edge))
        .border_radius(BorderRadius::circular(theme.radius));
    if pinned {
        frame = frame.box_shadow(Theme::elevation());
    }
    let row = Row::new([Widget::from(Expanded::new(texts)), pin]).spacing(12.0);
    Container::new()
        .height(ROW)
        .padding(EdgeInsets::symmetric(14.0, 0.0))
        .decoration(frame)
        .child(row)
        .into()
}

impl From<PinnedList> for Widget {
    fn from(value: PinnedList) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
