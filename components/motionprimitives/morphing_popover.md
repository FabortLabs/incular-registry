# Morphing popover

A button that grows into a panel and back.

```sh
cargo incular add motionprimitives/morphing_popover
```

- Works with incular 0.1.6
- Also adds: button, focus_panel, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize},
    input::Input, motionprimitives::morphing_popover::MorphingPopover,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::with_text("Atlas");
    MorphingPopover::new("Rename", move |_, handle| {
        let handle = handle.clone();
        let save = Button::new("Save")
            .size(ButtonSize::Small)
            .on_press(move || handle.close());
        let form = Column::new([Widget::from(Input::new("Name", name.clone())), save.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(10.0);
        Container::new()
            .width(260.0)
            .padding(EdgeInsets::all(12.0))
            .child(form)
            .into()
    })
    .into()
}
```

## ui/motionprimitives/morphing_popover.rs

```rust
//! A button that grows into a panel and back.

use super::super::{
    button::{Button, ButtonVariant},
    focus_panel::focus_panel,
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedSize, BuildContext},
};
use std::{rc::Rc, time::Duration};

const DURATION: Duration = Duration::from_millis(300);

/// Closes the panel from within, and gives the focus back to the button.
#[derive(Clone)]
pub struct MorphingHandle {
    open: Signal<bool>,
    button: FocusNode,
    scope: FocusScopeNode,
}

impl MorphingHandle {
    pub fn close(&self) {
        self.open.set(false);
        self.button.request_focus();
    }
}

type Panel = Rc<dyn Fn(&BuildContext<'_>, &MorphingHandle) -> Widget>;

/// It stays in the page, so give it room to grow. Escape closes it.
#[derive(Clone)]
pub struct MorphingPopover {
    label: String,
    panel: Panel,
}

impl MorphingPopover {
    /// `label` is on the button.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        panel: impl Fn(&BuildContext<'_>, &MorphingHandle) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            panel: Rc::new(panel),
        }
    }

    fn build(&self, handle: &MorphingHandle, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let shown: Widget = if handle.open.get() {
            let escape = handle.clone();
            let panel = (self.panel)(context, handle);
            let panel = glide(0.0, 1.0, DURATION, move |shown| {
                Opacity::new(shown, panel.clone()).into()
            });
            focus_panel(handle.scope.clone(), panel, move || {
                escape.close();
                true
            })
        } else {
            let open = handle.open.clone();
            Button::new(self.label.clone())
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    open.set(true);
                })
                .into_pressable()
                .focus_node(handle.button.clone())
                .into()
        };
        let shape = AnimatedSize::new(DURATION, shown)
            .alignment(Alignment::TOP_LEFT)
            .clip_behavior(Clip::HardEdge);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.popover)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 2.0)),
            )
            .child(shape)
            .into()
    }
}

impl From<MorphingPopover> for Widget {
    fn from(value: MorphingPopover) -> Self {
        let handle = || MorphingHandle {
            open: Signal::new(false),
            button: FocusNode::new(),
            scope: FocusScopeNode::new(),
        };
        Self::with_mounted_value(handle, move |handle, context| value.build(handle, context))
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
