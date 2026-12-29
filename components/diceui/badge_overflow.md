# Badge overflow

Badges on one line, with a count of those that have no room.

```sh
cargo incular add diceui/badge_overflow
```

- Works with incular 0.1.6
- Also adds: badge

## Usage

```rust
use crate::ui::diceui::badge_overflow::BadgeOverflow;
use incular::prelude::*;

const LABELS: [&str; 8] = [
    "Rust",
    "Design",
    "Accessibility",
    "Graphics",
    "Fonts",
    "Layout",
    "Animation",
    "Testing",
];

pub fn preview() -> Widget {
    let widths = [380.0, 280.0, 170.0];
    let rows = widths.map(|width| {
        SizedBox::new()
            .width(width)
            .child(BadgeOverflow::new(LABELS))
    });
    Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0)
        .into()
}
```

## Examples

### Two lines

```rust
use crate::ui::{badge::BadgeVariant, diceui::badge_overflow::BadgeOverflow};
use incular::prelude::*;

const LABELS: [&str; 8] = [
    "Rust",
    "Design",
    "Accessibility",
    "Graphics",
    "Fonts",
    "Layout",
    "Animation",
    "Testing",
];

pub fn two_lines() -> Widget {
    let badges = BadgeOverflow::new(LABELS)
        .variant(BadgeVariant::Outline)
        .lines(2);
    SizedBox::new().width(240.0).child(badges).into()
}
```

## ui/diceui/badge_overflow.rs

```rust
//! Badges on one line, with a count of those that have no room.

use super::super::badge::{Badge, BadgeVariant};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// As many as fit in the width of its parent, which must bound it.
#[derive(Clone)]
pub struct BadgeOverflow {
    labels: Vec<String>,
    variant: BadgeVariant,
    lines: usize,
}

const GAP: f32 = 6.0;

impl BadgeOverflow {
    #[must_use]
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            variant: BadgeVariant::Secondary,
            lines: 1,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How many lines there can be.
    #[must_use]
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    fn build(&self, width: f32) -> Widget {
        let widths: Vec<f32> = self.labels.iter().map(|label| wide(label)).collect();
        let rest = |shown: usize| format!("+{}", self.labels.len() - shown);
        let fits = |shown: &usize| {
            let more = (*shown < widths.len()).then(|| wide(&rest(*shown)));
            let all = widths[..*shown].iter().copied().chain(more);
            lines(all, width) <= self.lines
        };
        let shown = (0..=widths.len()).rev().find(fits).unwrap_or_default();
        let badge = |label: &str| Badge::new(label).variant(self.variant);
        let more = (shown < widths.len()).then(|| {
            // What the count stands for is still read out.
            let hidden = self.labels[shown..].join(", ");
            Semantics::new(ExcludeSemantics::new(badge(&rest(shown))))
                .label(format!("and {hidden}"))
                .into()
        });
        let all = self.labels[..shown]
            .iter()
            .map(|label| badge(label).into())
            .chain(more);
        Wrap::new(all.collect::<Vec<Widget>>())
            .spacing(GAP)
            .run_spacing(GAP)
            .into()
    }
}

/// About how wide a badge is. A little too much is better than a line that
/// breaks where it should not.
fn wide(label: &str) -> f32 {
    let letters = label.chars().map(|letter| match letter {
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | 'I' | ' ' | '.' | ',' | '\'' => 4.6,
        'm' | 'w' | 'M' | 'W' | '@' => 11.0,
        letter if letter.is_ascii_uppercase() => 9.0,
        letter if letter.is_ascii() => 7.4,
        _ => 13.0,
    });
    letters.sum::<f32>() + 20.0
}

/// How many lines things of these widths take.
fn lines(widths: impl IntoIterator<Item = f32>, room: f32) -> usize {
    let mut lines = 0;
    let mut left = 0.0;
    for width in widths {
        if lines > 0 && left >= width + GAP {
            left -= width + GAP;
        } else {
            lines += 1;
            left = room - width;
        }
    }
    lines
}

impl From<BadgeOverflow> for Widget {
    fn from(value: BadgeOverflow) -> Self {
        LayoutBuilder::new(move |_, constraints| value.build(constraints.max_width())).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
