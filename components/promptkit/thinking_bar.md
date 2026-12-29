# Thinking bar

A line that says the assistant is thinking, with a way to cut it short.

```sh
cargo incular add promptkit/thinking_bar
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, pressable, theme

## Usage

```rust
use crate::ui::promptkit::thinking_bar::ThinkingBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bar = ThinkingBar::new("Thinking it over")
        .on_press(|| {})
        .on_stop("Answer now", || {});
    SizedBox::new().width(360.0).child(bar).into()
}
```

## ui/promptkit/thinking_bar.rs

```rust
//! A line that says the assistant is thinking, with a way to cut it short.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    letters::shimmer,
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

const PERIOD: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct ThinkingBar {
    text: String,
    on_press: Option<Rc<dyn Fn()>>,
    stop: Option<(String, Rc<dyn Fn()>)>,
}

impl ThinkingBar {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            on_press: None,
            stop: None,
        }
    }

    /// Makes the text a button, for instance to show the thoughts.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    /// Adds a button to stop, such as "Answer now".
    #[must_use]
    pub fn on_stop(mut self, label: impl Into<String>, callback: impl Fn() + 'static) -> Self {
        self.stop = Some((label.into(), Rc::new(callback)));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = Theme::label(theme.muted_foreground);
        let text = shimmer(&self.text, &style, theme.foreground, PERIOD);
        let text: Widget = if let Some(on_press) = self.on_press.clone() {
            Pressable::new(self.text.clone(), move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let row = Row::new([text.clone(), icon(Glyph::ChevronRight, 14.0, color)])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(4.0);
                Container::new().height(28.0).child(row).into()
            })
            .on_press(move || on_press())
            .into()
        } else {
            text
        };
        let mut parts = vec![text];
        if let Some((label, on_stop)) = self.stop.clone() {
            let stop = Button::new(label)
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Ghost);
            parts.push(stop.on_press(move || on_stop()).into());
        }
        let row = Row::new(parts).main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Semantics::new(row)
            .live_region(true)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ThinkingBar> for Widget {
    fn from(value: ThinkingBar) -> Self {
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
