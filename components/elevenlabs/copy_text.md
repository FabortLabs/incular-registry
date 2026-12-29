# Copy text

A button that copies a text, and says that it did.

```sh
cargo incular add elevenlabs/copy_text
```

- Works with incular 0.1.6
- Also adds: button, clipboard, countdown, icon

## ui/elevenlabs/copy_text.rs

```rust
//! A button that copies a text, and says that it did.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    clipboard::Clipboard,
    countdown::countdown,
    icon::{Glyph, icon},
};
use incular::prelude::*;
use std::time::Duration;

/// It is disabled while there is no text.
#[must_use]
pub fn copy_text(text: impl Into<String>) -> Widget {
    let text = text.into();
    Widget::with_mounted_value(
        || Signal::new(false),
        move |copied, context| {
            let (clipboard, own, text) = (Clipboard::of(context), copied.clone(), text.clone());
            let done = copied.get();
            let button = Button::new(if done { "Copied" } else { "Copy" })
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Ghost)
                .enabled(!text.is_empty())
                .on_press(move || {
                    if clipboard.write(&text) {
                        own.set(true);
                    }
                });
            if !done {
                return button.into();
            }
            let button = button.leading(|color| icon(Glyph::Check, 14.0, color));
            let own = copied.clone();
            let end = move || {
                own.set(false);
            };
            countdown(Duration::from_secs(2), end, move |_| button.clone().into())
        },
    )
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
