# Tool

A tool an assistant used: how it went, what went in and what came out.

```sh
cargo incular add promptkit/tool
```

- Works with incular 0.1.6
- Also adds: code_block, icon, marks, pressable, spinner, theme

## Usage

```rust
use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn preview() -> Widget {
    Tool::new("search_flights", ToolState::Completed, Signal::new(true))
        .input([("from", "Lisbon"), ("to", "Oslo")])
        .output("3 flights, the first at 07:10")
        .into()
}
```

## Examples

### Processing

```rust
use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn processing() -> Widget {
    Tool::new("book_seat", ToolState::Processing, Signal::new(false)).into()
}
```

### Ready

```rust
use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn ready() -> Widget {
    Tool::new("send_mail", ToolState::Ready, Signal::new(false))
        .input([("to", "ada@example.com")])
        .into()
}
```

### Error

```rust
use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn error() -> Widget {
    Tool::new("send_mail", ToolState::Error, Signal::new(true))
        .output("The address is not known.")
        .into()
}
```

## ui/promptkit/tool.rs

```rust
//! A tool an assistant used: how it went, what went in and what came out.

use super::super::{
    code_block::code_style,
    icon::{Glyph, icon},
    marks::{Mark, mark},
    pressable::{Interaction, Pressable},
    spinner::Spinner,
    theme::{Theme, hex, mix},
};
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolState {
    /// The assistant is still writing the input.
    Processing,
    /// The input is there and the tool can run.
    Ready,
    Completed,
    Error,
}

impl ToolState {
    const fn label(self) -> &'static str {
        match self {
            Self::Processing => "Processing",
            Self::Ready => "Ready",
            Self::Completed => "Completed",
            Self::Error => "Error",
        }
    }

    const fn color(self) -> Color {
        match self {
            Self::Processing => hex(0x25_63_eb),
            Self::Ready => hex(0xea_58_0c),
            Self::Completed => hex(0x16_a3_4a),
            Self::Error => hex(0xdc_26_26),
        }
    }
}

/// Bound to a signal that says whether the details show.
#[derive(Clone)]
pub struct Tool {
    name: String,
    state: ToolState,
    open: Signal<bool>,
    input: Vec<(String, String)>,
    output: Option<String>,
}

impl Tool {
    #[must_use]
    pub fn new(name: impl Into<String>, state: ToolState, open: Signal<bool>) -> Self {
        Self {
            name: name.into(),
            state,
            open,
            input: Vec::new(),
            output: None,
        }
    }

    /// The names and values the tool was given.
    #[must_use]
    pub fn input(
        mut self,
        values: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let values = values.into_iter();
        self.input = values
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        self
    }

    /// What the tool returned, or what went wrong.
    #[must_use]
    pub fn output(mut self, output: impl Into<String>) -> Self {
        self.output = Some(output.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let open = self.open.get();
        let (drawn, signal) = (self.clone(), self.open.clone());
        let label = format!("{}, {}", self.name, self.state.label());
        let button = Pressable::new(label, move |theme, state| drawn.header(theme, open, state))
            .radius(theme.radius)
            .semantics(move |semantics| semantics.expanded(open))
            .on_press(move || {
                signal.set(!open);
            });
        let mut parts: Vec<Widget> = vec![button.into()];
        if open {
            parts.push(self.details(theme));
        }
        let column = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(column)
            .into()
    }

    fn header(&self, theme: &Theme, open: bool, state: Interaction) -> Widget {
        let color = self.state.color();
        // Mixed with the text colour, it can be read on light and dark.
        let readable = mix(color, theme.card_foreground, 35);
        let glyph = match self.state {
            ToolState::Processing => Spinner::new("Processing").size(16.0).color(readable).into(),
            ToolState::Ready => mark(Mark::Settings, 16.0, readable),
            ToolState::Completed => mark(Mark::Done, 16.0, readable),
            ToolState::Error => mark(Mark::Failed, 16.0, readable),
        };
        let badge = Container::new()
            .padding(EdgeInsets::symmetric(8.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.card, color, 12))
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(
                Text::new(self.state.label())
                    .style(Theme::small(readable).font_weight(FontWeight::MEDIUM))
                    .max_lines(Some(1)),
            );
        let name = Text::new(self.name.clone())
            .style(code_style(theme.card_foreground).font_weight(FontWeight::MEDIUM))
            .max_lines(Some(1));
        let chevron = if open {
            Glyph::ChevronUp
        } else {
            Glyph::ChevronDown
        };
        let start = Row::new([glyph, Flexible::new(name).into(), badge.into()]).spacing(8.0);
        let fill = if state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - 1.0)),
            )
            .child(
                Row::new([
                    Widget::from(Expanded::new(start)),
                    icon(chevron, 16.0, theme.muted_foreground),
                ])
                .spacing(12.0),
            )
            .into()
    }

    fn details(&self, theme: &Theme) -> Widget {
        let failed = self.state == ToolState::Error;
        let mut parts: Vec<Widget> = Vec::new();
        if !self.input.is_empty() {
            let lines = self.input.iter().map(|(name, value)| {
                Text::new(format!("{name}: {value}")).style(code_style(theme.card_foreground))
            });
            let lines = Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0);
            parts.push(section(theme, "Input", theme.border, lines));
        }
        if let Some(output) = &self.output {
            let (title, color, line) = if failed {
                ("Error", theme.destructive_text(), theme.destructive)
            } else {
                ("Output", theme.card_foreground, theme.border)
            };
            let text = Text::new(output.clone()).style(code_style(color));
            parts.push(section(theme, title, line, text));
        } else if self.state == ToolState::Processing {
            let style = Theme::text(theme.muted_foreground);
            parts.push(
                Text::new("The input is still coming in.")
                    .style(style)
                    .into(),
            );
        }
        let column = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Padding::new(EdgeInsets::only(12.0, 4.0, 12.0, 12.0), column).into()
    }
}

fn section(theme: &Theme, title: &str, line: Color, content: impl Into<Widget>) -> Widget {
    let frame = Container::new()
        .padding(EdgeInsets::all(10.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
        )
        .child(content);
    Column::new([
        Text::new(title)
            .style(Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM))
            .into(),
        Widget::from(frame),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(6.0)
    .into()
}

impl From<Tool> for Widget {
    fn from(value: Tool) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
