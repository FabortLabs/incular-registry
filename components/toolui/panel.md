# Panel

The card, the rows and the receipt that the Tool UI components share.

```sh
cargo incular add toolui/panel
```

- Works with incular 0.1.6
- Also adds: icon, theme

## ui/toolui/panel.rs

```rust
//! The card, the rows and the receipt that the Tool UI components share.

use super::super::{
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// A card around `child`, announced as a group called `label`.
#[must_use]
pub fn panel(theme: &Theme, label: &str, child: impl Into<Widget>) -> Widget {
    let card = Container::new()
        .padding(EdgeInsets::all(20.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius * 2.0)),
        )
        .child(child);
    Semantics::new(card)
        .role(SemanticRole::Group)
        .label(label)
        .container(true)
        .explicit_child_nodes(true)
        .into()
}

/// The parts of a card under each other.
#[must_use]
pub fn stack(parts: impl IntoIterator<Item = Widget>, spacing: f32) -> Widget {
    Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(spacing)
        .into()
}

/// A title with an optional line under it.
#[must_use]
pub fn heading(theme: &Theme, title: &str, description: Option<&str>) -> Widget {
    let mut lines: Vec<Widget> = vec![
        Text::new(title)
            .style(Theme::title(theme.card_foreground))
            .into(),
    ];
    lines.extend(description.map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .into()
    }));
    stack(lines, 4.0)
}

/// A name at the left and its value at the right.
#[must_use]
pub fn fact(theme: &Theme, name: &str, value: &str) -> Widget {
    Row::new([
        Widget::from(Text::new(name).style(Theme::text(theme.muted_foreground))),
        Expanded::new(
            Text::new(value)
                .style(Theme::text(theme.card_foreground))
                .align(TextAlign::End),
        )
        .into(),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(16.0)
    .into()
}

/// Buttons at the end of a card.
#[must_use]
pub fn actions(buttons: impl IntoIterator<Item = Widget>) -> Widget {
    Row::new(buttons)
        .main_axis_alignment(MainAxisAlignment::End)
        .spacing(8.0)
        .into()
}

/// What is left of a card once it was answered. Assistive technology is told
/// when it appears.
#[must_use]
pub fn receipt(theme: &Theme, done: bool, title: &str, detail: &str) -> Widget {
    const MARK: f32 = 32.0;
    let glyph = if done { Glyph::Check } else { Glyph::Close };
    let mark = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(MARK / 2.0)),
        )
        .child(icon(glyph, 16.0, theme.foreground));
    let text = stack(
        [
            Text::new(title)
                .style(Theme::label(theme.card_foreground))
                .into(),
            Text::new(detail)
                .style(Theme::text(theme.muted_foreground))
                .into(),
        ],
        0.0,
    );
    let row = Row::new([Widget::from(mark), Expanded::new(text).into()]).spacing(12.0);
    let card = Container::new()
        .padding(EdgeInsets::symmetric(16.0, 12.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius * 2.0)),
        )
        .child(row);
    Semantics::new(ExcludeSemantics::new(card))
        .role(SemanticRole::Status)
        .label(format!("{title}: {detail}"))
        .live_region(true)
        .into()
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
