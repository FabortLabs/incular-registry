# Tool approval

Asks whether an assistant may use a tool.

```sh
cargo incular add kokonutui/tool_approval
```

- Works with incular 0.1.6
- Also adds: badge, button, card, checkbox, code_block, kokonutui/hold_button, marks, theme

## Usage

```rust
use crate::ui::kokonutui::tool_approval::ToolApproval;
use incular::prelude::*;

pub fn preview() -> Widget {
    let test = ToolApproval::new("terminal", "Run the tests?", "cargo test --all", |_| {})
        .reason("To check that the change works.");
    SizedBox::new().width(400.0).child(test).into()
}
```

## Examples

### Destructive

```rust
use crate::ui::kokonutui::tool_approval::ToolApproval;
use incular::prelude::*;

pub fn destructive() -> Widget {
    let delete = ToolApproval::new(
        "database",
        "Delete old records?",
        "DELETE FROM logs WHERE year < 2020",
        |_| {},
    )
    .destructive();
    SizedBox::new().width(400.0).child(delete).into()
}
```

## ui/kokonutui/tool_approval.rs

```rust
//! Asks whether an assistant may use a tool.

use super::{
    super::{
        badge::{Badge, BadgeVariant},
        button::{Button, ButtonVariant},
        card::Card,
        checkbox::Checkbox,
        code_block::code_style,
        marks::{Mark, mark},
        theme::Theme,
    },
    hold_button::HoldButton,
};
use incular::prelude::*;
use std::rc::Rc;

/// What the user said.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Approval {
    Denied,
    /// This time only.
    Once,
    /// This time and every other.
    Always,
}

/// Escape denies. A destructive call has to be held to allow it, and asks
/// every time.
#[derive(Clone)]
pub struct ToolApproval {
    tool: String,
    title: String,
    input: String,
    reason: Option<String>,
    destructive: bool,
    on_answer: Rc<dyn Fn(Approval)>,
}

impl ToolApproval {
    /// `title` asks the question, and `input` is what the tool would be given.
    #[must_use]
    pub fn new(
        tool: impl Into<String>,
        title: impl Into<String>,
        input: impl Into<String>,
        on_answer: impl Fn(Approval) + 'static,
    ) -> Self {
        Self {
            tool: tool.into(),
            title: title.into(),
            input: input.into(),
            reason: None,
            destructive: false,
            on_answer: Rc::new(on_answer),
        }
    }

    /// Why the assistant wants to.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// For calls that cannot be undone.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    fn build(&self, always: &Signal<bool>, theme: &Theme) -> Widget {
        let quiet = theme.muted_foreground;
        let tool = Text::new(self.tool.clone()).style(code_style(quiet));
        let mut header: Vec<Widget> = vec![
            mark(Mark::Settings, 16.0, quiet),
            Expanded::new(tool.max_lines(Some(1))).into(),
        ];
        if self.destructive {
            header.push(
                Badge::new("Destructive")
                    .variant(BadgeVariant::Destructive)
                    .into(),
            );
        }
        let input = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(Text::new(self.input.clone()).style(code_style(theme.foreground)));
        let mut parts: Vec<Widget> = vec![
            Row::new(header).spacing(8.0).into(),
            Text::new(self.title.clone())
                .style(Theme::title(theme.card_foreground))
                .into(),
            input.into(),
        ];
        if let Some(reason) = &self.reason {
            parts.push(Text::new(reason.clone()).style(Theme::text(quiet)).into());
        }
        parts.push(self.answers(always, theme));
        let content = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let on_answer = self.on_answer.clone();
        let card = Focus::new(Card::new().child(content))
            .can_request_focus(false)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                if event.state.is_down() && event.code == Code::Escape {
                    on_answer(Approval::Denied);
                    return KeyEventResult::Handled;
                }
                KeyEventResult::Ignored
            });
        Semantics::new(card)
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .into()
    }

    fn answers(&self, always: &Signal<bool>, theme: &Theme) -> Widget {
        let (deny, allow) = (self.on_answer.clone(), self.on_answer.clone());
        let deny = Button::new("Deny")
            .variant(ButtonVariant::Ghost)
            .on_press(move || deny(Approval::Denied));
        let (note, allow): (Widget, Widget) = if self.destructive {
            (
                Text::new("Asks every time")
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
                HoldButton::new("Hold to allow", move || allow(Approval::Once))
                    .done("Allowed")
                    .destructive()
                    .into(),
            )
        } else {
            let chosen = always.clone();
            let press = move || {
                allow(if chosen.get_untracked() {
                    Approval::Always
                } else {
                    Approval::Once
                });
            };
            (
                Checkbox::new("Always allow", always.clone()).into(),
                Button::new("Allow").on_press(press).into(),
            )
        };
        let start = Align::new(AlignmentDirectional::CENTER_START, note).height_factor(1.0);
        Row::new([Expanded::new(start).into(), deny.into(), allow])
            .spacing(8.0)
            .into()
    }
}

impl From<ToolApproval> for Widget {
    fn from(value: ToolApproval) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |always, context| value.build(always, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
