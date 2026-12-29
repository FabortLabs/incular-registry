# Dialog

An outlined window over the page.

```sh
cargo incular add neobrutalism/dialog
```

- Works with incular 0.1.6
- Also adds: modal, neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new(
        "Throw it all away?",
        "Your three drafts go with it.",
        open.clone(),
        move || {
            let (keep, throw) = (open.clone(), open.clone());
            vec![
                Button::new("Keep")
                    .variant(ButtonVariant::Neutral)
                    .on_press(move || {
                        keep.set(false);
                    })
                    .into(),
                Button::new("Throw away")
                    .on_press(move || {
                        throw.set(false);
                    })
                    .into(),
            ]
        },
    );
    let button = Button::new("Empty the bin").on_press(move || {
        show.set(true);
    });
    Row::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
```

## ui/neobrutalism/dialog.rs

```rust
//! An outlined window over the page.

use super::{
    super::{
        modal::{Modal, footer, heading, stacked},
        theme::Theme,
    },
    brutal::{Brutal, SHADOW},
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
        let head = heading(theme, &self.title, Some(&self.description));
        Container::new()
            .width(420.0_f32.min(room.width - 32.0).max(0.0))
            .padding(EdgeInsets::all(24.0))
            .decoration(Brutal::of(theme).decoration(theme.background, SHADOW))
            .child(stacked(vec![head, footer((self.actions)())], 20.0))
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

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
