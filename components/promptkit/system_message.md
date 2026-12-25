# System message

A notice between the messages of a chat, with something to do about it.

```sh
cargo incular add promptkit/system_message
```

- Works with incular 0.1.6
- Also adds: button, marks, theme

## Usage

```rust
use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn preview() -> Widget {
    SystemMessage::new(Notice::Info, "Ada can read this folder now.").into()
}
```

## Examples

### Warning

```rust
use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn warning() -> Widget {
    SystemMessage::new(Notice::Warning, "This chat is almost full.").into()
}
```

### Error

```rust
use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn error() -> Widget {
    SystemMessage::new(Notice::Error, "The answer did not come through.").into()
}
```

### Filled

```rust
use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn filled() -> Widget {
    SystemMessage::new(Notice::Info, "A new model is ready.")
        .filled()
        .into()
}
```

### Action

```rust
use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn action() -> Widget {
    SystemMessage::new(Notice::Error, "The answer did not come through.")
        .action("Try again", || {})
        .into()
}
```

## ui/promptkit/system_message.rs

```rust
//! A notice between the messages of a chat, with something to do about it.

use super::super::{
    button::{Button, ButtonSize},
    marks::{Mark, mark},
    theme::{Theme, hex, mix},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Notice {
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Clone)]
pub struct SystemMessage {
    notice: Notice,
    text: String,
    filled: bool,
    action: Option<(String, Rc<dyn Fn()>)>,
}

impl SystemMessage {
    #[must_use]
    pub fn new(notice: Notice, text: impl Into<String>) -> Self {
        Self {
            notice,
            text: text.into(),
            filled: false,
            action: None,
        }
    }

    /// Draws a tinted box instead of an outline.
    #[must_use]
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self
    }

    /// Adds a button.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (sign, tone) = match self.notice {
            Notice::Info => (Mark::Info, theme.muted_foreground),
            Notice::Warning => (Mark::Warning, hex(0xd9_77_06)),
            Notice::Error => (Mark::Alert, hex(0xdc_26_26)),
        };
        // Mixed with the text colour, it can be read on light and dark.
        let color = mix(tone, theme.foreground, 40);
        let (fill, line) = if self.filled {
            (mix(theme.background, tone, 12), Color::TRANSPARENT)
        } else {
            (theme.background, mix(theme.background, tone, 50))
        };
        let text = Text::new(self.text.clone()).style(Theme::text(color));
        let mut parts: Vec<Widget> = vec![mark(sign, 16.0, color), Expanded::new(text).into()];
        if let Some((label, on_press)) = self.action.clone() {
            let button = Button::new(label).size(ButtonSize::Small);
            parts.push(button.on_press(move || on_press()).into());
        }
        let row = Container::new()
            .constraints(Constraints::new(0.0, f32::INFINITY, 48.0, f32::INFINITY))
            .padding(EdgeInsetsDirectional::only(14.0, 7.0, 8.0, 7.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, line))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(Row::new(parts).spacing(12.0));
        let role = if self.notice == Notice::Error {
            SemanticRole::Alert
        } else {
            SemanticRole::Status
        };
        Semantics::new(row)
            .role(role)
            .label(self.text.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<SystemMessage> for Widget {
    fn from(value: SystemMessage) -> Self {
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
