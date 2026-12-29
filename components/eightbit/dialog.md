# Dialog

A blocky window over the page.

```sh
cargo incular add eightbit/dialog
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, modal, theme

## Usage

```rust
use crate::ui::eightbit::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new(
        "Leave the dungeon?",
        "What you did not save is lost.",
        open.clone(),
        move || {
            let (stay, leave) = (open.clone(), open.clone());
            vec![
                Button::new("Stay")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        stay.set(false);
                    })
                    .into(),
                Button::new("Leave")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || {
                        leave.set(false);
                    })
                    .into(),
            ]
        },
    );
    let button = Button::new("Go up").on_press(move || {
        show.set(true);
    });
    Row::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
```

## ui/eightbit/dialog.rs

```rust
//! A blocky window over the page.

use super::{
    super::{
        modal::{Modal, footer, stacked},
        theme::Theme,
    },
    pixel::{frame, words},
};
use incular::prelude::*;
use std::rc::Rc;

/// Shown while `open` is true. Escape and a click outside close it.
#[derive(Clone)]
pub struct Dialog {
    title: String,
    description: String,
    open: Signal<bool>,
    actions: Rc<dyn Fn() -> Vec<Widget>>,
}

impl Dialog {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        open: Signal<bool>,
        actions: impl Fn() -> Vec<Widget> + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            open,
            actions: Rc::new(actions),
        }
    }

    fn window(&self, theme: &Theme, room: Size) -> Widget {
        let title = words(self.title.clone(), theme.popover_foreground, 16.0);
        let title = Semantics::new(title).header(true);
        let description = words(self.description.clone(), theme.muted_foreground, 12.0);
        let parts = vec![title.into(), description.into(), footer((self.actions)())];
        let window = Padding::new(EdgeInsets::all(20.0), stacked(parts, 16.0));
        SizedBox::new()
            .width(420.0_f32.min(room.width - 32.0).max(0.0))
            .child(frame(window, theme.popover, theme.foreground))
            .into()
    }
}

impl From<Dialog> for Widget {
    fn from(value: Dialog) -> Self {
        let (title, open) = (value.title.clone(), value.open.clone());
        Modal::new(title, open, move |context, room| {
            value.window(&Theme::of(context), room)
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
