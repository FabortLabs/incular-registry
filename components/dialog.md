# Dialog

A window over the page that must be answered or closed first.

```sh
cargo incular add dialog
```

- Works with incular 0.1.6
- Also adds: button, focus_panel, icon, modal, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new("Delete project?", open.clone())
        .description("This removes the project and its files. It cannot be undone.")
        .actions(move || {
            let (cancel, delete) = (open.clone(), open.clone());
            vec![
                Button::new("Cancel")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        cancel.set(false);
                    })
                    .into(),
                Button::new("Delete")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || {
                        delete.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(Button::new("Delete project").on_press(move || {
            show.set(true);
        })),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## Examples

### Content

Anything can be between the description and the actions, such as a field.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    dialog::Dialog, input::Input,
};
use incular::prelude::*;

pub fn content() -> Widget {
    let open = Signal::new(false);
    let (show, save) = (open.clone(), open.clone());
    let name = TextEditingController::with_text("Untitled");
    let dialog = Dialog::new("Rename the file", open)
        .content(move |_| Input::new("Name", name.clone()).into())
        .actions(move || {
            let save = save.clone();
            vec![
                Button::new("Rename")
                    .on_press(move || {
                        save.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(
            Button::new("Rename")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

### Has to be answered

With `dismissible(false)` neither Escape nor a click outside closes it.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn required() -> Widget {
    let open = Signal::new(false);
    let (show, accept) = (open.clone(), open.clone());
    let dialog = Dialog::new("The terms have changed", open)
        .description("Accept them to go on.")
        .dismissible(false)
        .actions(move || {
            let accept = accept.clone();
            vec![
                Button::new("Accept")
                    .on_press(move || {
                        accept.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(
            Button::new("Go on")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## ui/dialog.rs

```rust
//! A window over the page that must be answered or closed first.

use super::{
    button::{Button, ButtonVariant},
    focus_panel::focused_last,
    icon::{Glyph, icon},
    modal::{Modal, footer, heading, stacked},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, IntrinsicHeight},
};
use std::rc::Rc;

type Content = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// A modal dialog bound to a signal you own.
///
/// Put it anywhere in the tree: it takes no space, and covers the window
/// while the signal is true. Focus moves into the dialog, stays there and
/// goes back when it closes.
#[derive(Clone)]
pub struct Dialog {
    title: String,
    open: Signal<bool>,
    description: Option<String>,
    content: Option<Content>,
    actions: Option<Rc<dyn Fn() -> Vec<Widget>>>,
    width: f32,
    dismissible: bool,
}

impl Dialog {
    #[must_use]
    pub fn new(title: impl Into<String>, open: Signal<bool>) -> Self {
        Self {
            title: title.into(),
            open,
            description: None,
            content: None,
            actions: None,
            width: 440.0,
            dismissible: true,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Content under the description, built when the dialog opens.
    #[must_use]
    pub fn content(mut self, content: impl Fn(&BuildContext<'_>) -> Widget + 'static) -> Self {
        self.content = Some(Rc::new(content));
        self
    }

    /// Buttons at the bottom right. They close the dialog by setting its
    /// signal to false.
    #[must_use]
    pub fn actions(mut self, actions: impl Fn() -> Vec<Widget> + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    /// The widest the dialog gets.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Whether Escape, a click outside and a close button close the dialog.
    /// Turn it off when the user has to pick an action.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    fn window_panel(&self, context: &BuildContext<'_>, window: Size) -> Widget {
        const MARGIN: f32 = 16.0;
        Container::new()
            .constraints(Constraints::new(
                0.0,
                self.width
                    .min(2.0f32.mul_add(-MARGIN, window.width).max(0.0)),
                0.0,
                2.0f32.mul_add(-MARGIN, window.height).max(0.0),
            ))
            .child(self.panel(&Theme::of(context), context))
            .into()
    }

    fn panel(&self, theme: &Theme, context: &BuildContext<'_>) -> Widget {
        let mut sections = vec![heading(theme, &self.title, self.description.as_deref())];
        sections.extend(self.content.as_ref().map(|content| {
            Flexible::new(IntrinsicHeight::new(SingleChildScrollView::new(content(
                context,
            ))))
            .into()
        }));
        sections.extend(self.actions.as_ref().map(|actions| footer(actions())));
        let mut layers: Vec<Widget> = vec![
            Container::new()
                .padding(EdgeInsets::all(24.0))
                .decoration(theme.popover_decoration())
                .child(stacked(sections, 20.0))
                .into(),
        ];
        if self.dismissible {
            let open = self.open.clone();
            let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    open.set(false);
                });
            layers.push(
                Positioned::new(focused_last(close.into_pressable()))
                    .top(12.0)
                    .right(12.0)
                    .into(),
            );
        }
        Stack::new(layers).into()
    }
}

impl From<Dialog> for Widget {
    fn from(value: Dialog) -> Self {
        Modal::new(value.title.clone(), value.open.clone(), {
            let dialog = value.clone();
            move |context, window| dialog.window_panel(context, window)
        })
        .dismissible(value.dismissible)
        .into()
    }
}
```
