# Underline

A text link whose underline moves under the pointer, in four ways.

```sh
cargo incular add fancy/underline
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/hovering, letters, pressable, theme

## Usage

```rust
use crate::ui::fancy::underline::Underline;
use incular::prelude::*;

pub fn preview() -> Widget {
    Underline::new("From the middle", || {}).into()
}
```

## Examples

### In and out

It comes in from one side and leaves by the other.

```rust
use crate::ui::fancy::underline::{Underline, UnderlineMotion};
use incular::prelude::*;

pub fn in_and_out() -> Widget {
    Underline::new("In and out", || {})
        .motion(UnderlineMotion::ComesInGoesOut)
        .into()
}
```

### Out and in

There at first. It leaves, and comes back.

```rust
use crate::ui::fancy::underline::{Underline, UnderlineMotion};
use incular::prelude::*;

pub fn out_and_in() -> Widget {
    Underline::new("Out and in", || {})
        .motion(UnderlineMotion::GoesOutComesIn)
        .into()
}
```

### To background

The line grows until it is the background.

```rust
use crate::ui::fancy::underline::{Underline, UnderlineMotion};
use incular::prelude::*;

pub fn to_background() -> Widget {
    Underline::new("To background", || {})
        .motion(UnderlineMotion::ToBackground)
        .into()
}
```

## ui/fancy/underline.rs

```rust
//! A text link whose underline moves under the pointer, in four ways.

use super::{
    super::{
        drawing::behind,
        letters::{position, run},
        pressable::Pressable,
        theme::Theme,
    },
    hovering::hovering,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UnderlineMotion {
    /// Grows from the middle, and shrinks back to it.
    #[default]
    Center,
    /// Comes in at the start and leaves at the end.
    ComesInGoesOut,
    /// There at first; leaves at the end and comes in again at the start.
    GoesOutComesIn,
    /// There at first; grows up to fill the space behind the text.
    ToBackground,
}

impl UnderlineMotion {
    /// The value the animation goes to once the pointer has come and gone
    /// `changes` times.
    const fn target(self, changes: usize) -> usize {
        match self {
            Self::Center | Self::ToBackground => changes % 2,
            Self::ComesInGoesOut => changes,
            Self::GoesOutComesIn => changes.div_ceil(2),
        }
    }

    /// Where the line starts and ends, from 0 to 1, when the animation is at
    /// `value`.
    #[must_use]
    pub fn line(self, value: f32) -> (f32, f32) {
        let ease = |part: f32| Curve::EaseInOut.transform(part.clamp(0.0, 1.0));
        match self {
            Self::Center => {
                let half = ease(value) / 2.0;
                (0.5 - half, 0.5 + half)
            }
            Self::ComesInGoesOut => {
                let round = value.rem_euclid(2.0);
                if round <= 1.0 {
                    (0.0, ease(round))
                } else {
                    (ease(round - 1.0), 1.0)
                }
            }
            Self::GoesOutComesIn => {
                let round = value.fract();
                if round < 0.5 {
                    (ease(round * 2.0), 1.0)
                } else {
                    (0.0, ease(round.mul_add(2.0, -1.0)))
                }
            }
            Self::ToBackground => (0.0, 1.0),
        }
    }
}

#[derive(Clone)]
pub struct Underline {
    text: String,
    motion: UnderlineMotion,
    size: f32,
    on_press: Rc<dyn Fn()>,
}

impl Underline {
    #[must_use]
    pub fn new(text: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        Self {
            text: text.into(),
            motion: UnderlineMotion::default(),
            size: 20.0,
            on_press: Rc::new(on_press),
        }
    }

    #[must_use]
    pub fn motion(mut self, motion: UnderlineMotion) -> Self {
        self.motion = motion;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let mirrored = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let value = self.clone();
        hovering(move |changes| {
            let target = position(value.motion.target(changes));
            let (drawn, on_press) = (value.clone(), value.on_press.clone());
            Pressable::new(value.text.clone(), move |theme, _| {
                let (drawn, theme) = (drawn.clone(), *theme);
                run(target, Duration::from_millis(350), move |value| {
                    drawn.frame(&theme, value, mirrored)
                })
            })
            .radius(2.0)
            .semantics(|semantics| semantics.role(SemanticRole::Link))
            .on_press(move || on_press())
            .into()
        })
    }

    fn frame(&self, theme: &Theme, value: f32, mirrored: bool) -> Widget {
        let filled = if self.motion == UnderlineMotion::ToBackground {
            Curve::EaseInOut.transform(value.clamp(0.0, 1.0))
        } else {
            0.0
        };
        let ink = if filled > 0.5 {
            theme.background
        } else {
            theme.foreground
        };
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute((self.size * 1.4).max(24.0))
            .font_weight(FontWeight::MEDIUM)
            .color(ink);
        let text = Text::new(self.text.clone()).style(style).max_lines(Some(1));
        let (start, end) = self.motion.line(value);
        let (start, end) = if mirrored {
            (1.0 - end, 1.0 - start)
        } else {
            (start, end)
        };
        let line = Line {
            start,
            end,
            thickness: (self.size * 0.08).max(1.5),
            filled,
            color: theme.foreground,
        };
        behind(
            Padding::new(EdgeInsets::symmetric(2.0, 0.0), text),
            line,
            draw,
        )
    }
}

#[derive(PartialEq)]
struct Line {
    start: f32,
    end: f32,
    thickness: f32,
    /// How much of the space behind the text it fills.
    filled: f32,
    color: Color,
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    let height = (size.height - line.thickness).mul_add(line.filled, line.thickness);
    let area = Rect::from_origin_size(
        Offset::new(size.width * line.start, size.height - height),
        Size::new(size.width * (line.end - line.start), height),
    );
    canvas.draw_rect(area, &Paint::new().color(line.color));
}

impl From<Underline> for Widget {
    fn from(value: Underline) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
