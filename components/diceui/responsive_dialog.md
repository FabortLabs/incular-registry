# Responsive dialog

A dialog that is a drawer in a narrow window.

```sh
cargo incular add diceui/responsive_dialog
```

- Works with incular 0.1.6
- Also adds: dialog, drawer

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::responsive_dialog::ResponsiveDialog, input::Input,
};
use incular::prelude::*;

fn example(narrow: f32) -> Widget {
    let (open, name) = (Signal::new(false), TextEditingController::with_text("Ada"));
    let start = open.clone();
    let button = Button::new("Edit your name").on_press(move || {
        start.set(true);
    });
    let close = open.clone();
    let dialog = ResponsiveDialog::new("Your name", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Everyone in your team can see it.")
    .actions(move || {
        let (cancel, save) = (close.clone(), close.clone());
        vec![
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    cancel.set(false);
                })
                .into(),
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    })
    .narrow_below(narrow);
    Column::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}

pub fn preview() -> Widget {
    example(300.0)
}

/// In a narrow window
pub fn narrow() -> Widget {
    example(4000.0)
}
```

## Examples

### In a narrow window

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::responsive_dialog::ResponsiveDialog, input::Input,
};
use incular::prelude::*;

fn example(narrow: f32) -> Widget {
    let (open, name) = (Signal::new(false), TextEditingController::with_text("Ada"));
    let start = open.clone();
    let button = Button::new("Edit your name").on_press(move || {
        start.set(true);
    });
    let close = open.clone();
    let dialog = ResponsiveDialog::new("Your name", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Everyone in your team can see it.")
    .actions(move || {
        let (cancel, save) = (close.clone(), close.clone());
        vec![
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    cancel.set(false);
                })
                .into(),
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    })
    .narrow_below(narrow);
    Column::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}

pub fn narrow() -> Widget {
    example(4000.0)
}
```

## ui/diceui/responsive_dialog.rs

```rust
//! A dialog that is a drawer in a narrow window.

use super::super::{dialog::Dialog, drawer::Drawer};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

type Content = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;
type Actions = Rc<dyn Fn() -> Vec<Widget>>;

/// Bound to a signal you own, like `Dialog`. Put it anywhere in the tree.
#[derive(Clone)]
pub struct ResponsiveDialog {
    title: String,
    open: Signal<bool>,
    description: Option<String>,
    content: Content,
    actions: Option<Actions>,
    narrow: f32,
}

impl ResponsiveDialog {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            description: None,
            content: Rc::new(content),
            actions: None,
            narrow: 640.0,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Buttons at the bottom.
    #[must_use]
    pub fn actions(mut self, actions: impl Fn() -> Vec<Widget> + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    /// Below which width of the window it is a drawer.
    #[must_use]
    pub fn narrow_below(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    fn drawer(&self) -> Widget {
        let content = self.content.clone();
        let title = self.title.clone();
        let mut drawer = Drawer::new(title, self.open.clone(), move |context| content(context));
        if let Some(description) = &self.description {
            drawer = drawer.description(description.clone());
        }
        if let Some(actions) = self.actions.clone() {
            drawer = drawer.actions(move || actions());
        }
        drawer.into()
    }

    fn dialog(&self) -> Widget {
        let content = self.content.clone();
        let mut dialog = Dialog::new(self.title.clone(), self.open.clone())
            .content(move |context| content(context));
        if let Some(description) = &self.description {
            dialog = dialog.description(description.clone());
        }
        if let Some(actions) = self.actions.clone() {
            dialog = dialog.actions(move || actions());
        }
        dialog.into()
    }
}

impl From<ResponsiveDialog> for Widget {
    fn from(value: ResponsiveDialog) -> Self {
        Builder::new(move |context| {
            if MediaQuery::of(context).viewport.width < value.narrow {
                value.drawer()
            } else {
                value.dialog()
            }
        })
        .into()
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
