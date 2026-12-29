# Progress

An outlined bar that fills up.

```sh
cargo incular add neobrutalism/progress
```

- Works with incular 0.1.6
- Also adds: motion, neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::progress::Progress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Progress::new("Upload", 0.62).into()
}
```

## ui/neobrutalism/progress.rs

```rust
//! An outlined bar that fills up.

use super::{
    super::{motion::glide, theme::Theme},
    brutal::Brutal,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Progress {
    label: String,
    share: f32,
}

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
            let (brutal, share) = (Brutal::of(&theme), value.share);
            let fill = glide(share, share, Duration::from_millis(300), move |share| {
                // The end of the fill is outlined too.
                let fill = Container::new()
                    .color(brutal.outline)
                    .padding(EdgeInsets::only(0.0, 0.0, 2.0, 0.0))
                    .child(Container::new().color(brutal.main));
                FractionallySizedBox::new(fill)
                    .width_factor(share)
                    .height_factor(1.0)
                    .alignment(Alignment::CENTER_LEFT)
                    .into()
            });
            let bar = Container::new()
                .width(f32::INFINITY)
                .height(18.0)
                .padding(EdgeInsets::all(2.0))
                .decoration(brutal.decoration(theme.background, 0.0))
                .child(ClipRRect::new(BorderRadius::circular(3.0), fill));
            Semantics::new(ExcludeSemantics::new(bar))
                .role(SemanticRole::ProgressBar)
                .label(value.label.clone())
                .value(format!("{:.0} %", share * 100.0))
                .into()
        })
        .into()
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
