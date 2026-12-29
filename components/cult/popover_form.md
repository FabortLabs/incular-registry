# Popover form

A button that opens a short form, and says thanks for it.

```sh
cargo incular add cult/popover_form
```

- Works with incular 0.1.6
- Also adds: button, icon, popover, textarea, theme

## Usage

```rust
use crate::ui::cult::popover_form::PopoverForm;
use incular::prelude::*;

pub fn preview() -> Widget {
    PopoverForm::new("Feedback", |_text| {
        // Send it here.
    })
    .into()
}
```

## ui/cult/popover_form.rs

```rust
//! A button that opens a short form, and says thanks for it.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    popover::{Popover, PopoverHandle},
    textarea::Textarea,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// For feedback and the like. Empty text cannot be sent.
#[derive(Clone)]
pub struct PopoverForm {
    title: String,
    submit: String,
    thanks: String,
    on_submit: Rc<dyn Fn(String)>,
}

impl PopoverForm {
    /// `title` is on the button and names the field.
    #[must_use]
    pub fn new(title: impl Into<String>, on_submit: impl Fn(String) + 'static) -> Self {
        Self {
            title: title.into(),
            submit: "Send".into(),
            thanks: "Thank you!".into(),
            on_submit: Rc::new(on_submit),
        }
    }

    /// What the button in the form says, and what is shown afterwards.
    #[must_use]
    pub fn words(mut self, submit: impl Into<String>, thanks: impl Into<String>) -> Self {
        self.submit = submit.into();
        self.thanks = thanks.into();
        self
    }

    fn form(&self, text: &TextEditingController, sent: &Signal<bool>) -> Widget {
        let (form, field, sent) = (self.clone(), text.clone(), sent.clone());
        Column::new([
            Widget::from(Textarea::new(self.title.clone(), text.clone())),
            Button::new(self.submit.clone())
                .on_press(move || {
                    let text = field.text().trim().to_owned();
                    if !text.is_empty() {
                        field.clear();
                        sent.set(true);
                        (form.on_submit)(text);
                    }
                })
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
    }

    fn done(&self, theme: &Theme, popover: &PopoverHandle) -> Widget {
        let popover = popover.clone();
        let thanks = Semantics::new(
            Text::new(self.thanks.clone()).style(Theme::label(theme.popover_foreground)),
        )
        .live_region(true);
        Column::new([
            icon(Glyph::Check, 32.0, theme.popover_foreground),
            thanks.into(),
            Button::new("Close")
                .variant(ButtonVariant::Outline)
                .on_press(move || popover.close())
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
    }

    fn build(&self, text: &TextEditingController) -> Widget {
        let trigger = Button::new(self.title.clone()).variant(ButtonVariant::Outline);
        let (form, text) = (self.clone(), text.clone());
        Popover::new(trigger, move |_, popover| {
            let (form, text, popover) = (form.clone(), text.clone(), popover.clone());
            // Opening it again starts over, with the text not yet sent.
            let panel = Widget::with_mounted_value(
                || Signal::new(false),
                move |sent, context| {
                    if sent.get() {
                        form.done(&Theme::of(context), &popover)
                    } else {
                        form.form(&text, sent)
                    }
                },
            );
            SizedBox::new().width(280.0).child(panel).into()
        })
        .into()
    }
}

impl From<PopoverForm> for Widget {
    fn from(value: PopoverForm) -> Self {
        Self::with_mounted_value(TextEditingController::new, move |text, _| value.build(text))
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
