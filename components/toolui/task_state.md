# Task state

How far a task is, as a round mark.

```sh
cargo incular add toolui/task_state
```

- Works with incular 0.1.6
- Also adds: icon, spinner, theme

## ui/toolui/task_state.rs

```rust
//! How far a task is, as a round mark.

use super::super::{
    icon::{Glyph, icon},
    spinner::Spinner,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TaskState {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
    Cancelled,
}

impl TaskState {
    /// For assistive technology.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pending => "Not started",
            Self::Running => "In progress",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    #[must_use]
    pub fn mark(self, theme: &Theme) -> Widget {
        const SIZE: f32 = 20.0;
        if self == Self::Running {
            let spinner = Spinner::new(self.name()).size(SIZE).color(theme.primary);
            return ExcludeSemantics::new(spinner).into();
        }
        let (fill, line, glyph) = match self {
            Self::Done => (
                theme.primary,
                theme.primary,
                Some((Glyph::Check, theme.primary_foreground)),
            ),
            Self::Failed => (
                theme.destructive,
                theme.destructive,
                Some((Glyph::Close, theme.destructive_foreground)),
            ),
            Self::Cancelled => (
                Color::TRANSPARENT,
                theme.input,
                Some((Glyph::Minus, theme.muted_foreground)),
            ),
            Self::Pending | Self::Running => (Color::TRANSPARENT, theme.input, None),
        };
        let mark = glyph.map_or_else(
            || SizedBox::shrink().into(),
            |(glyph, color)| icon(glyph, 14.0, color),
        );
        let circle = Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, line))
                    .border_radius(BorderRadius::circular(SIZE / 2.0)),
            )
            .child(mark);
        ExcludeSemantics::new(circle).into()
    }

    /// The mark, a title and an optional line under it, read as one item.
    #[must_use]
    pub fn row(self, theme: &Theme, title: &str, detail: Option<&str>) -> Widget {
        let quiet = matches!(self, Self::Pending | Self::Cancelled);
        let color = if quiet {
            theme.muted_foreground
        } else {
            theme.card_foreground
        };
        let mut style = Theme::label(color);
        if self == Self::Cancelled {
            style = style.decoration(TextDecoration::LINE_THROUGH);
        }
        let mut lines: Vec<Widget> = vec![Text::new(title).style(style).into()];
        lines.extend(detail.map(|detail| {
            Text::new(detail)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        let text = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let row = Row::new([self.mark(theme), Expanded::new(text).into()])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        let mut spoken = format!("{title}, {}", self.name());
        if let Some(detail) = detail {
            spoken.push_str(", ");
            spoken.push_str(detail);
        }
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::ListItem)
            .label(spoken)
            .into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
