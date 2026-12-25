# Alert dialog

A question that must be answered before going on.

```sh
cargo incular add alert_dialog
```

- Works with incular 0.1.6
- Also adds: button, modal, theme

## Usage

```rust
use crate::ui::{alert_dialog::AlertDialog, button::{Button, ButtonVariant}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Delete account")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Delete your account?",
            "Your files and settings are removed for good.",
            open,
            || {},
        )
        .confirm("Delete")
        .destructive()
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## Examples

### Basic

The question, what follows from it, and two answers.

```rust
use crate::ui::{alert_dialog::AlertDialog, button::{Button, ButtonVariant}};
use incular::prelude::*;

pub fn basic() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Publish")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Publish this page?",
            "Everyone with the link can read it.",
            open,
            || {},
        )
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

### Your own answers

`confirm` and `cancel` name the buttons after what they do.

```rust
use crate::ui::{alert_dialog::AlertDialog, button::{Button, ButtonVariant}};
use incular::prelude::*;

pub fn answers() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Close the editor")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Save your changes?",
            "They are lost if you leave without saving.",
            open,
            || {},
        )
        .confirm("Save")
        .cancel("Keep editing")
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## ui/alert_dialog.rs

```rust
//! A question that must be answered before going on.

use super::{
    button::{Button, ButtonVariant},
    modal::{Modal, footer, heading, stacked},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Asks the user to confirm an action, bound to a signal you own.
///
/// Put it anywhere in the tree: it takes no space, and covers the window
/// while the signal is true. A click outside does not close it. The cancel
/// button gets focus first, and Escape cancels.
#[derive(Clone)]
pub struct AlertDialog {
    title: String,
    description: String,
    open: Signal<bool>,
    cancel: String,
    confirm: String,
    destructive: bool,
    on_cancel: Option<Rc<dyn Fn()>>,
    on_confirm: Rc<dyn Fn()>,
}

impl AlertDialog {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        open: Signal<bool>,
        on_confirm: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            open,
            cancel: "Cancel".into(),
            confirm: "Continue".into(),
            destructive: false,
            on_cancel: None,
            on_confirm: Rc::new(on_confirm),
        }
    }

    /// The label of the button that cancels. Defaults to "Cancel".
    #[must_use]
    pub fn cancel(mut self, label: impl Into<String>) -> Self {
        self.cancel = label.into();
        self
    }

    /// The label of the button that goes ahead: name the action, such as
    /// "Delete". Defaults to "Continue".
    #[must_use]
    pub fn confirm(mut self, label: impl Into<String>) -> Self {
        self.confirm = label.into();
        self
    }

    /// Marks an action that deletes or cannot be undone.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    #[must_use]
    pub fn on_cancel(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_cancel = Some(Rc::new(callback));
        self
    }

    fn answer(&self, confirmed: bool) {
        self.open.set(false);
        if confirmed {
            (self.on_confirm)();
        } else if let Some(on_cancel) = &self.on_cancel {
            on_cancel();
        }
    }

    fn panel(&self, theme: &Theme, window: Size) -> Widget {
        let (cancelled, confirmed) = (self.clone(), self.clone());
        let actions = footer(vec![
            Button::new(self.cancel.clone())
                .variant(ButtonVariant::Outline)
                .on_press(move || cancelled.answer(false))
                .into(),
            Button::new(self.confirm.clone())
                .variant(if self.destructive {
                    ButtonVariant::Destructive
                } else {
                    ButtonVariant::Primary
                })
                .on_press(move || confirmed.answer(true))
                .into(),
        ]);
        let text = heading(theme, &self.title, Some(&self.description));
        Container::new()
            .width(440.0f32.min(window.width - 32.0).max(0.0))
            .padding(EdgeInsets::all(24.0))
            .decoration(theme.popover_decoration())
            .child(stacked(vec![text, actions], 20.0))
            .into()
    }
}

impl From<AlertDialog> for Widget {
    fn from(value: AlertDialog) -> Self {
        let (alert, escape) = (value.clone(), value.clone());
        Modal::new(value.title, value.open, move |context, window| {
            alert.panel(&Theme::of(context), window)
        })
        .role(SemanticRole::AlertDialog)
        .dismissible(false)
        .on_escape(move || escape.answer(false))
        .into()
    }
}
```
