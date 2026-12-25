# Pointer

A pointer of your own over a part of the page.

```sh
cargo incular add magicui/pointer
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{magicui::pointer::Pointer, theme::Theme};
use incular::prelude::*;

fn field(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(360.0)
            .height(180.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new(text).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Pointer::new(field("Move over here")).label("Ada").into()
}
```

## Examples

### Smooth

The arrow glides after the mouse.

```rust
use crate::ui::{magicui::pointer::Pointer, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

fn field(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(360.0)
            .height(180.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new(text).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn smooth() -> Widget {
    Pointer::new(field("Slowly"))
        .lag(Duration::from_millis(250))
        .into()
}
```

## ui/magicui/pointer.rs

```rust
//! A pointer of your own over a part of the page.

use super::super::{
    drawing::{drawing, stroke},
    motion::glide,
    pointer::following,
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*, widgets::ExcludeSemantics};
use std::{sync::Arc, time::Duration};

/// It is drawn while a mouse is over the child, and over the arrow of the
/// system, which Incular has no way to hide. A finger has no pointer.
#[derive(Clone)]
pub struct Pointer {
    child: Widget,
    pointer: Option<Widget>,
    label: Option<String>,
    lag: Duration,
}

impl Pointer {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            pointer: None,
            label: None,
            lag: Duration::ZERO,
        }
    }

    /// Replaces the arrow. The upper left corner of the widget is the tip.
    #[must_use]
    pub fn pointer(mut self, pointer: impl Into<Widget>) -> Self {
        self.pointer = Some(pointer.into());
        self
    }

    /// Words next to the pointer, such as a name.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Lets the pointer glide after the mouse, this much later.
    #[must_use]
    pub fn lag(mut self, duration: Duration) -> Self {
        self.lag = duration;
        self
    }

    fn shown(&self, theme: &Theme) -> Widget {
        let arrow = self
            .pointer
            .clone()
            .unwrap_or_else(|| drawing(Size::new(20.0, 22.0), (), |(), canvas, _| arrow(canvas)));
        let label = self.label.clone().map(|label| {
            let name = Container::new()
                .padding(EdgeInsets::symmetric(8.0, 3.0))
                .decoration(
                    BoxDecoration::new()
                        .color(BLUE)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(label).style(Theme::small(Color::WHITE)));
            Padding::new(EdgeInsets::only(14.0, 18.0, 0.0, 0.0), name).into()
        });
        Stack::new(std::iter::once(arrow).chain(label)).into()
    }
}

const BLUE: Color = hex(0x25_63_eb);

fn arrow(canvas: &mut Canvas) {
    let mut arrow = Path::builder();
    arrow.move_to(Offset::new(1.0, 1.0));
    arrow.line_to(Offset::new(18.0, 8.5));
    arrow.line_to(Offset::new(10.0, 11.5));
    arrow.line_to(Offset::new(6.5, 20.0));
    arrow.close();
    let arrow = Arc::new(arrow.build());
    canvas.draw_path(arrow.clone(), &Paint::new().color(BLUE), FillRule::NonZero);
    let edge = stroke(Color::WHITE, 1.5);
    canvas.draw_path(arrow, &edge, FillRule::NonZero);
}

impl From<Pointer> for Widget {
    fn from(value: Pointer) -> Self {
        Builder::new(move |context| {
            let shown = value.shown(&Theme::of(context));
            let (child, lag) = (value.child.clone(), value.lag);
            following(move |at| {
                let pointer = at.map(|at| {
                    let shown = shown.clone();
                    let place = move |at: Offset| -> Self {
                        let moved = Transform::translation(at, shown.clone());
                        Align::new(Alignment::TOP_LEFT, moved).into()
                    };
                    let placed = if lag.is_zero() {
                        place(at)
                    } else {
                        glide(at, at, lag, place)
                    };
                    let placed = IgnorePointer::new(ExcludeSemantics::new(placed));
                    Positioned::fill(placed).into()
                });
                Stack::new(std::iter::once(child.clone()).chain(pointer))
                    .clip_behavior(Clip::None)
                    .into()
            })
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
