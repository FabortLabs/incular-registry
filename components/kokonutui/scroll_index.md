# Scroll index

Ticks beside a long text, one for each heading, which swell near the pointer and lead to their headings.

```sh
cargo incular add kokonutui/scroll_index
```

- Works with incular 0.1.6
- Also adds: letters, motion, pointer, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    kokonutui::scroll_index::{IndexPart, ScrollIndex},
    theme::Theme,
};
use incular::prelude::*;

const PARTS: [(&str, &str); 6] = [
    (
        "Flour",
        "Strong flour holds the gas. Swap a fifth of it for rye if you like a darker crumb and a bread that keeps for longer.",
    ),
    (
        "Water",
        "Seventy parts to a hundred of flour. More of it makes larger holes, and a dough that is harder to shape.",
    ),
    (
        "Salt",
        "Two parts to a hundred. It slows the yeast down, so add it once the dough has rested for half an hour.",
    ),
    (
        "Time",
        "A night in the fridge does more for the taste than any kneading. The dough is ready when it has doubled.",
    ),
    (
        "Shape",
        "Pull the edges to the middle, turn it over, and drag it towards you until the skin is tight.",
    ),
    (
        "Heat",
        "As hot as the oven goes, with a lid for the first twenty minutes. Then take the lid off for the crust.",
    ),
];

pub fn preview() -> Widget {
    let parts = PARTS.map(|(title, text)| {
        let text = Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            Text::new(text).style(Theme::text(color)).into()
        });
        IndexPart::new(title, 110.0, text)
    });
    SizedBox::new()
        .width(400.0)
        .height(280.0)
        .child(ScrollIndex::new(parts))
        .into()
}
```

## ui/kokonutui/scroll_index.rs

```rust
//! Ticks beside a long text, one for each heading, which swell near the
//! pointer and lead to their headings.

use super::super::{
    letters::position, motion::glide, pointer::following, pressable::Pressable,
    scroll_area::ScrollArea, theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A part of the text.
#[derive(Clone)]
pub struct IndexPart {
    title: String,
    content: Widget,
    height: f32,
}

impl IndexPart {
    /// The `content` is given exactly `height`.
    #[must_use]
    pub fn new(title: impl Into<String>, height: f32, content: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            content: content.into(),
            height,
        }
    }
}

/// It fills its parent, which must be bounded.
#[derive(Clone)]
pub struct ScrollIndex {
    parts: Rc<[IndexPart]>,
}

const RAIL: f32 = 44.0;
const TICK: f32 = 24.0;
/// The height of a heading.
const HEAD: f32 = 44.0;

impl ScrollIndex {
    #[must_use]
    pub fn new(parts: impl IntoIterator<Item = IndexPart>) -> Self {
        Self {
            parts: parts.into_iter().collect(),
        }
    }

    fn start(&self, index: usize) -> f32 {
        let before = self.parts.iter().take(index);
        before.map(|part| HEAD + part.height).sum()
    }

    /// The part being read.
    fn read(&self, scroll: &ScrollController) -> usize {
        let (at, most) = (scroll.offset(), scroll.max_offset());
        // The last parts may be too short to be on top.
        if most > 0.0 && at >= most - 1.0 {
            return self.parts.len().saturating_sub(1);
        }
        let mut parts = (0..self.parts.len()).rev();
        let here = parts.find(|index| self.start(*index) <= at + HEAD / 2.0);
        here.unwrap_or(0)
    }

    fn rail(&self, scroll: &ScrollController) -> Widget {
        let (value, scroll) = (self.clone(), scroll.clone());
        following(move |pointer| {
            let here = value.read(&scroll);
            let ticks = value.parts.iter().enumerate().map(|(index, part)| {
                let middle = (position(index) + 0.5) * TICK;
                let near = pointer.map_or(0.0, |at| {
                    let far = (at.y - middle) / 30.0;
                    (-far * far).exp()
                });
                let long = near.mul_add(18.0, if index == here { 18.0 } else { 10.0 });
                let (go, to) = (scroll.clone(), value.start(index));
                let tick = Pressable::new(part.title.clone(), move |theme, state| {
                    let color = if index == here || state.hovered {
                        theme.foreground
                    } else {
                        theme.input
                    };
                    let tick = glide(long, long, Duration::from_millis(120), move |long: f32| {
                        let line = Container::new().width(long).height(2.0).color(color);
                        Align::new(Alignment::CENTER_RIGHT, line).into()
                    });
                    SizedBox::new().width(RAIL).height(TICK).child(tick).into()
                })
                .semantics(move |semantics| semantics.selected(index == here))
                .on_press(move || {
                    let most = go.max_offset();
                    go.animate_to(to.min(most), Duration::from_millis(400), Curve::EaseInOut);
                });
                Widget::from(tick)
            });
            Column::new(ticks).main_axis_size(MainAxisSize::Min).into()
        })
    }

    fn build(&self, scroll: &ScrollController, theme: &Theme) -> Widget {
        let parts = self.parts.iter().flat_map(|part| {
            let title = Text::new(part.title.clone()).style(Theme::title(theme.foreground));
            let title = Semantics::new(title).header(true);
            let title = Align::new(Alignment::CENTER_LEFT, title);
            [
                SizedBox::new().height(HEAD).child(title),
                SizedBox::new()
                    .height(part.height)
                    .child(part.content.clone()),
            ]
        });
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let parts = ScrollArea::new(parts).controller(scroll.clone());
        Row::new([
            Widget::from(Expanded::new(parts)),
            Center::new(self.rail(scroll)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
    }
}

impl From<ScrollIndex> for Widget {
    fn from(value: ScrollIndex) -> Self {
        Self::with_mounted_value(ScrollController::new, move |scroll, context| {
            value.build(scroll, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
