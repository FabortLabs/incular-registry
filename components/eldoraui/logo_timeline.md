# Logo timeline

Names that travel along dashed rows, each at its own pace.

```sh
cargo incular add eldoraui/logo_timeline
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/hovering, motion, theme

## Usage

```rust
use crate::ui::{
    eldoraui::logo_timeline::{LogoTimeline, Traveller},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    example(false)
}

/// Only while the pointer is here
pub fn on_hover() -> Widget {
    example(true)
}

fn example(on_hover: bool) -> Widget {
    let stops = [
        ("Harbour", 0, 0.3, lucide::HOUSE),
        ("Post", 0, 0.8, lucide::SEND),
        ("Library", 1, 0.55, lucide::BOOK_OPEN),
        ("Museum", 1, 0.1, lucide::PALETTE),
        ("Market", 2, 0.4, lucide::SHOPPING_CART),
        ("Launch pad", 2, 0.9, lucide::ROCKET),
    ];
    let stops = stops.map(|(name, row, start, icon)| {
        Traveller::new(name, row, start, move |color| vector(icon, 16.0, color))
    });
    LogoTimeline::new("All over town", stops)
        .on_hover(on_hover)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/house icons/lucide/palette icons/lucide/rocket icons/lucide/send icons/lucide/shopping-cart`

## Examples

### Only while the pointer is here

```rust
use crate::ui::{
    eldoraui::logo_timeline::{LogoTimeline, Traveller},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn on_hover() -> Widget {
    example(true)
}

fn example(on_hover: bool) -> Widget {
    let stops = [
        ("Harbour", 0, 0.3, lucide::HOUSE),
        ("Post", 0, 0.8, lucide::SEND),
        ("Library", 1, 0.55, lucide::BOOK_OPEN),
        ("Museum", 1, 0.1, lucide::PALETTE),
        ("Market", 2, 0.4, lucide::SHOPPING_CART),
        ("Launch pad", 2, 0.9, lucide::ROCKET),
    ];
    let stops = stops.map(|(name, row, start, icon)| {
        Traveller::new(name, row, start, move |color| vector(icon, 16.0, color))
    });
    LogoTimeline::new("All over town", stops)
        .on_hover(on_hover)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/house icons/lucide/palette icons/lucide/rocket icons/lucide/send icons/lucide/shopping-cart`

## ui/eldoraui/logo_timeline.rs

```rust
//! Names that travel along dashed rows, each at its own pace.

use super::super::{
    drawing::{behind, dashes, fade, stroke},
    fancy::hovering::hovering,
    motion::Looping,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Traveller {
    label: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    row: usize,
    start: f32,
}

impl Traveller {
    /// `row` is counted from 0. `start` is the part of the way that it is
    /// ahead, from 0 to 1.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        row: usize,
        start: f32,
        icon: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            row,
            start,
        }
    }

    fn pill(&self, theme: &Theme) -> Widget {
        let line = Row::new([
            (self.icon)(theme.foreground),
            Text::new(self.label.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(999.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(line)
            .into()
    }
}

/// It is as wide as its parent.
#[derive(Clone)]
pub struct LogoTimeline {
    title: String,
    travellers: Rc<[Traveller]>,
    height: f32,
    period: Duration,
    on_hover: bool,
}

impl LogoTimeline {
    /// `title` is large and faint behind the rows.
    #[must_use]
    pub fn new(title: impl Into<String>, travellers: impl IntoIterator<Item = Traveller>) -> Self {
        Self {
            title: title.into(),
            travellers: travellers.into_iter().collect(),
            height: 56.0,
            period: Duration::from_secs(20),
            on_hover: false,
        }
    }

    /// The height of a row. Defaults to 56.
    #[must_use]
    pub fn row_height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// How long the way across takes. Defaults to 20 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// Whether they only move while the pointer is over them.
    #[must_use]
    pub fn on_hover(mut self, on_hover: bool) -> Self {
        self.on_hover = on_hover;
        self
    }

    fn row(&self, row: usize, theme: &Theme, paused: bool) -> Widget {
        let here = self.travellers.iter().filter(|who| who.row == row);
        let here: Vec<(f32, Widget)> = here.map(|who| (who.start, who.pill(theme))).collect();
        let (period, height) = (self.period, self.height);
        let moving = LayoutBuilder::new(move |_, room| {
            let (here, width) = (here.clone(), room.max_width());
            Looping::new(period, move |phase| {
                let here = here.iter().map(|(start, pill)| {
                    let along = (phase + start).fract();
                    // It starts and ends wholly outside.
                    let pill =
                        FractionalTranslation::new(Offset::new(along - 1.0, -0.5), pill.clone());
                    Positioned::new(pill).left(along * width).top(height / 2.0)
                });
                Stack::new(here).clip_behavior(Clip::HardEdge).into()
            })
            .paused(paused)
            .into()
        });
        let row = SizedBox::new().height(height).child(moving);
        behind(row, theme.border, |color, canvas, size| {
            let y = size.height / 2.0;
            let line = [Offset::new(0.0, y), Offset::new(size.width, y)];
            for [from, to] in dashes(&line, 3.0, 9.0) {
                canvas.draw_line(from, to, &stroke(*color, 2.0));
            }
        })
    }

    fn build(&self, theme: &Theme, paused: bool) -> Widget {
        let count = self.travellers.iter().map(|who| who.row + 1).max();
        let rows = (0..count.unwrap_or(0)).map(|row| self.row(row, theme, paused));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let faint = fade(theme.foreground, 0.12);
        let title = Text::new(self.title.clone())
            .style(Theme::title(faint).font_size(36.0))
            .align(TextAlign::Center);
        Stack::new([
            Widget::from(Positioned::fill(Center::new(title))),
            rows.into(),
        ])
        .into()
    }
}

impl From<LogoTimeline> for Widget {
    fn from(value: LogoTimeline) -> Self {
        Builder::new(move |context| {
            let (own, theme) = (value.clone(), Theme::of(context));
            hovering(move |changes| {
                let away = changes.is_multiple_of(2);
                own.build(&theme, own.on_hover && away)
            })
        })
        .into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
