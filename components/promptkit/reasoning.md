# Reasoning

An assistant's reasoning, which shows while it comes in and folds away when it is done.

```sh
cargo incular add promptkit/reasoning
```

- Works with incular 0.1.6
- Also adds: promptkit/disclosure, theme

## Usage

```rust
use crate::ui::promptkit::reasoning::Reasoning;
use incular::prelude::*;

pub fn preview() -> Widget {
    let so_far = "The invoice is dated the 3rd and terms are 30 days, so it is \
        due on the 2nd of next month. That is a Sunday, which moves it to";
    SizedBox::new()
        .width(360.0)
        .child(Reasoning::new(so_far, true).title("Working out the date"))
        .into()
}
```

## ui/promptkit/reasoning.rs

```rust
//! An assistant's reasoning, which shows while it comes in and folds away
//! when it is done.

use super::{
    super::theme::Theme,
    disclosure::{beside_line, disclosure, unfolded},
};
use incular::prelude::*;

#[derive(Clone, Debug)]
pub struct Reasoning {
    title: String,
    text: String,
    streaming: bool,
}

/// The user's choice to open or close it, and whether text was coming in at
/// the time. The choice holds until that changes.
type Choice = Signal<Option<(bool, bool)>>;

impl Reasoning {
    /// `streaming` says whether `text` is still coming in.
    #[must_use]
    pub fn new(text: impl Into<String>, streaming: bool) -> Self {
        Self {
            title: "Reasoning".into(),
            text: text.into(),
            streaming,
        }
    }

    /// Replaces the title, for instance to say how long it took.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    fn build(&self, choice: &Choice, theme: &Theme) -> Widget {
        let streaming = self.streaming;
        let open = match choice.get() {
            Some((open, during)) if during == streaming => open,
            _ => streaming,
        };
        let choice = choice.clone();
        let button = disclosure(&self.title, open, streaming).on_press(move || {
            choice.set(Some((!open, streaming)));
        });
        let content = open.then(|| {
            let style = Theme::text(theme.muted_foreground);
            beside_line(theme, Text::new(self.text.clone()).style(style))
        });
        unfolded(button, content)
    }
}

impl From<Reasoning> for Widget {
    fn from(value: Reasoning) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |choice, context| value.build(choice, &Theme::of(context)),
        )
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
