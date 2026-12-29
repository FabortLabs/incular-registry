# Icon swap

Swaps one icon for another: the old shrinks away as the new grows in.

```sh
cargo incular add ncdai/icon_swap
```

- Works with incular 0.1.6

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    ncdai::icon_swap::IconSwap,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |done, _| {
            let (set, done) = (done.clone(), done.get());
            Button::icon("Done", move |color| {
                let glyph = if done { Glyph::Check } else { Glyph::Plus };
                IconSwap::new(usize::from(done), icon(glyph, 16.0, color)).into()
            })
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                set.set(!done);
            })
            .into()
        },
    )
}
```

## ui/ncdai/icon_swap.rs

```rust
//! Swaps one icon for another: the old shrinks away as the new grows in.

use incular::{prelude::*, widgets::AnimatedSwitcher};
use std::time::Duration;

/// For a button whose icon shows its state, such as copy and copied. The
/// first icon shows at once.
#[derive(Clone)]
pub struct IconSwap {
    state: usize,
    icon: Widget,
    duration: Duration,
}

impl IconSwap {
    /// It swaps when `state` changes, so give each icon its own number.
    #[must_use]
    pub fn new(state: usize, icon: impl Into<Widget>) -> Self {
        Self {
            state,
            icon: icon.into(),
            duration: Duration::from_millis(250),
        }
    }

    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

impl From<IconSwap> for Widget {
    fn from(value: IconSwap) -> Self {
        let icon = KeyedSubtree::new(ValueKey::new(value.state), value.icon);
        AnimatedSwitcher::new(value.duration, Some(icon.into()))
            .switch_in_curve(Curve::EaseOut)
            .switch_out_curve(Curve::EaseIn)
            .transition_builder(|child, shown| {
                let shown = shown.clamp(0.0, 1.0);
                let grown = Transform::scale(shown.mul_add(0.75, 0.25), child);
                Opacity::new(shown, grown).into()
            })
            .into()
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
