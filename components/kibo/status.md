# Status

Whether a service is up, with a dot that pings.

```sh
cargo incular add kibo/status
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn preview() -> Widget {
    Status::new(ServiceStatus::Online).into()
}
```

## Examples

### Degraded

```rust
use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn degraded() -> Widget {
    Status::new(ServiceStatus::Degraded).into()
}
```

### Maintenance

```rust
use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn maintenance() -> Widget {
    Status::new(ServiceStatus::Maintenance).into()
}
```

### Offline

```rust
use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn offline() -> Widget {
    Status::new(ServiceStatus::Offline).into()
}
```

### Your own words

```rust
use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn label() -> Widget {
    Status::new(ServiceStatus::Offline).label("Down").into()
}
```

## ui/kibo/status.rs

```rust
//! Whether a service is up, with a dot that pings.

use super::super::{
    drawing::{center, drawing, fade},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceStatus {
    Online,
    Offline,
    Maintenance,
    Degraded,
}

impl ServiceStatus {
    const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Offline => "Offline",
            Self::Maintenance => "Maintenance",
            Self::Degraded => "Degraded",
        }
    }

    #[must_use]
    pub const fn color(self) -> Color {
        match self {
            Self::Online => hex(0x10_b9_81),
            Self::Offline => hex(0xef_44_44),
            Self::Maintenance => hex(0x3b_82_f6),
            Self::Degraded => hex(0xf5_9e_0b),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Status {
    status: ServiceStatus,
    label: String,
}

impl Status {
    #[must_use]
    pub fn new(status: ServiceStatus) -> Self {
        Self {
            status,
            label: status.label().to_owned(),
        }
    }

    /// Replaces the name of the status, which should still say what it is:
    /// not everyone can tell the colours apart.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        Container::new()
            .padding(EdgeInsets::symmetric(10.0, 3.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.secondary)
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(
                Row::new([
                    dot(self.status.color(), true),
                    Text::new(self.label.clone())
                        .style(
                            Theme::small(theme.secondary_foreground)
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .max_lines(Some(1))
                        .into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0),
            )
            .into()
    }
}

/// A dot, with a ring that spreads from it if `ping`.
#[must_use]
pub fn dot(color: Color, ping: bool) -> Widget {
    let at = move |phase: f32| {
        drawing(
            Size::new(8.0, 8.0),
            (color, phase),
            |(color, phase), canvas, size| {
                let middle = center(size);
                let ring = Paint::new().color(fade(*color, (1.0 - phase) * 0.6));
                canvas.draw_circle(middle, phase.mul_add(5.0, 4.0), &ring);
                canvas.draw_circle(middle, 4.0, &Paint::new().color(*color));
            },
        )
    };
    if ping {
        Looping::new(Duration::from_secs(1), at).into()
    } else {
        at(1.0)
    }
}

impl From<Status> for Widget {
    fn from(value: Status) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
