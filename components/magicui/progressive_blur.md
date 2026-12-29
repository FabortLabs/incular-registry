# Progressive blur

Content that gets more and more blurred towards an edge.

```sh
cargo incular add magicui/progressive_blur
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{
    magicui::progressive_blur::ProgressiveBlur, scroll_area::ScrollArea, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = Builder::new(|context| {
        let style = Theme::text(Theme::of(context).foreground);
        let line = |number: u8| Text::new(format!("Line {number} of many")).style(style.clone());
        Column::new((1..=30).map(line))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    });
    ProgressiveBlur::new(ScrollArea::new(lines))
        .height(120.0)
        .into()
}
```

## ui/magicui/progressive_blur.rs

```rust
//! Content that gets more and more blurred towards an edge.

use super::super::{drawing::fade, theme::Theme};
use incular::{
    painting::{GaussianBlur, GradientStops, LinearGradient},
    prelude::*,
    widgets::BackdropFilter,
};

/// Laid over the end of something that scrolls, it says that there is more.
/// The pointer goes through it.
#[derive(Clone)]
pub struct ProgressiveBlur {
    child: Widget,
    height: f32,
    blur: f32,
    top: bool,
}

impl ProgressiveBlur {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            height: 96.0,
            blur: 12.0,
            top: false,
        }
    }

    /// How far from the edge the blur starts.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The blur at the edge.
    #[must_use]
    pub fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// Blurs the upper edge, not the lower one.
    #[must_use]
    pub fn top(mut self, top: bool) -> Self {
        self.top = top;
        self
    }
}

/// The blur gets stronger in this many steps.
const STEPS: u8 = 8;

impl From<ProgressiveBlur> for Widget {
    fn from(value: ProgressiveBlur) -> Self {
        Builder::new(move |context| {
            let page = Theme::of(context).background;
            let at_edge = |band: Self, away: f32, height: f32| {
                let band = Positioned::new(IgnorePointer::new(band))
                    .left(0.0)
                    .right(0.0)
                    .height(height);
                if value.top {
                    band.top(away)
                } else {
                    band.bottom(away)
                }
            };
            let each = value.height / f32::from(STEPS);
            let bands = (0..STEPS).map(|step| {
                let share = f32::from(STEPS - step) / f32::from(STEPS);
                let blur = value.blur * share * share;
                let blur = GaussianBlur::new(blur, blur);
                let band = ClipRect::new(BackdropFilter::new(blur, SizedBox::expand()));
                at_edge(band.into(), f32::from(step) * each, each).into()
            });
            // Towards the page, so that the edge itself is not seen.
            let (from, to) = if value.top {
                (value.height, 0.0)
            } else {
                (0.0, value.height)
            };
            let veil = LinearGradient::new(
                Offset::new(0.0, from),
                Offset::new(0.0, to),
                GradientStops::even(&[fade(page, 0.0), fade(page, 0.7)]),
            );
            let veil = Container::new().background(veil).into();
            let veil = at_edge(veil, 0.0, value.height).into();
            let layers = std::iter::once(value.child.clone())
                .chain(bands)
                .chain([veil]);
            ClipRect::new(Stack::new(layers.collect::<Vec<Self>>())).into()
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
