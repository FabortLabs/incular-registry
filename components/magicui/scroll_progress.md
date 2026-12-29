# Scroll progress

A line that says how far a page is scrolled.

```sh
cargo incular add magicui/scroll_progress
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{
    magicui::scroll_progress::ScrollProgress, scroll_area::ScrollArea, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, context| {
        let style = Theme::text(Theme::of(context).foreground);
        let line = |number: u8| Text::new(format!("Line {number} of many")).style(style.clone());
        let lines = Column::new((1..=40).map(line))
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        let page = ScrollArea::new(lines).controller(scroll.clone());
        Column::new([
            Widget::from(ScrollProgress::new(scroll.clone()).height(4.0)),
            SizedBox::new().height(240.0).child(page).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .into()
    })
}
```

## ui/magicui/scroll_progress.rs

```rust
//! A line that says how far a page is scrolled.

use super::super::{drawing::filling, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

/// Put it above the page, or over it in a `Stack`.
#[derive(Clone)]
pub struct ScrollProgress {
    scroll: ScrollController,
    height: f32,
    colors: [Color; 3],
}

impl ScrollProgress {
    /// `scroll` belongs to the page.
    #[must_use]
    pub fn new(scroll: ScrollController) -> Self {
        Self {
            scroll,
            height: 3.0,
            colors: [hex(0xa9_7c_f8), hex(0xf3_8c_b8), hex(0xfd_cc_92)],
        }
    }

    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The colours, from the start of the line to its end.
    #[must_use]
    pub fn colors(mut self, start: Color, middle: Color, end: Color) -> Self {
        self.colors = [start, middle, end];
        self
    }
}

#[derive(PartialEq)]
struct Line {
    done: f32,
    colors: [Color; 3],
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    let colors = LinearGradient::new(
        Offset::ZERO,
        Offset::new(size.width, 0.0),
        GradientStops::even(&line.colors),
    );
    let done = Rect::from_origin_size(Offset::ZERO, Size::new(size.width * line.done, size.height));
    canvas.draw_rect(done, &Paint::new().brush(colors));
}

impl From<ScrollProgress> for Widget {
    fn from(value: ScrollProgress) -> Self {
        let height = value.height;
        let line = Builder::new(move |_| {
            let end = value.scroll.max_offset();
            let done = if end > 0.0 {
                (value.scroll.offset() / end).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let line = Line {
                done,
                colors: value.colors,
            };
            Semantics::new(filling(line, draw))
                .role(SemanticRole::ProgressBar)
                .label("Read")
                .value(format!("{:.0}%", done * 100.0))
                .into()
        });
        SizedBox::new().height(height).child(line).into()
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
