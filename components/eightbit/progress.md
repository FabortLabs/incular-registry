# Progress

A blocky bar that fills up.

```sh
cargo incular add eightbit/progress
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::progress::Progress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Progress::new("Download", 0.65).into()
}
```

## ui/eightbit/progress.rs

```rust
//! A blocky bar that fills up.

use super::{super::theme::Theme, pixel::frame};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// It goes on by whole blocks.
#[derive(Clone, Debug)]
pub struct Progress {
    label: String,
    share: f32,
}

const BLOCKS: u16 = 20;

impl Progress {
    /// `share` is clamped to 0 to 1. `label` names what is going on.
    #[must_use]
    pub fn new(label: impl Into<String>, share: f32) -> Self {
        let share = if share.is_nan() { 0.0 } else { share };
        Self {
            label: label.into(),
            share: share.clamp(0.0, 1.0),
        }
    }
}

impl From<Progress> for Widget {
    fn from(value: Progress) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let full = (value.share * f32::from(BLOCKS)).round();
            let blocks = (0..BLOCKS).map(|block| {
                let color = if f32::from(block) < full {
                    theme.primary
                } else {
                    Color::TRANSPARENT
                };
                Expanded::new(Container::new().height(12.0).color(color))
            });
            let blocks = Row::new(blocks).spacing(2.0);
            let bar = frame(
                Padding::new(EdgeInsets::all(2.0), blocks),
                theme.background,
                theme.foreground,
            );
            Semantics::new(ExcludeSemantics::new(bar))
                .role(SemanticRole::ProgressBar)
                .label(value.label.clone())
                .value(format!("{:.0} %", value.share * 100.0))
                .into()
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
