# Loading carousel

Pictures with tips, to read while something loads.

```sh
cargo incular add cult/loading_carousel
```

- Works with incular 0.1.6
- Also adds: motion, theme

## Usage

```rust
use crate::ui::{
    cult::loading_carousel::{LoadingCarousel, Tip},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    let tips = [
        Tip::new(
            "Drag files onto the window to add them to a project.",
            picture(hex(0x3f_6f_b5)),
        ),
        Tip::new("Press / to search from anywhere.", picture(hex(0xb5_6a_3f))),
        Tip::new("Two people can edit at once.", picture(hex(0x3f_9a_6b))),
    ];
    SizedBox::new()
        .width(340.0)
        .child(LoadingCarousel::new(tips))
        .into()
}
```

## ui/cult/loading_carousel.rs

```rust
//! Pictures with tips, to read while something loads.

use super::super::{
    motion::{Looping, step},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Tip {
    text: String,
    picture: Widget,
}

impl Tip {
    #[must_use]
    pub fn new(text: impl Into<String>, picture: impl Into<Widget>) -> Self {
        Self {
            text: text.into(),
            picture: picture.into(),
        }
    }
}

/// Resting the pointer on it pauses it. With reduced motion it stays at the
/// first tip.
#[derive(Clone)]
pub struct LoadingCarousel {
    tips: Rc<[Tip]>,
    each: Duration,
}

impl LoadingCarousel {
    #[must_use]
    pub fn new(tips: impl IntoIterator<Item = Tip>) -> Self {
        Self {
            tips: tips.into_iter().collect(),
            each: Duration::from_millis(4500),
        }
    }

    /// How long each tip stays.
    #[must_use]
    pub fn each(mut self, duration: Duration) -> Self {
        self.each = duration.max(Duration::from_millis(1));
        self
    }

    fn build(&self, theme: Theme, hovered: &Signal<bool>) -> Widget {
        let count = u32::try_from(self.tips.len()).unwrap_or(u32::MAX).max(1);
        let tips = self.tips.clone();
        let turning = Looping::new(self.each.saturating_mul(count), move |phase| {
            frame(&theme, &tips, phase)
        })
        .paused(hovered.get())
        .still(0.0);
        let (enter, leave) = (hovered.clone(), hovered.clone());
        let watched = MouseRegion::new(ExcludeSemantics::new(turning))
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                leave.set(false);
            });
        let texts = self.tips.iter().map(|tip| tip.text.as_str());
        Semantics::new(watched)
            .label(texts.collect::<Vec<_>>().join(" "))
            .into()
    }
}

fn frame(theme: &Theme, tips: &[Tip], phase: f32) -> Widget {
    let (index, turn) = step(phase, tips.len());
    let Some(tip) = tips.get(index) else {
        return SizedBox::shrink().into();
    };
    let picture = AspectRatio::new(
        16.0 / 9.0,
        ClipRRect::new(theme.radius, tip.picture.clone()),
    );
    let bars = (0..tips.len()).map(|bar| {
        let filled = match bar.cmp(&index) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => turn,
            std::cmp::Ordering::Greater => 0.0,
        };
        Expanded::new(progress(theme, filled))
    });
    // Room for two lines, so that the height stays the same.
    let text = SizedBox::new().height(44.0).child(
        Text::new(tip.text.clone())
            .style(Theme::text(theme.card_foreground))
            .max_lines(Some(2))
            .overflow(TextOverflow::Ellipsis),
    );
    let content = Column::new([
        Widget::from(picture),
        Row::new(bars).spacing(6.0).into(),
        text.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(12.0);
    Container::new()
        .padding(EdgeInsets::all(12.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius * 2.0)),
        )
        .child(content)
        .into()
}

fn progress(theme: &Theme, filled: f32) -> Widget {
    const HEIGHT: f32 = 4.0;
    let bar = |color: Color| {
        Container::new().decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(HEIGHT / 2.0)),
        )
    };
    bar(theme.muted)
        .height(HEIGHT)
        .child(
            FractionallySizedBox::new(bar(theme.primary))
                .alignment(Alignment::CENTER_LEFT)
                .width_factor(filled),
        )
        .into()
}

impl From<LoadingCarousel> for Widget {
    fn from(value: LoadingCarousel) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |hovered, context| value.build(Theme::of(context), hovered),
        )
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
