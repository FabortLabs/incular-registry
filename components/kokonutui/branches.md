# Branches

Steps between the versions of an answer: "2 of 3".

```sh
cargo incular add kokonutui/branches
```

- Works with incular 0.1.6
- Also adds: button, icon, theme

## Usage

```rust
use crate::ui::{
    bubble::{Bubble, BubbleVariant},
    kokonutui::branches::Branches,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |current, _| {
            let answers = [
                "Call it Harbour.",
                "Call it Lantern: it shows the way, and it is short.",
                "Call it Fieldnotes.",
            ];
            let answers = answers.map(|text| Bubble::new(text).variant(BubbleVariant::Secondary));
            Branches::new("Answers", current.clone(), answers).into()
        },
    )
}
```

## ui/kokonutui/branches.rs

```rust
//! Steps between the versions of an answer: "2 of 3".

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// One version is shown at a time, with the steps below it.
#[derive(Clone)]
pub struct Branches {
    label: String,
    current: Signal<usize>,
    versions: Rc<[Widget]>,
}

impl Branches {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        current: Signal<usize>,
        versions: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            current,
            versions: versions.into_iter().map(Into::into).collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.versions.len().saturating_sub(1);
        let at = self.current.get().min(last);
        let step = |label: String, glyph: Glyph, to: Option<usize>| {
            let current = self.current.clone();
            Button::icon(label, move |color| icon(glyph, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .enabled(to.is_some())
                .on_press(move || {
                    if let Some(to) = to {
                        current.set(to);
                    }
                })
        };
        let before = step(
            format!("{}: previous", self.label),
            Glyph::ChevronLeft,
            at.checked_sub(1),
        );
        let after = step(
            format!("{}: next", self.label),
            Glyph::ChevronRight,
            (at < last).then_some(at + 1),
        );
        let count = Text::new(format!("{} of {}", at + 1, last + 1))
            .style(Theme::small(theme.muted_foreground));
        let count = Semantics::new(count).live_region(true);
        let steps = Row::new([Widget::from(before), count.into(), after.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let version = self.versions.get(at).cloned();
        Column::new(version.into_iter().chain([steps.into()]))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0)
            .into()
    }
}

impl From<Branches> for Widget {
    fn from(value: Branches) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
