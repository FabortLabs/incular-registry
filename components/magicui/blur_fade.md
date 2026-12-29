# Blur fade

Content that comes into focus when it is first shown.

```sh
cargo incular add magicui/blur_fade
```

- Works with incular 0.1.6
- Also adds: letters

## Usage

```rust
use crate::ui::{card::Card, magicui::blur_fade::BlurFade};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let cards = [
        ("First", "This one comes at once."),
        ("Second", "This one waits a little."),
        ("Third", "And this one a little more."),
    ];
    let mut delay = Duration::ZERO;
    let cards = cards.map(|(title, text)| {
        delay += Duration::from_millis(200);
        BlurFade::new(Card::new().title(title).description(text)).delay(delay)
    });
    let cards = Column::new(cards)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
    SizedBox::new().width(320.0).child(cards).into()
}
```

## ui/magicui/blur_fade.rs

```rust
//! Content that comes into focus when it is first shown.

use super::super::letters::run;
use incular::{prelude::*, widgets::ImageFiltered};
use std::time::Duration;

#[derive(Clone)]
pub struct BlurFade {
    child: Widget,
    delay: Duration,
    duration: Duration,
    from: Offset,
    blur: f32,
}

impl BlurFade {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            delay: Duration::ZERO,
            duration: Duration::from_millis(400),
            from: Offset::new(0.0, 8.0),
            blur: 6.0,
        }
    }

    /// How long it waits. Give each of several children a bit more.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// How long it takes, after the delay.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Where it starts, seen from its place.
    #[must_use]
    pub fn from(mut self, place: Offset) -> Self {
        self.from = place;
        self
    }

    /// How blurred it is at first.
    #[must_use]
    pub fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }
}

impl From<BlurFade> for Widget {
    fn from(value: BlurFade) -> Self {
        let total = (value.delay + value.duration).max(Duration::from_millis(1));
        let own = value.duration.as_secs_f32() / total.as_secs_f32();
        run(1.0, total, move |phase| {
            let part = ((phase - (1.0 - own)) / own.max(0.001)).clamp(0.0, 1.0);
            let part = Curve::EaseOut.transform(part);
            let left = 1.0 - part;
            let place = Offset::new(value.from.x * left, value.from.y * left);
            let blurred = ImageFiltered::blur(value.blur * left, value.child.clone());
            Opacity::new(part, Transform::translation(place, blurred)).into()
        })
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
