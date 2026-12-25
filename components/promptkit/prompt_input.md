# Prompt input

A box to write to an assistant in, which grows with the text.

```sh
cargo incular add promptkit/prompt_input
```

- Works with incular 0.1.6
- Also adds: marks, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    marks::{Mark, mark},
    promptkit::prompt_input::PromptInput,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = TextEditingController::with_text("Plan a weekend by the sea");
    let attach = Button::icon("Attach a file", |color| mark(Mark::Paperclip, 18.0, color))
        .variant(ButtonVariant::Ghost);
    let input = PromptInput::new("Message", text, |_prompt| {})
        .placeholder("Ask anything")
        .actions([attach]);
    SizedBox::new().width(400.0).child(input).into()
}
```

## ui/promptkit/prompt_input.rs

```rust
//! A box to write to an assistant in, which grows with the text.

use super::super::{
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::StackFit, controls::text_context_menu::default_text_context_menu_builder,
    gestures::KeyEventResult, prelude::*, widgets::EditableText,
};
use std::rc::Rc;

/// Edits a [`TextEditingController`] you own. Enter sends the text and empties
/// the box; Shift and Enter starts a new line.
#[derive(Clone)]
pub struct PromptInput {
    label: String,
    controller: TextEditingController,
    placeholder: String,
    enabled: bool,
    actions: Vec<Widget>,
    on_send: Rc<dyn Fn(String)>,
    on_stop: Option<Rc<dyn Fn()>>,
}

struct Local {
    focus: FocusNode,
    focused: Signal<bool>,
}

impl PromptInput {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        controller: TextEditingController,
        on_send: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            controller,
            placeholder: String::new(),
            enabled: true,
            actions: Vec::new(),
            on_send: Rc::new(on_send),
            on_stop: None,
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

    /// Controls under the text, such as a button to attach files.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        self.actions = actions.into_iter().map(Into::into).collect();
        self
    }

    /// Use this while an answer is coming in: the button stops it, and
    /// nothing can be sent.
    #[must_use]
    pub fn on_stop(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_stop = Some(Rc::new(callback));
        self
    }

    fn send(&self) {
        let text = self.controller.text();
        if self.enabled && self.on_stop.is_none() && !text.trim().is_empty() {
            self.controller.clear();
            (self.on_send)(text);
        }
    }

    fn field(&self, local: &Local, theme: &Theme) -> Widget {
        /// One line, and the most before the text scrolls.
        const LINES: (usize, usize) = (1, 10);
        let field = EditableText::new(self.controller.clone())
            .focus_node(local.focus.clone())
            .placeholder(self.placeholder.clone())
            .placeholder_color(theme.muted_foreground)
            .style(Theme::text(theme.foreground))
            .cursor_color(theme.foreground)
            .selection_color(theme.selection())
            .content_padding(EdgeInsets::symmetric(8.0, 8.0))
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .enabled(self.enabled)
            .multiline(true)
            .min_lines(Some(LINES.0))
            .max_lines(Some(LINES.1));
        let named = Semantics::new(field).label(self.label.clone());
        let focused = local.focused.clone();
        let value = self.clone();
        Focus::new(named)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |has_focus| {
                focused.set(has_focus);
            })
            .on_key_event(move |_, event| {
                let enter = matches!(event.code, Code::Enter | Code::NumpadEnter);
                let sends = enter && !event.modifiers.contains(Modifiers::SHIFT);
                if !sends || !event.state.is_down() || event.is_composing {
                    return KeyEventResult::Ignored;
                }
                if !event.repeat {
                    value.send();
                }
                KeyEventResult::Handled
            })
            .into()
    }

    /// The round button that sends or stops.
    fn button(&self) -> Pressable {
        let value = self.clone();
        let (label, sign, enabled) = if self.on_stop.is_some() {
            ("Stop", Mark::Stop, true)
        } else {
            let empty = self.controller.text().trim().is_empty();
            ("Send", Mark::ArrowUp, !empty)
        };
        Pressable::new(label, move |theme, state| {
            const SIZE: f32 = 32.0;
            let circle = Container::new()
                .width(SIZE)
                .height(SIZE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(SIZE / 2.0)),
                )
                .child(mark(sign, 16.0, theme.primary_foreground));
            let seen = match (state.enabled, state.hovered) {
                (false, _) => 0.4,
                (true, true) => 0.85,
                (true, false) => 1.0,
            };
            Opacity::new(seen, circle).into()
        })
        .radius(16.0)
        .enabled(enabled && self.enabled)
        .on_press(move || match &value.on_stop {
            Some(on_stop) => on_stop(),
            None => value.send(),
        })
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        const RADIUS: f32 = 22.0;
        let focused = local.focused.get();
        let actions = Row::new(self.actions.iter().cloned())
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let bar = Row::new([Widget::from(Expanded::new(actions)), self.button().into()]);
        let content = Column::new([self.field(local, theme), bar.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        let outline = |width, color| {
            BoxDecoration::new()
                .border(Border::new(width, color))
                .border_radius(BorderRadius::circular(RADIUS))
        };
        let frame = Container::new()
            .padding(EdgeInsets::all(8.0))
            .decoration(outline(1.0, theme.input).color(theme.background))
            .child(content);
        let mut layers: Vec<Widget> = vec![frame.into()];
        if focused {
            let ring = Container::new().decoration(outline(2.0, theme.ring));
            layers.push(
                Positioned::new(IgnorePointer::new(ring))
                    .left(0.0)
                    .top(0.0)
                    .right(0.0)
                    .bottom(0.0)
                    .into(),
            );
        }
        let whole = Stack::new(layers).fit(StackFit::Passthrough);
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, whole).into()
    }
}

impl From<PromptInput> for Widget {
    fn from(value: PromptInput) -> Self {
        Self::with_mounted_value(
            || Local {
                focus: FocusNode::new(),
                focused: Signal::new(false),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
