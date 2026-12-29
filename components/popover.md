# Popover

A panel of any content that opens next to a button.

```sh
cargo incular add popover
```

- Works with incular 0.1.6
- Also adds: button, focus_panel, popup, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input, popover::Popover,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let width = TextEditingController::with_text("320");
    let trigger = Button::new("Resize").variant(ButtonVariant::Outline);
    Popover::new(trigger, move |_, popover| {
        let popover = popover.clone();
        Container::new()
            .width(220.0)
            .child(
                Column::new([
                    Widget::from(Input::new("Width", width.clone())),
                    Button::new("Apply")
                        .on_press(move || popover.close())
                        .into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0),
            )
            .into()
    })
    .into()
}
```

## Examples

### Aligned

To the start, the middle or the end of its button.

```rust
use crate::ui::{
    badge::Badge, button::{Button, ButtonVariant},
    popover::Popover, popup::PopupAlign,
};
use incular::prelude::*;

pub fn aligned() -> Widget {
    let popover = |label: &str, align| {
        Popover::new(
            Button::new(label).variant(ButtonVariant::Outline),
            |_, _| Badge::new("Here").into(),
        )
        .align(align)
    };
    Row::new([
        popover("Start", PopupAlign::Start),
        popover("Center", PopupAlign::Center),
        popover("End", PopupAlign::End),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

## ui/popover.rs

```rust
//! A panel of any content that opens next to a button.

use super::{
    button::Button,
    focus_panel::focus_panel,
    popup::{Popup, PopupAlign},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// Closes the popover that owns it.
#[derive(Clone)]
pub struct PopoverHandle {
    controller: MenuController,
    trigger: FocusNode,
    panel: FocusScopeNode,
}

impl PopoverHandle {
    /// Closes the popover and returns focus to its button.
    pub fn close(&self) {
        self.controller.close();
        self.trigger.request_focus();
    }
}

type Content = Rc<dyn Fn(&BuildContext<'_>, &PopoverHandle) -> Widget>;

/// A button that opens a panel. Opening moves focus into the panel; Escape,
/// a click elsewhere or [`PopoverHandle::close`] closes it.
#[derive(Clone)]
pub struct Popover {
    trigger: Button,
    content: Content,
    align: PopupAlign,
    on_open: Option<Rc<dyn Fn()>>,
}

/// The state one mounted popover keeps between builds.
struct Local {
    handle: PopoverHandle,
    open: Signal<bool>,
}

impl Popover {
    /// `trigger` opens the panel; its own `on_press` is not called.
    #[must_use]
    pub fn new(
        trigger: Button,
        content: impl Fn(&BuildContext<'_>, &PopoverHandle) -> Widget + 'static,
    ) -> Self {
        Self {
            trigger,
            content: Rc::new(content),
            align: PopupAlign::default(),
            on_open: None,
        }
    }

    #[must_use]
    pub fn align(mut self, align: PopupAlign) -> Self {
        self.align = align;
        self
    }

    /// Called just before the panel is first drawn.
    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let open = local.open.get();
        let controller = local.handle.controller.clone();
        let trigger = self
            .trigger
            .clone()
            .into_pressable()
            .focus_node(local.handle.trigger.clone())
            .semantics(move |semantics| semantics.expanded(open))
            .on_press(move || {
                if controller.is_open() {
                    controller.close();
                } else {
                    controller.open(None);
                }
            });
        let (content, handle) = (self.content.clone(), local.handle.clone());
        let (opened, closed) = (local.open.clone(), local.open.clone());
        let on_open = self.on_open.clone();
        Popup::new(local.handle.controller.clone(), trigger, move |context| {
            panel(&content, &handle, context)
        })
        .align(self.align)
        .on_open(move || {
            if let Some(on_open) = &on_open {
                on_open();
            }
            opened.set(true);
        })
        .on_close(move || {
            closed.set(false);
        })
        .build(context)
    }
}

fn panel(content: &Content, handle: &PopoverHandle, context: &BuildContext<'_>) -> Widget {
    let theme = Theme::of(context);
    let panel = Container::new()
        .padding(EdgeInsets::all(16.0))
        .decoration(theme.popover_decoration())
        .child(content(context, handle));
    let escape = handle.clone();
    focus_panel(handle.panel.clone(), panel, move || {
        escape.close();
        true
    })
}

impl From<Popover> for Widget {
    fn from(value: Popover) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                handle: PopoverHandle {
                    controller: MenuController::new(),
                    trigger: FocusNode::new(),
                    panel: FocusScopeNode::new(),
                },
                open: Signal::new(false),
            },
            move |local, context| value.build(local, context),
            |local| local.handle.controller.close(),
        )
    }
}
```
