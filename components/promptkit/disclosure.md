# Disclosure

The quiet button above what an assistant did, which shows and hides it.

```sh
cargo incular add promptkit/disclosure
```

- Works with incular 0.1.6
- Also adds: icon, letters, pressable, theme

## ui/promptkit/disclosure.rs

```rust
//! The quiet button above what an assistant did, which shows and hides it.

use super::super::{
    icon::{Glyph, icon},
    letters::shimmer,
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

/// A button named `title` for content that is `open`. While `busy`, a light
/// passes over the title. Say what it does with `on_press`.
#[must_use]
pub fn disclosure(title: &str, open: bool, busy: bool) -> Pressable {
    let text = title.to_owned();
    Pressable::new(title, move |theme, state| {
        let color = if state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let style = Theme::text(color);
        let title = if busy {
            shimmer(&text, &style, theme.foreground, Duration::from_secs(2))
        } else {
            Text::new(text.clone()).style(style).into()
        };
        let glyph = if open {
            Glyph::ChevronUp
        } else {
            Glyph::ChevronDown
        };
        // Tall enough to hit with a finger.
        Container::new()
            .constraints(Constraints::new(0.0, f32::INFINITY, 28.0, f32::INFINITY))
            .child(
                Row::new([Widget::from(Flexible::new(title)), icon(glyph, 14.0, color)])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(6.0),
            )
            .into()
    })
    .semantics(move |semantics| semantics.expanded(open).busy(busy))
}

/// `content` beside a thin line.
#[must_use]
pub fn beside_line(theme: &Theme, content: impl Into<Widget>) -> Widget {
    Container::new()
        .padding(EdgeInsetsDirectional::only(16.0, 0.0, 0.0, 0.0))
        .decoration(
            BoxDecoration::new().directional_border(BorderDirectional::only(
                BorderSide::NONE,
                BorderSide::new(theme.border, 2.0, BorderStyle::Solid),
                BorderSide::NONE,
                BorderSide::NONE,
            )),
        )
        .child(content)
        .into()
}

/// A disclosure, with `content` under it when there is some.
#[must_use]
pub fn unfolded(button: Pressable, content: Option<Widget>) -> Widget {
    let content = content.map(|content| Padding::new(EdgeInsets::symmetric(0.0, 8.0), content));
    let parts = std::iter::once(button.into()).chain(content.map(Widget::from));
    Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .into()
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
