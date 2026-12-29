# Stack trace

An error with the way that led to it, down to the line of code.

```sh
cargo incular add kokonutui/stack_trace
```

- Works with incular 0.1.6
- Also adds: button, code_block, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    kokonutui::stack_trace::{Frame, StackTrace},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let trace = StackTrace::new(
        "ParseError",
        "A price was empty in row 14",
        [
            Frame::new("parse_price", "src/csv.rs", 42).code([
                "fn parse_price(cell: &str) -> Result<u64> {",
                "    let cell = cell.trim();",
                "    let first = cell.chars().next().ok_or(Empty)?;",
                "    if first == '$' {",
                "        return cents(&cell[1..]);",
            ]),
            Frame::new("Iterator::map", "core/src/iter/map.rs", 88).library(),
            Frame::new("read_rows", "src/csv.rs", 17).code([
                "    rows.enumerate()",
                "        .map(|(at, row)| parse_row(at, &row?))",
                "        .collect()",
            ]),
            Frame::new("main", "src/main.rs", 9),
        ],
    )
    .actions([
        Button::new("Try again").size(ButtonSize::Small),
        Button::new("Copy")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small),
    ]);
    SizedBox::new().width(420.0).child(trace).into()
}
```

## ui/kokonutui/stack_trace.rs

```rust
//! An error with the way that led to it, down to the line of code.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    code_block::code_style,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::rc::Rc;

/// A call on the way to the error.
#[derive(Clone, Debug)]
pub struct Frame {
    function: String,
    file: String,
    line: u32,
    code: Vec<String>,
    own: bool,
}

impl Frame {
    #[must_use]
    pub fn new(function: impl Into<String>, file: impl Into<String>, line: u32) -> Self {
        Self {
            function: function.into(),
            file: file.into(),
            line,
            code: Vec::new(),
            own: true,
        }
    }

    /// The code around the line, which is in the middle of it.
    #[must_use]
    pub fn code(mut self, lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.code = lines.into_iter().map(Into::into).collect();
        self
    }

    /// Says that it is in a library. Such frames are hidden at first.
    #[must_use]
    pub const fn library(mut self) -> Self {
        self.own = false;
        self
    }

    fn lines(&self, theme: &Theme) -> Widget {
        let middle = self.code.len() / 2;
        let first = self.line.saturating_sub(u32::try_from(middle).unwrap_or(0));
        let lines = (first..).zip(&self.code).map(|(number, code)| {
            let here = number == self.line;
            let fill = if here {
                mix(theme.muted, theme.destructive, 20)
            } else {
                theme.muted
            };
            let number = Text::new(number.to_string())
                .style(code_style(theme.muted_foreground))
                .align(TextAlign::End);
            let code = Text::new(code.clone())
                .style(code_style(theme.foreground))
                .max_lines(Some(1))
                .soft_wrap(false);
            let line = Row::new([
                Widget::from(SizedBox::new().width(32.0).child(number)),
                Expanded::new(ClipRect::new(code)).into(),
            ])
            .spacing(12.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 2.0))
                .color(fill)
                .child(line)
        });
        let lines = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        ClipRRect::new(BorderRadius::circular(theme.radius), lines).into()
    }
}

#[derive(Clone)]
pub struct StackTrace {
    name: String,
    message: String,
    frames: Rc<[Frame]>,
    actions: Vec<Widget>,
}

struct Local {
    open: Signal<Option<usize>>,
    all: Signal<bool>,
}

impl StackTrace {
    /// The first frame is where it went wrong.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        message: impl Into<String>,
        frames: impl IntoIterator<Item = Frame>,
    ) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            frames: frames.into_iter().collect(),
            actions: Vec::new(),
        }
    }

    /// Buttons below it, such as "Try again".
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        self.actions = actions.into_iter().map(Into::into).collect();
        self
    }

    fn frame(index: usize, frame: &Frame, local: &Local, theme: &Theme) -> Widget {
        let open = local.open.get() == Some(index) && !frame.code.is_empty();
        let choose = local.open.clone();
        let look = frame.clone();
        let place = format!("{}:{}", frame.file, frame.line);
        let said = place.clone();
        let button = Pressable::new(frame.function.clone(), move |theme, state| {
            let color = if look.own {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let text = |text: &str, color: Color| {
                Text::new(text)
                    .style(code_style(color))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis)
            };
            let line = Row::new([
                Expanded::new(text(&look.function, color)),
                Expanded::new(text(&place, theme.muted_foreground).align(TextAlign::End)),
            ])
            .spacing(12.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .enabled(!frame.code.is_empty())
        .semantics(move |semantics| semantics.expanded(open).description(said.clone()))
        .on_press(move || {
            choose.set((!open).then_some(index));
        });
        let lines = open.then(|| frame.lines(theme));
        Column::new(std::iter::once(Widget::from(button)).chain(lines))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let all = local.all.get();
        let hidden = self.frames.iter().filter(|frame| !frame.own).count();
        let head = [
            Text::new(self.name.clone()).style(Theme::label(theme.destructive_text())),
            Text::new(self.message.clone()).style(Theme::text(theme.foreground)),
        ];
        let frames = self.frames.iter().enumerate();
        let frames = frames
            .filter(|(_, frame)| all || frame.own)
            .map(|(index, frame)| Self::frame(index, frame, local, theme));
        let more = (hidden > 0).then(|| {
            let (show, label) = (
                local.all.clone(),
                if all {
                    "Hide libraries".to_owned()
                } else {
                    format!("Show {hidden} more in libraries")
                },
            );
            let button = Button::new(label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(move || {
                    show.set(!all);
                });
            Widget::from(Align::new(Alignment::CENTER_LEFT, button).height_factor(1.0))
        });
        let actions =
            (!self.actions.is_empty()).then(|| Row::new(self.actions.clone()).spacing(8.0).into());
        let parts = head
            .into_iter()
            .map(Widget::from)
            .chain(frames)
            .chain(more)
            .chain(actions);
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts)
            .into()
    }
}

impl From<StackTrace> for Widget {
    fn from(value: StackTrace) -> Self {
        let local = || Local {
            open: Signal::new(Some(0)),
            all: Signal::new(false),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
