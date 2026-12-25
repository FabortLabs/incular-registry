# Toolbar expandable

A toolbar that unfolds above its buttons to show what one of them is for.

```sh
cargo incular add motionprimitives/toolbar_expandable
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motionprimitives::toolbar_expandable::{Tool, ToolbarExpandable},
    theme::Theme,
};
use incular::prelude::*;

fn tool(label: &str, glyph: Glyph, text: &'static str, action: &'static str) -> Tool {
    Tool::new(
        label,
        move |color| icon(glyph, 18.0, color),
        move || {
            Builder::new(move |context| {
                let style = Theme::text(Theme::of(context).card_foreground);
                Column::new([
                    Widget::from(Text::new(text).style(style)),
                    Button::new(action).variant(ButtonVariant::Outline).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
            })
            .into()
        },
    )
}

pub fn preview() -> Widget {
    let open = Signal::new(None);
    let tools = [
        tool("Documents", Glyph::Folder, "3 files changed", "Open folder"),
        tool(
            "Messages",
            Glyph::File,
            "You have 3 new messages.",
            "View all",
        ),
        tool("Favourites", Glyph::Star, "Nothing starred yet", "Browse"),
        tool("Screens", Glyph::Monitor, "1 screen connected", "Arrange"),
    ];
    ToolbarExpandable::new("Workspace", open, tools).into()
}
```

## ui/motionprimitives/toolbar_expandable.rs

```rust
//! A toolbar that unfolds above its buttons to show what one of them is for.

use super::super::{motion::glide, pressable::Pressable, theme::Theme};
use incular::{config::Clip, gestures::KeyEventResult, prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Tool {
    label: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    panel: Rc<dyn Fn() -> Widget>,
}

impl Tool {
    /// `panel` is built while the tool is open.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        panel: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            panel: Rc::new(panel),
        }
    }
}

/// `open` holds the number of the open tool. Escape or its button
/// closes it.
#[derive(Clone)]
pub struct ToolbarExpandable {
    label: String,
    open: Signal<Option<usize>>,
    tools: Rc<[Tool]>,
}

impl ToolbarExpandable {
    /// `label` is the accessible name of the toolbar.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<Option<usize>>,
        tools: impl IntoIterator<Item = Tool>,
    ) -> Self {
        Self {
            label: label.into(),
            open,
            tools: tools.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const DURATION: Duration = Duration::from_millis(200);
        let open = self.open.get();
        let buttons = self.tools.iter().enumerate().map(|(index, tool)| {
            let signal = self.open.clone();
            let shown = open == Some(index);
            button(tool, shown).on_press(move || {
                signal.set((!shown).then_some(index));
            })
        });
        let row = Row::new(buttons)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let mut parts: Vec<Widget> = Vec::new();
        if let Some(tool) = open.and_then(|index| self.tools.get(index)) {
            let panel = (tool.panel)();
            let faded = glide(0.0, 1.0, DURATION, move |part| {
                Opacity::new(part, panel.clone()).into()
            });
            parts.push(Padding::new(EdgeInsets::all(8.0), faded).into());
        }
        parts.push(row.into());
        let column = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let frame = Container::new()
            .padding(EdgeInsets::all(8.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(
                AnimatedSize::new(DURATION, column)
                    .alignment(Alignment::BOTTOM_LEFT)
                    .clip_behavior(Clip::None),
            );
        let bar = Semantics::new(frame)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let escape = self.open.clone();
        Focus::new(bar)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let closes = event.state.is_down() && event.code == Code::Escape;
                if closes && escape.get_untracked().is_some() {
                    escape.set(None);
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            })
            .into()
    }
}

fn button(tool: &Tool, open: bool) -> Pressable {
    let icon = tool.icon.clone();
    Pressable::new(tool.label.clone(), move |theme, state| {
        let lit = open || state.hovered;
        let (fill, color) = if lit {
            (theme.accent, theme.accent_foreground)
        } else {
            (Color::TRANSPARENT, theme.muted_foreground)
        };
        Container::new()
            .width(36.0)
            .height(36.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(icon(color))
            .into()
    })
    .semantics(move |semantics| semantics.expanded(open))
}

impl From<ToolbarExpandable> for Widget {
    fn from(value: ToolbarExpandable) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
