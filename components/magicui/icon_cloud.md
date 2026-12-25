# Icon cloud

Icons on a ball that turns by itself, or with the pointer.

```sh
cargo incular add magicui/icon_cloud
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{
    icons::lucide, magicui::icon_cloud::IconCloud, theme::Theme, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).foreground;
        let icons = [
            lucide::ARCHIVE,
            lucide::BOOK_OPEN,
            lucide::BOT,
            lucide::CALENDAR,
            lucide::CHART_LINE,
            lucide::CHART_PIE,
            lucide::CLOCK,
            lucide::CODE,
            lucide::EYE,
            lucide::FILE,
            lucide::FOLDER,
            lucide::LOCK,
            lucide::MAP,
            lucide::PALETTE,
            lucide::ROCKET,
            lucide::SEND,
            lucide::SETTINGS,
            lucide::SHOPPING_CART,
            lucide::TRASH,
            lucide::USERS,
            lucide::WRENCH,
        ];
        IconCloud::new(icons.map(|icon| vector(icon, 32.0, color))).into()
    })
    .into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/book-open icons/lucide/bot icons/lucide/calendar icons/lucide/chart-line icons/lucide/chart-pie icons/lucide/clock icons/lucide/code icons/lucide/eye icons/lucide/file icons/lucide/folder icons/lucide/lock icons/lucide/map icons/lucide/palette icons/lucide/rocket icons/lucide/send icons/lucide/settings icons/lucide/shopping-cart icons/lucide/trash icons/lucide/users icons/lucide/wrench`

## ui/magicui/icon_cloud.rs

```rust
//! Icons on a ball that turns by itself, or with the pointer.

use super::super::{letters::position, motion::Looping};
use incular::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    rc::Rc,
    time::Duration,
};

#[derive(Clone)]
pub struct IconCloud {
    icons: Rc<[Widget]>,
    size: f32,
    period: Duration,
}

impl IconCloud {
    /// Icons or pictures of about the same size.
    #[must_use]
    pub fn new(icons: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            icons: icons.into_iter().map(Into::into).collect(),
            size: 320.0,
            period: Duration::from_secs(24),
        }
    }

    /// The width and height of the ball.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long one turn takes.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The ball after `turned` radians to the right and `tilted` down.
    fn ball(&self, turned: f32, tilted: f32) -> Widget {
        let count = position(self.icons.len()).max(1.0);
        let radius = self.size * 0.4;
        let mut icons: Vec<(f32, Positioned)> = self
            .icons
            .iter()
            .enumerate()
            .map(|(index, icon)| {
                // Fibonacci's spiral: as far from each other as they can be.
                let height = (position(index) + 0.5).mul_add(-2.0 / count, 1.0);
                let out = height.mul_add(-height, 1.0).max(0.0).sqrt();
                let around = (position(index) * PI).mul_add(3.0 - 5.0_f32.sqrt(), turned);
                let (side, front) = (around.sin() * out, around.cos() * out);
                let (sin, cos) = tilted.sin_cos();
                let down = height.mul_add(-cos, front * sin);
                let near = height.mul_add(sin, front * cos);
                // Things further away are smaller and fainter.
                let share = f32::midpoint(near, 1.0);
                let icon = Transform::scale(share.mul_add(0.6, 0.6), icon.clone());
                let icon = Opacity::new(share.mul_add(0.8, 0.2), icon);
                let middle = FractionalTranslation::new(Offset::new(-0.5, -0.5), icon);
                let place = Positioned::new(middle)
                    .left(side.mul_add(radius, self.size / 2.0))
                    .top(down.mul_add(radius, self.size / 2.0));
                (near, place)
            })
            .collect();
        icons.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        Stack::new(icons.into_iter().map(|(_, icon)| icon)).into()
    }
}

impl From<IconCloud> for Widget {
    fn from(value: IconCloud) -> Self {
        Self::with_mounted_value(
            || (Signal::new(Offset::ZERO), Signal::new(false)),
            move |(dragged, held), _| {
                /// How far the ball turns for each pixel.
                const EACH: f32 = 0.008;
                let (cloud, at) = (value.clone(), dragged.clone());
                let turning = Looping::new(value.period, move |phase| {
                    let at = at.get();
                    let turned = phase.mul_add(TAU, at.x * EACH);
                    cloud.ball(turned, at.y.mul_add(EACH, 0.3))
                })
                .paused(held.get());
                let ball = SizedBox::new()
                    .width(value.size)
                    .height(value.size)
                    .child(turning);
                let (start, moved) = (held.clone(), dragged.clone());
                let (end, cancel) = (held.clone(), held.clone());
                let ball = GestureDetector::new(ball)
                    .on_pan_start(move |_| {
                        start.set(true);
                    })
                    .on_pan_update(move |drag| {
                        moved.update(|at| {
                            *at = Offset::new(at.x + drag.delta.x, at.y + drag.delta.y);
                        });
                    })
                    .on_pan_end(move |_| {
                        end.set(false);
                    })
                    .on_pan_cancel(move || {
                        cancel.set(false);
                    });
                MouseRegion::new(ball).cursor(MouseCursor::Grab).into()
            },
        )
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
