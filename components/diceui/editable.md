# Editable

Text that turns into a field when it is pressed.

```sh
cargo incular add diceui/editable
```

- Works with incular 0.1.6
- Also adds: input, pressable, theme

## Usage

```rust
use crate::ui::diceui::editable::Editable;
use incular::prelude::*;

pub fn preview() -> Widget {
    let title = Signal::new("Plans for the summer".to_owned());
    let editable = Editable::new("Title", title);
    SizedBox::new().width(280.0).child(editable).into()
}
```

## Examples

### Empty

```rust
use crate::ui::diceui::editable::Editable;
use incular::prelude::*;

pub fn empty() -> Widget {
    let editable =
        Editable::new("Nickname", Signal::new(String::new())).placeholder("Add a nickname");
    SizedBox::new().width(280.0).child(editable).into()
}
```

## ui/diceui/editable.rs

```rust
//! Text that turns into a field when it is pressed.

use super::super::{input::Input, pressable::Pressable, theme::Theme};
use incular::{prelude::*, text::TextSelection};
use std::rc::Rc;

type OnSubmit = Rc<dyn Fn(String)>;

/// Enter keeps the change, and so does going elsewhere. Escape takes it back.
#[derive(Clone)]
pub struct Editable {
    label: String,
    text: Signal<String>,
    placeholder: String,
    enabled: bool,
    on_submit: Option<OnSubmit>,
}

#[derive(Clone)]
struct Local {
    editing: Signal<bool>,
    draft: TextEditingController,
    field: FocusNode,
    shown: FocusNode,
}

impl Editable {
    #[must_use]
    pub fn new(label: impl Into<String>, text: Signal<String>) -> Self {
        Self {
            label: label.into(),
            text,
            placeholder: "Empty".into(),
            enabled: true,
            on_submit: None,
        }
    }

    /// Shown while there is no text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with a text that has changed.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    fn keep(&self, local: &Local) {
        if !local.editing.set(false) {
            return;
        }
        let text = local.draft.text().trim().to_owned();
        if self.text.set(text.clone())
            && let Some(on_submit) = &self.on_submit
        {
            on_submit(text);
        }
    }

    fn field(&self, local: &Local) -> Widget {
        let (submit, leave, inside) = (self.clone(), self.clone(), local.clone());
        let (sent, escaped) = (local.clone(), local.clone());
        let input = Input::new(self.label.clone(), local.draft.clone())
            .placeholder(self.placeholder.clone())
            .focus_node(local.field.clone())
            .on_submit(move |_| {
                submit.keep(&sent);
                sent.shown.request_focus();
            })
            .on_key(move |event| {
                let escapes = event.code == Code::Escape;
                if escapes {
                    escaped.editing.set(false);
                    escaped.shown.request_focus();
                }
                escapes
            });
        Focus::new(input)
            .can_request_focus(false)
            .include_semantics(false)
            .on_focus_change(move |focused| {
                if !focused {
                    leave.keep(&inside);
                }
            })
            .into()
    }

    fn shown(&self, local: &Local) -> Widget {
        let (text, placeholder) = (self.text.get(), self.placeholder.clone());
        let (spoken, start) = (text.clone(), local.clone());
        let before = text.clone();
        Pressable::new(format!("Edit {}", self.label), move |theme, state| {
            let (words, color) = if text.is_empty() {
                (&placeholder, theme.muted_foreground)
            } else {
                (&text, theme.foreground)
            };
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            Container::new()
                .height(36.0)
                .padding(EdgeInsets::symmetric(13.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Text::new(words.clone())
                        .style(Theme::text(color))
                        .max_lines(Some(1))
                        .overflow(TextOverflow::Ellipsis),
                )
                .into()
        })
        .enabled(self.enabled)
        .focus_node(local.shown.clone())
        .semantics(move |semantics| semantics.value(spoken.clone()))
        .on_press(move || {
            start.draft.set_text(before.clone());
            start.draft.set_selection(TextSelection {
                base: 0,
                extent: before.len(),
            });
            start.editing.set(true);
            start.field.request_focus();
        })
        .into()
    }
}

impl From<Editable> for Widget {
    fn from(value: Editable) -> Self {
        Self::with_mounted_value(
            || Local {
                editing: Signal::new(false),
                draft: TextEditingController::new(),
                field: FocusNode::new(),
                shown: FocusNode::new(),
            },
            move |local, _| {
                if local.editing.get() {
                    value.field(local)
                } else {
                    value.shown(local)
                }
            },
        )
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
