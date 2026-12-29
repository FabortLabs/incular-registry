# Middle truncation

Text that is cut in the middle when there is no room, so that its end stays in view.

```sh
cargo incular add ncdai/middle_truncation
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::ncdai::middle_truncation::MiddleTruncation;
use incular::prelude::*;

pub fn preview() -> Widget {
    let names = [
        "notes.txt",
        "annual-report-for-the-board-2025-final.pdf",
        "annual-report-for-the-board-2025-draft.pdf",
    ];
    let names = names.map(|name| MiddleTruncation::new(name).end(9));
    SizedBox::new()
        .width(220.0)
        .child(
            Column::new(names)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0),
        )
        .into()
}
```

## ui/ncdai/middle_truncation.rs

```rust
//! Text that is cut in the middle when there is no room, so that its end
//! stays in view.

use super::super::{
    letters::{letters, right_to_left, spoken},
    theme::Theme,
};
use incular::prelude::*;

/// For names that differ at the end, such as files. It needs a bounded width.
#[derive(Clone, Debug)]
pub struct MiddleTruncation {
    text: String,
    end: usize,
    style: Option<TextStyle>,
}

impl MiddleTruncation {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            end: 8,
            style: None,
        }
    }

    /// How many letters at the end always show. The default is 8.
    #[must_use]
    pub fn end(mut self, letters: usize) -> Self {
        self.end = letters;
        self
    }

    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// The part that may be cut, and the part that may not.
    #[must_use]
    pub fn split(&self) -> (String, String) {
        let letters = letters(&self.text);
        let (start, end) = letters.split_at(letters.len().saturating_sub(self.end));
        (start.concat(), end.concat())
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| Theme::text(theme.foreground));
        let part = |text: String| {
            Text::new(text)
                .style(style.clone())
                .max_lines(Some(1))
                .soft_wrap(false)
        };
        let (start, end) = self.split();
        let start = part(start).overflow(TextOverflow::Ellipsis);
        let row = Row::new([Widget::from(Flexible::new(start)), part(end).into()])
            .main_axis_size(MainAxisSize::Min);
        // The end follows the start in the direction of the text itself.
        let direction = if right_to_left(&self.text) {
            TextDirection::Rtl
        } else {
            TextDirection::Ltr
        };
        spoken(self.text.clone(), Directionality::new(direction, row))
    }
}

impl From<MiddleTruncation> for Widget {
    fn from(value: MiddleTruncation) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
