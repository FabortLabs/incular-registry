# Tablet

A tablet that shows something on its screen.

```sh
cargo incular add eldoraui/tablet
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{eldoraui::tablet::Tablet, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Tablet::new(screen()).into()
}

fn screen() -> Widget {
    Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let words = Column::new([
            Text::new("Tuesday").style(Theme::small(theme.muted_foreground)),
            Text::new("Nothing planned").style(Theme::title(theme.foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0);
        Container::new()
            .color(theme.background)
            .child(Center::new(words))
            .into()
    })
    .into()
}
```

## Examples

### Upright

```rust
use crate::ui::{eldoraui::tablet::Tablet, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn upright() -> Widget {
    Tablet::new(screen()).width(230.0).upright(true).into()
}

fn screen() -> Widget {
    Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let words = Column::new([
            Text::new("Tuesday").style(Theme::small(theme.muted_foreground)),
            Text::new("Nothing planned").style(Theme::title(theme.foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0);
        Container::new()
            .color(theme.background)
            .child(Center::new(words))
            .into()
    })
    .into()
}
```

## ui/eldoraui/tablet.rs

```rust
//! A tablet that shows something on its screen.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

#[derive(Clone)]
pub struct Tablet {
    width: f32,
    upright: bool,
    screen: Widget,
}

impl Tablet {
    /// `screen` fills the display.
    #[must_use]
    pub fn new(screen: impl Into<Widget>) -> Self {
        Self {
            width: 400.0,
            upright: false,
            screen: screen.into(),
        }
    }

    /// Defaults to 400.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Whether it stands on its short side.
    #[must_use]
    pub const fn upright(mut self, upright: bool) -> Self {
        self.upright = upright;
        self
    }
}

impl From<Tablet> for Widget {
    fn from(value: Tablet) -> Self {
        const SHORT: f32 = 0.72;
        let (height, long) = if value.upright {
            (value.width / SHORT, value.width / SHORT)
        } else {
            (value.width * SHORT, value.width)
        };
        // Everything else follows from the long side.
        let part = |of_400: f32| long * of_400 / 400.0;
        let camera = Container::new()
            .width(part(4.0))
            .height(part(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x0027_3040))
                    .border_radius(BorderRadius::circular(part(2.0))),
            );
        let body = Container::new()
            .padding(EdgeInsets::all(part(12.0)))
            .decoration(
                BoxDecoration::new()
                    .color(Color::BLACK)
                    .border(Border::new(part(2.0), hex(0x006b_6f73)))
                    .border_radius(BorderRadius::circular(part(20.0)))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(part(9.0), value.screen));
        let camera = Positioned::new(Center::new(camera))
            .left(0.0)
            .right(0.0)
            .top(part(5.0))
            .height(part(4.0));
        SizedBox::new()
            .width(value.width)
            .height(height)
            .child(Stack::new([Positioned::fill(body), camera]))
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
