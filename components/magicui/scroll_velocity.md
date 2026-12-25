# Scroll velocity

Bands of text that move faster while the page is scrolled.

```sh
cargo incular add magicui/scroll_velocity
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::{magicui::scroll_velocity::ScrollVelocity, scroll_area::ScrollArea};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, _| {
        let bands = ScrollVelocity::new(scroll.clone(), ["Scroll the page", "Faster and faster"]);
        let page = SizedBox::new().height(1200.0).child(Align::new(
            Alignment::TOP_CENTER,
            Padding::new(EdgeInsets::symmetric(0.0, 90.0), bands),
        ));
        SizedBox::new()
            .height(300.0)
            .child(ScrollArea::new(page).controller(scroll.clone()))
            .into()
    })
}
```

## ui/magicui/scroll_velocity.rs

```rust
//! Bands of text that move faster while the page is scrolled.

use super::super::{
    letters::{position, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{OverflowBox, OverflowBoxFit},
};
use std::{rc::Rc, time::Duration};

/// The bands take turns at going left and right.
#[derive(Clone)]
pub struct ScrollVelocity {
    scroll: ScrollController,
    lines: Rc<[String]>,
    size: f32,
    period: Duration,
    push: f32,
}

impl ScrollVelocity {
    /// `scroll` belongs to the page that the bands are on.
    #[must_use]
    pub fn new(
        scroll: ScrollController,
        lines: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            scroll,
            lines: lines.into_iter().map(Into::into).collect(),
            size: 40.0,
            period: Duration::from_secs(12),
            push: 1.5,
        }
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long a line takes to reach the place of the next one, when nobody
    /// scrolls.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// How far the bands move for each pixel scrolled.
    #[must_use]
    pub fn push(mut self, distance: f32) -> Self {
        self.push = distance;
        self
    }

    fn band(&self, line: &str, left: bool, style: &TextStyle) -> Widget {
        /// How often the line is on the band.
        const COPIES: u8 = 8;
        let copies = (0..COPIES).map(|_| Text::new(format!("{line}\u{a0}")).style(style.clone()));
        let strip: Widget = Row::new(copies).main_axis_size(MainAxisSize::Min).into();
        let (scroll, push) = (self.scroll.clone(), self.push);
        // About as wide as the line: a letter is half as wide as it is high.
        let width = position(line.chars().count() + 1) * style.size * 0.55;
        let moving = Looping::new(self.period, move |phase| {
            let pushed = scroll.offset() * push / width;
            let moved = (phase + pushed).rem_euclid(1.0);
            let moved = if left { moved } else { 1.0 - moved };
            let offset = Offset::new(-moved / f32::from(COPIES), 0.0);
            FractionalTranslation::new(offset, strip.clone()).into()
        });
        let loose = OverflowBox::new(moving)
            .fit(OverflowBoxFit::DeferToChild)
            .alignment(Alignment::CENTER_LEFT)
            .min_width(0.0)
            .max_width(f32::INFINITY);
        spoken(line, ClipRect::new(loose))
    }
}

impl From<ScrollVelocity> for Widget {
    fn from(value: ScrollVelocity) -> Self {
        Builder::new(move |context| {
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(Theme::of(context).foreground);
            let bands = value
                .lines
                .iter()
                .enumerate()
                .map(|(index, line)| value.band(line, index % 2 == 0, &style));
            Column::new(bands.collect::<Vec<Self>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        })
        .into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
