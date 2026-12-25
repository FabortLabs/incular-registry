# Checkpoint

A line in a chat that everything after it can be taken back to.

```sh
cargo incular add kokonutui/checkpoint
```

- Works with incular 0.1.6
- Also adds: button, marks, separator, theme

## Usage

```rust
use crate::ui::{kokonutui::checkpoint::Checkpoint, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |restored, context: &BuildContext<'_>| {
            let color = Theme::of(context).foreground;
            let after = if restored.get() {
                "Restored."
            } else {
                "The colours are changed in 12 files."
            };
            let restored = restored.clone();
            let line = Checkpoint::new("Before the new colours", "4 messages", move || {
                restored.set(true);
            });
            let text = |text| Text::new(text).style(Theme::text(color));
            let chat = Column::new([
                Widget::from(text("The build passes again.")),
                line.into(),
                text(after).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
            SizedBox::new().width(430.0).child(chat).into()
        },
    )
}
```

## ui/kokonutui/checkpoint.rs

```rust
//! A line in a chat that everything after it can be taken back to.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    marks::{Mark, mark},
    separator::Separator,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Asks once more before it restores.
#[derive(Clone)]
pub struct Checkpoint {
    name: String,
    loses: String,
    on_restore: Rc<dyn Fn()>,
}

impl Checkpoint {
    /// `loses` says what is lost: "4 messages and 2 edits".
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        loses: impl Into<String>,
        on_restore: impl Fn() + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            loses: loses.into(),
            on_restore: Rc::new(on_restore),
        }
    }

    fn build(&self, asks: &Signal<bool>, theme: &Theme) -> Widget {
        let words = |text: String| {
            let text = Text::new(text).style(Theme::small(theme.muted_foreground));
            Widget::from(Semantics::new(text).live_region(true))
        };
        let (ask, no, yes) = (asks.clone(), asks.clone(), asks.clone());
        let button =
            |label: String, variant| Button::new(label).variant(variant).size(ButtonSize::Small);
        let middle: Vec<Widget> = if asks.get() {
            let restore = self.on_restore.clone();
            vec![
                words(format!("This drops {}.", self.loses)),
                button("Restore".to_owned(), ButtonVariant::Destructive)
                    .on_press(move || {
                        yes.set(false);
                        restore();
                    })
                    .into(),
                button("Keep".to_owned(), ButtonVariant::Ghost)
                    .on_press(move || {
                        no.set(false);
                    })
                    .into(),
            ]
        } else {
            vec![
                mark(Mark::Retry, 14.0, theme.muted_foreground),
                words(self.name.clone()),
                button("Go back here".to_owned(), ButtonVariant::Ghost)
                    .on_press(move || {
                        ask.set(true);
                    })
                    .into(),
            ]
        };
        let middle = Row::new(middle)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let line = || Widget::from(Expanded::new(Separator::horizontal()));
        Row::new([line(), middle.into(), line()])
            .spacing(12.0)
            .into()
    }
}

impl From<Checkpoint> for Widget {
    fn from(value: Checkpoint) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |asks, context| value.build(asks, &Theme::of(context)),
        )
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
