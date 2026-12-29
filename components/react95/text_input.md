# Text input

A sunken text field for one line.

```sh
cargo incular add react95/text_input
```

- Works with incular 0.1.6
- Also adds: pressable, react95/classic, theme

## Usage

```rust
use crate::ui::react95::text_input::TextInput;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextInput::new("Program", TextEditingController::new())
        .placeholder("The name of a program or folder")
        .into()
}
```

## Examples

### Disabled

```rust
use crate::ui::react95::text_input::TextInput;
use incular::prelude::*;

pub fn disabled() -> Widget {
    TextInput::new("Path", TextEditingController::with_text("C:\\Games"))
        .enabled(false)
        .into()
}
```

## ui/react95/text_input.rs

```rust
//! A sunken text field for one line.

use super::{
    super::{
        pressable::focus_ring,
        theme::{Theme, mix},
    },
    classic::{BEVEL, Classic, Edge, bevel},
};
use incular::{
    controls::text_context_menu::default_text_context_menu_builder, prelude::*,
    widgets::EditableText,
};
use std::rc::Rc;

/// The text is in a controller you own.
#[derive(Clone)]
pub struct TextInput {
    controller: TextEditingController,
    label: String,
    placeholder: String,
    enabled: bool,
    on_submit: Option<Rc<dyn Fn(String)>>,
}

impl TextInput {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, controller: TextEditingController) -> Self {
        Self {
            controller,
            label: label.into(),
            placeholder: String::new(),
            enabled: true,
            on_submit: None,
        }
    }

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

    /// Called with the text on Enter.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    fn build(&self, focus: &FocusNode, focused: &Signal<bool>, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 36.0;
        let classic = Classic::of(theme);
        let (fill, text) = if self.enabled {
            (classic.canvas, classic.text)
        } else {
            (classic.face, classic.disabled)
        };
        let mut field = EditableText::new(self.controller.clone())
            .focus_node(focus.clone())
            .placeholder(self.placeholder.clone())
            .placeholder_color(mix(text, fill, 35))
            .style(Theme::text(text))
            .cursor_color(text)
            .selection_color(theme.selection())
            .content_padding(EdgeInsets::symmetric(8.0, 0.0))
            .center_single_line_vertically(true)
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .enabled(self.enabled);
        if let Some(on_submit) = self.on_submit.clone() {
            field = field.on_submit(move |text| on_submit(text));
        }
        let changed = focused.clone();
        let watched = Focus::new(Semantics::new(field).label(self.label.clone()))
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |has_focus| {
                changed.set(has_focus);
            });
        let content = SizedBox::new()
            .height(2.0f32.mul_add(-BEVEL, HEIGHT))
            .child(watched);
        let field = bevel(&classic, Edge::Field, fill, content);
        focus_ring(theme, 0.0, focused.get(), field)
    }
}

impl From<TextInput> for Widget {
    fn from(value: TextInput) -> Self {
        Self::with_mounted_value_and_deactivate(
            || (FocusNode::new(), Signal::new(false)),
            move |(focus, focused), context| value.build(focus, focused, &Theme::of(context)),
            |_| {},
        )
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
