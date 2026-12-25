# Scroller

Content that fades out where there is more of it to scroll to.

```sh
cargo incular add diceui/scroller
```

- Works with incular 0.1.6
- Also adds: button, drawing, icon, scroll_area

## Usage

```rust
use crate::ui::{diceui::scroller::Scroller, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = Builder::new(|context| {
        let theme = Theme::of(context);
        let lines = (1..=20).map(|number| {
            Text::new(format!("Line {number} of a long list")).style(Theme::text(theme.foreground))
        });
        Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    });
    SizedBox::new()
        .width(260.0)
        .height(220.0)
        .child(Scroller::new(lines))
        .into()
}
```

## Examples

### Sideways, with buttons

```rust
use crate::ui::{badge::Badge, diceui::scroller::Scroller};
use incular::prelude::*;

pub fn buttons() -> Widget {
    let tags = [
        "Architecture",
        "Books",
        "Cinema",
        "Dance",
        "Engineering",
        "Film",
        "Gardening",
        "History",
    ];
    let tags = Row::new(tags.map(Badge::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
    SizedBox::new()
        .width(340.0)
        .height(48.0)
        .child(Scroller::new(Center::new(tags)).horizontal().buttons())
        .into()
}
```

## ui/diceui/scroller.rs

```rust
//! Content that fades out where there is more of it to scroll to.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    scroll_area::ScrollArea,
};
use incular::{
    painting::{BlendMode, GradientStops, LinearGradient},
    prelude::*,
    widgets::ShaderMask,
};

/// Its parent must bound its height, or its width when it is horizontal.
#[derive(Clone)]
pub struct Scroller {
    child: Widget,
    fade: f32,
    horizontal: bool,
    buttons: bool,
}

impl Scroller {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            fade: 40.0,
            horizontal: false,
            buttons: false,
        }
    }

    /// How long the fading part is.
    #[must_use]
    pub fn fade(mut self, length: f32) -> Self {
        self.fade = length;
        self
    }

    #[must_use]
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Adds a button at each end that has more.
    #[must_use]
    pub fn buttons(mut self) -> Self {
        self.buttons = true;
        self
    }

    fn button(&self, scroll: &ScrollController, forward: bool) -> Widget {
        let glyph = match (self.horizontal, forward) {
            (true, false) => Glyph::ChevronLeft,
            (true, true) => Glyph::ChevronRight,
            (false, false) => Glyph::ChevronUp,
            (false, true) => Glyph::ChevronDown,
        };
        let scroll = scroll.clone();
        let label = if forward { "Scroll on" } else { "Scroll back" };
        let button = Button::icon(label, move |color| icon(glyph, 14.0, color))
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                let page = scroll.viewport_extent() * 0.8;
                let by = if forward { page } else { -page };
                let to = (scroll.offset() + by).clamp(0.0, scroll.max_offset());
                scroll.jump_to(to);
            });
        // Those who use the keyboard scroll the content itself.
        let place = match (self.horizontal, forward) {
            (true, false) => Alignment::CENTER_LEFT,
            (true, true) => Alignment::CENTER_RIGHT,
            (false, false) => Alignment::TOP_CENTER,
            (false, true) => Alignment::BOTTOM_CENTER,
        };
        Positioned::fill(Align::new(place, button)).into()
    }

    fn build(&self, scroll: &ScrollController) -> Widget {
        let mut area = ScrollArea::new(self.child.clone()).controller(scroll.clone());
        if self.horizontal {
            area = area.horizontal();
        }
        let (own, scroll) = (self.clone(), scroll.clone());
        let area: Widget = area.into();
        Builder::new(move |_| {
            let (before, after) = (scroll.offset(), scroll.max_offset() - scroll.offset());
            let (fade, horizontal) = (own.fade, own.horizontal);
            // It fades in over the first pixels, not at once.
            let shown = move |rest: f32| 1.0 - (rest / fade).clamp(0.0, 1.0);
            let ends = [shown(before), shown(after)];
            let faded = ShaderMask::new(
                move |bounds: Rect| mask(bounds.size, fade, horizontal, ends).into(),
                area.clone(),
            )
            .blend_mode(BlendMode::DstIn);
            let mut layers: Vec<Widget> = vec![faded.into()];
            if own.buttons {
                if before > 1.0 {
                    layers.push(own.button(&scroll, false));
                }
                if after > 1.0 {
                    layers.push(own.button(&scroll, true));
                }
            }
            Stack::new(layers).into()
        })
        .into()
    }
}

/// What is left of the content, from end to end.
fn mask(size: Size, fade: f32, horizontal: bool, ends: [f32; 2]) -> LinearGradient {
    let length = if horizontal { size.width } else { size.height };
    let to = if horizontal {
        Offset::new(length, 0.0)
    } else {
        Offset::new(0.0, length)
    };
    let part = (fade / length.max(1.0)).min(0.5);
    let light = |light: f32| super::super::drawing::fade(Color::BLACK, light);
    let stops = [
        (0.0, light(ends[0])),
        (part, light(1.0)),
        (1.0 - part, light(1.0)),
        (1.0, light(ends[1])),
    ];
    let stops = stops.map(|(offset, color)| GradientStop { offset, color });
    LinearGradient::new(Offset::ZERO, to, GradientStops::new(stops.to_vec()))
}

impl From<Scroller> for Widget {
    fn from(value: Scroller) -> Self {
        Self::with_mounted_value(ScrollController::new, move |scroll, _| value.build(scroll))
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
