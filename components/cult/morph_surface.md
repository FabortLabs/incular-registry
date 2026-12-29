# Morph surface

A small bar that grows into a place to write, and back when it is sent.

```sh
cargo incular add cult/morph_surface
```

- Works with incular 0.1.6
- Also adds: button, motion, textarea, theme

## Usage

```rust
use crate::ui::cult::morph_surface::MorphSurface;
use incular::prelude::*;

pub fn preview() -> Widget {
    MorphSurface::new("Ask something", |_| {}).into()
}
```

## ui/cult/morph_surface.rs

```rust
//! A small bar that grows into a place to write, and back when it is sent.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    motion::glide,
    textarea::Textarea,
    theme::Theme,
};
use incular::{config::Clip, prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// How long it takes to change its shape.
const DURATION: Duration = Duration::from_millis(250);

#[derive(Clone)]
pub struct MorphSurface {
    label: String,
    thanks: String,
    on_send: Rc<dyn Fn(String)>,
}

#[derive(Clone)]
struct Local {
    open: Signal<bool>,
    sent: Signal<bool>,
    text: TextEditingController,
    /// The keyboard goes with the shape: to the field and back to the bar.
    field: FocusNode,
    bar: FocusNode,
}

impl Local {
    fn close(&self) {
        self.open.set(false);
        self.bar.request_focus();
    }
}

impl MorphSurface {
    /// `label` is on the bar and names the field.
    #[must_use]
    pub fn new(label: impl Into<String>, on_send: impl Fn(String) + 'static) -> Self {
        Self {
            label: label.into(),
            thanks: "Sent. Thank you!".into(),
            on_send: Rc::new(on_send),
        }
    }

    /// What the bar says once something was sent.
    #[must_use]
    pub fn thanks(mut self, thanks: impl Into<String>) -> Self {
        self.thanks = thanks.into();
        self
    }

    fn form(&self, local: &Local) -> Widget {
        let (cancel, send, own) = (local.clone(), local.clone(), self.clone());
        let buttons = Row::new([
            Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(move || {
                    cancel.close();
                }),
            Button::new("Send")
                .size(ButtonSize::Small)
                .on_press(move || {
                    let text = send.text.text().trim().to_owned();
                    if !text.is_empty() {
                        send.text.clear();
                        send.sent.set(true);
                        send.close();
                        (own.on_send)(text);
                    }
                }),
        ])
        .main_axis_alignment(MainAxisAlignment::End)
        .spacing(8.0);
        let (field, escape) = (local.field.clone(), local.clone());
        let area = Textarea::new(self.label.clone(), local.text.clone()).input(move |input| {
            input.focus_node(field).on_key(move |event| {
                let escapes = event.code == Code::Escape;
                if escapes {
                    escape.close();
                }
                escapes
            })
        });
        let form = Column::new([Widget::from(area), buttons.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let form = Padding::new(EdgeInsets::all(8.0), form);
        let form = SizedBox::new().width(320.0).child(form);
        glide(0.0, 1.0, DURATION, move |shown| {
            Opacity::new(shown, form.clone()).into()
        })
    }

    fn bar(&self, local: &Local, theme: &Theme) -> Widget {
        let (open, field) = (local.open.clone(), local.field.clone());
        let button = Button::new(self.label.clone())
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_press(move || {
                open.set(true);
                field.request_focus();
            })
            .into_pressable()
            .focus_node(local.bar.clone());
        let mut parts = Vec::new();
        if local.sent.get() {
            let thanks = Text::new(self.thanks.clone()).style(Theme::small(theme.muted_foreground));
            let thanks = Semantics::new(thanks).live_region(true);
            parts.push(Padding::new(EdgeInsets::only(12.0, 0.0, 0.0, 0.0), thanks).into());
        }
        parts.push(Widget::from(button));
        let bar = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        Padding::new(EdgeInsets::all(4.0), bar).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let is_open = local.open.get();
        let shown = if is_open {
            self.form(local)
        } else {
            self.bar(local, theme)
        };
        let sized = AnimatedSize::new(DURATION, shown)
            .alignment(Alignment::BOTTOM_CENTER)
            .clip_behavior(Clip::HardEdge);
        let radius = theme.radius * 1.5;
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius))
                    .box_shadow(Theme::elevation()),
            )
            .child(sized)
            .into()
    }
}

impl From<MorphSurface> for Widget {
    fn from(value: MorphSurface) -> Self {
        let local = || Local {
            open: Signal::new(false),
            sent: Signal::new(false),
            text: TextEditingController::new(),
            field: FocusNode::new(),
            bar: FocusNode::new(),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
