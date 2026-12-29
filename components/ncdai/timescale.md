# Timescale

Events in a row along a dashed line, the latest in view at first.

```sh
cargo incular add ncdai/timescale
```

- Works with incular 0.1.6
- Also adds: drawing, letters, scroll_area, theme

## Usage

```rust
use crate::ui::ncdai::timescale::{Moment, Timescale};
use incular::prelude::*;

pub fn preview() -> Widget {
    let moments = [
        Moment::new("2019", "First sketch", "Drawn on the back of a ticket."),
        Moment::new(
            "2021",
            "First release",
            "Ten people used it, and wrote back.",
        ),
        Moment::new("2023", "A real office", "With a window and a plant."),
        Moment::new("2025", "Version 3", "Faster, smaller and calmer."),
    ];
    SizedBox::new()
        .width(440.0)
        .child(Timescale::new("History", moments))
        .into()
}
```

## ui/ncdai/timescale.rs

```rust
//! Events in a row along a dashed line, the latest in view at first.

use super::super::{drawing::behind, letters::position, scroll_area::ScrollArea, theme::Theme};
use incular::prelude::*;

/// Something that happened.
#[derive(Clone, Debug)]
pub struct Moment {
    when: String,
    title: String,
    text: String,
}

impl Moment {
    /// `when` is written as is, such as "2024" or "May".
    #[must_use]
    pub fn new(when: impl Into<String>, title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            when: when.into(),
            title: title.into(),
            text: text.into(),
        }
    }
}

/// How wide each event is.
const WIDTH: f32 = 180.0;
/// How far down the line is.
const LINE: f32 = 34.0;

#[derive(Clone, Debug)]
pub struct Timescale {
    label: String,
    moments: Vec<Moment>,
    height: f32,
}

impl Timescale {
    /// `label` is the accessible name; the oldest of `moments` comes first.
    #[must_use]
    pub fn new(label: impl Into<String>, moments: impl IntoIterator<Item = Moment>) -> Self {
        Self {
            label: label.into(),
            moments: moments.into_iter().collect(),
            height: 150.0,
        }
    }

    /// The height, which must leave room for the longest text.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, scroll: &ScrollController, theme: &Theme) -> Widget {
        let moments = self.moments.iter().map(|moment| moment.build(theme));
        let row = Row::new(moments)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let row = SizedBox::new()
            .width(position(self.moments.len()) * WIDTH)
            .height(self.height)
            .child(row);
        let line = behind(row, theme.border, |color, canvas, size| {
            let dashes = (0..u16::MAX).map(|index| f32::from(index) * 8.0);
            for x in dashes.take_while(|x| *x < size.width) {
                let dash = Rect::from_origin_size(Offset::new(x, LINE), Size::new(4.0, 1.0));
                canvas.draw_rect(dash, &Paint::new().color(*color));
            }
        });
        let scrolled = ScrollArea::new(line)
            .horizontal()
            .controller(scroll.clone());
        Semantics::new(SizedBox::new().height(self.height).child(scrolled))
            .role(SemanticRole::List)
            .label(self.label.clone())
            .into()
    }
}

impl Moment {
    fn build(&self, theme: &Theme) -> Widget {
        let dot = Container::new().width(9.0).height(9.0).decoration(
            BoxDecoration::new()
                .color(theme.foreground)
                .border(Border::new(2.0, theme.background))
                .border_radius(BorderRadius::circular(4.5)),
        );
        let quiet = Theme::small(theme.muted_foreground);
        let content = Column::new([
            SizedBox::new()
                .height(LINE - 4.0)
                .child(Text::new(self.when.clone()).style(quiet.clone()))
                .into(),
            Widget::from(dot),
            SizedBox::new().height(12.0).into(),
            Text::new(self.title.clone())
                .style(Theme::label(theme.foreground))
                .into(),
            SizedBox::new().height(4.0).into(),
            Text::new(self.text.clone()).style(quiet).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let content = Padding::new(EdgeInsetsDirectional::only(0.0, 0.0, 20.0, 0.0), content);
        Semantics::new(SizedBox::new().width(WIDTH).child(content))
            .role(SemanticRole::ListItem)
            .into()
    }
}

impl From<Timescale> for Widget {
    fn from(value: Timescale) -> Self {
        // Farther than it goes, so it starts at the end.
        let end = position(value.moments.len()) * WIDTH;
        Self::with_mounted_value(
            move || ScrollController::new().with_initial_scroll_offset(end),
            move |scroll, context| value.build(scroll, &Theme::of(context)),
        )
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
