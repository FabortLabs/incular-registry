# Dialog stack

Dialogs that open one over the other, such as the steps of a wizard.

```sh
cargo incular add kibo/dialog_stack
```

- Works with incular 0.1.6
- Also adds: button, focus_panel, icon, letters, modal, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    kibo::dialog_stack::{DialogStack, DialogStackHandle, StackedDialog},
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

fn buttons(handle: &DialogStackHandle, back: &str, next: &str) -> Vec<Widget> {
    let (lower, upper) = (handle.clone(), handle.clone());
    vec![
        Button::new(back)
            .variant(ButtonVariant::Outline)
            .on_press(move || lower.back())
            .into(),
        Button::new(next).on_press(move || upper.next()).into(),
    ]
}

pub fn preview() -> Widget {
    let (open, at) = (Signal::new(false), Signal::new(0));
    let start = (open.clone(), at.clone());
    let button = Button::new("Create a project").on_press(move || {
        start.1.set(0);
        start.0.set(true);
    });
    let dialogs = [
        StackedDialog::new(
            "Name it",
            |_| text("A short name is best. It can be changed later."),
            |handle| buttons(handle, "Cancel", "Next"),
        )
        .description("Step 1 of 3"),
        StackedDialog::new(
            "Invite people",
            |_| text("They get a message with a link."),
            |handle| buttons(handle, "Back", "Next"),
        )
        .description("Step 2 of 3"),
        StackedDialog::new(
            "All set",
            |_| text("The project is ready to be opened."),
            |handle| buttons(handle, "Back", "Done"),
        )
        .description("Step 3 of 3"),
    ];
    Stack::new([
        Widget::from(button),
        DialogStack::new(dialogs, open, at).into(),
    ])
    .into()
}
```

## ui/kibo/dialog_stack.rs

```rust
//! Dialogs that open one over the other, such as the steps of a wizard.

use super::super::{
    button::{Button, ButtonVariant},
    focus_panel::focused_last,
    icon::{Glyph, icon},
    letters::position,
    modal::{Modal, footer, heading, stacked},
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeFocus, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

type Content = Rc<dyn Fn(&DialogStackHandle) -> Widget>;
type Actions = Rc<dyn Fn(&DialogStackHandle) -> Vec<Widget>>;

/// One of the dialogs.
#[derive(Clone)]
pub struct StackedDialog {
    title: String,
    description: Option<String>,
    content: Content,
    actions: Actions,
}

impl StackedDialog {
    /// `actions` are the buttons at the bottom.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        content: impl Fn(&DialogStackHandle) -> Widget + 'static,
        actions: impl Fn(&DialogStackHandle) -> Vec<Widget> + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            description: None,
            content: Rc::new(content),
            actions: Rc::new(actions),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Goes from dialog to dialog.
#[derive(Clone)]
pub struct DialogStackHandle {
    open: Signal<bool>,
    at: Signal<usize>,
    count: usize,
}

impl DialogStackHandle {
    /// Opens the next one. After the last, it closes all.
    pub fn next(&self) {
        let next = self.at.get_untracked() + 1;
        if next < self.count {
            self.at.set(next);
        } else {
            self.close();
        }
    }

    /// Goes back to the one below. Before the first, it closes all.
    pub fn back(&self) {
        match self.at.get_untracked().checked_sub(1) {
            Some(back) => {
                self.at.set(back);
            }
            None => self.close(),
        }
    }

    pub fn close(&self) {
        self.open.set(false);
    }
}

/// The dialogs, over the page while `open`. Escape goes back by one.
#[derive(Clone)]
pub struct DialogStack {
    dialogs: Rc<[StackedDialog]>,
    open: Signal<bool>,
    at: Signal<usize>,
    size: Size,
}

impl DialogStack {
    /// `at` is the number of the dialog on top, counted from 0. Set it to 0
    /// before you open them, to start again.
    #[must_use]
    pub fn new(
        dialogs: impl IntoIterator<Item = StackedDialog>,
        open: Signal<bool>,
        at: Signal<usize>,
    ) -> Self {
        Self {
            dialogs: dialogs.into_iter().collect(),
            open,
            at,
            size: Size::new(400.0, 260.0),
        }
    }

    /// The size of each dialog. All have the same, so that the lower ones
    /// look out evenly.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    fn handle(&self) -> DialogStackHandle {
        DialogStackHandle {
            open: self.open.clone(),
            at: self.at.clone(),
            count: self.dialogs.len(),
        }
    }

    fn dialog(&self, dialog: &StackedDialog, theme: &Theme) -> Widget {
        let handle = self.handle();
        let close = handle.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || close.close());
        let close = focused_last(close.into_pressable());
        let title = heading(theme, &dialog.title, dialog.description.as_deref());
        let content = stacked(
            vec![
                title,
                Expanded::new((dialog.content)(&handle)).into(),
                footer((dialog.actions)(&handle)),
            ],
            16.0,
        );
        Container::new()
            .decoration(theme.popover_decoration())
            .child(Stack::new([
                Positioned::fill(Padding::new(EdgeInsets::all(24.0), content)).into(),
                Widget::from(PositionedDirectional::new(close).top(8.0).end(8.0)),
            ]))
            .into()
    }

    fn build(&self, theme: &Theme, window: Size) -> Widget {
        /// How far a dialog looks out above the one over it.
        const STEP: f32 = 16.0;
        let at = self.at.get().min(self.dialogs.len().saturating_sub(1));
        let width = self.size.width.min(window.width - 32.0);
        let height = self.size.height.min(window.height - 96.0);
        let shown = self.dialogs.iter().take(at + 1).enumerate();
        let layers = shown.map(|(index, dialog)| {
            let depth = position(at - index);
            let dialog = SizedBox::new()
                .width(width)
                .height(height)
                .child(self.dialog(dialog, theme));
            let lower = index < at;
            // Those below are only seen.
            let dialog = ExcludeFocus::new(ExcludeSemantics::new(dialog).excluding(lower));
            let dialog = IgnorePointer::new(dialog.excluding(lower)).ignoring(lower);
            let dialog: Widget = dialog.into();
            let from = if index == 0 { 0.0 } else { depth - 1.0 };
            let time = Duration::from_millis(250);
            let dialog = glide(from, depth, time, move |depth| {
                let light = if depth < 0.0 { 1.0 + depth } else { 1.0 };
                let smaller = Transform::scale(depth.mul_add(-0.05, 1.0), dialog.clone());
                let moved = Transform::translation(Offset::new(0.0, -depth * STEP * 1.4), smaller);
                Opacity::new(light.clamp(0.0, 1.0), moved).into()
            });
            KeyedSubtree::new(ValueKey::new(index), dialog)
        });
        Stack::new(layers.collect::<Vec<KeyedSubtree>>())
            .clip_behavior(Clip::None)
            .into()
    }
}

impl From<DialogStack> for Widget {
    fn from(value: DialogStack) -> Self {
        let label = value
            .dialogs
            .first()
            .map_or_else(String::new, |dialog| dialog.title.clone());
        let (open, back) = (value.open.clone(), value.handle());
        Modal::new(label, open, move |context, window| {
            let (stack, theme) = (value.clone(), Theme::of(context));
            Builder::new(move |_| stack.build(&theme, window)).into()
        })
        .on_escape(move || back.back())
        .into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
