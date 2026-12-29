# Steps

What an assistant is doing, step by step, behind a title that hides it.

```sh
cargo incular add promptkit/steps
```

- Works with incular 0.1.6
- Also adds: promptkit/disclosure, theme

## Usage

```rust
use crate::ui::promptkit::steps::Steps;
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    let steps = Steps::new(
        "Looking through your notes",
        open,
        [
            "Searched 214 notes for \"garden\"",
            "Read the 6 that mention the shed",
            "Writing the shopping list",
        ],
    )
    .busy(true);
    SizedBox::new().width(320.0).child(steps).into()
}
```

## ui/promptkit/steps.rs

```rust
//! What an assistant is doing, step by step, behind a title that hides it.

use super::{
    super::theme::Theme,
    disclosure::{beside_line, disclosure, unfolded},
};
use incular::prelude::*;
use std::rc::Rc;

/// Steps bound to a signal that says whether they show.
#[derive(Clone)]
pub struct Steps {
    title: String,
    open: Signal<bool>,
    busy: bool,
    items: Rc<[Widget]>,
}

impl Steps {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        steps: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let lines = steps.into_iter().map(|step| {
            let step = step.into();
            Builder::new(move |context| {
                let color = Theme::of(context).muted_foreground;
                Text::new(step.clone()).style(Theme::text(color)).into()
            })
        });
        Self::rich(title, open, lines)
    }

    /// Steps with more than text in them.
    #[must_use]
    pub fn rich(
        title: impl Into<String>,
        open: Signal<bool>,
        steps: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            busy: false,
            items: steps.into_iter().map(Into::into).collect(),
        }
    }

    /// Whether the assistant is still at it.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let open = self.open.get();
        let signal = self.open.clone();
        let button = disclosure(&self.title, open, self.busy).on_press(move || {
            signal.set(!open);
        });
        let steps = open.then(|| {
            let column = Column::new(self.items.iter().cloned())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0);
            beside_line(theme, column)
        });
        unfolded(button, steps)
    }
}

impl From<Steps> for Widget {
    fn from(value: Steps) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
