# Side panel

A button that widens into a panel beside it.

```sh
cargo incular add cult/side_panel
```

- Works with incular 0.1.6
- Also adds: button, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::{button::Button, cult::side_panel::SidePanel, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    panel(true)
}

fn panel(open: bool) -> Widget {
    let open = Signal::new(open);
    let close = open.clone();
    SidePanel::new("Invite people", open, move || {
        let close = close.clone();
        let text = Builder::new(|context| {
            let style = Theme::text(Theme::of(context).muted_foreground);
            let text = "They can read every page, and write once you let them.";
            Text::new(text).style(style).into()
        });
        let button = Button::new("Copy the link").on_press(move || {
            close.set(false);
        });
        Column::new([Widget::from(text), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    })
    .width(280.0)
    .into()
}
```

## Examples

### Closed

```rust
use crate::ui::{button::Button, cult::side_panel::SidePanel, theme::Theme};
use incular::prelude::*;

pub fn closed() -> Widget {
    panel(false)
}

fn panel(open: bool) -> Widget {
    let open = Signal::new(open);
    let close = open.clone();
    SidePanel::new("Invite people", open, move || {
        let close = close.clone();
        let text = Builder::new(|context| {
            let style = Theme::text(Theme::of(context).muted_foreground);
            let text = "They can read every page, and write once you let them.";
            Text::new(text).style(style).into()
        });
        let button = Button::new("Copy the link").on_press(move || {
            close.set(false);
        });
        Column::new([Widget::from(text), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    })
    .width(280.0)
    .into()
}
```

## ui/cult/side_panel.rs

```rust
//! A button that widens into a panel beside it.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{config::Clip, prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// How long it takes to open.
const DURATION: Duration = Duration::from_millis(300);

/// It grows to the right and down, so give it the room.
#[derive(Clone)]
pub struct SidePanel {
    label: String,
    width: f32,
    open: Signal<bool>,
    content: Rc<dyn Fn() -> Widget>,
}

impl SidePanel {
    /// `label` is on the button and over the content.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            width: 320.0,
            open,
            content: Rc::new(content),
        }
    }

    /// The width when it is open. Defaults to 320.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn panel(&self, [button, close]: &[FocusNode; 2], theme: &Theme) -> Widget {
        let (open, button) = (self.open.clone(), button.clone());
        let close = Pressable::new(format!("Close {}", self.label), |theme, _| {
            Padding::new(
                EdgeInsets::all(6.0),
                icon(Glyph::Close, 16.0, theme.muted_foreground),
            )
            .into()
        })
        .focus_node(close.clone())
        .on_press(move || {
            open.set(false);
            button.request_focus();
        });
        let title = Text::new(self.label.clone())
            .style(Theme::label(theme.card_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let head = Row::new([Widget::from(Expanded::new(title)), close.into()]);
        let content = Column::new([head.into(), (self.content)()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let content = Container::new()
            .width(self.width)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(content);
        glide(0.0, 1.0, DURATION, move |shown| {
            Opacity::new(shown, content.clone()).into()
        })
    }

    fn build(&self, nodes: &[FocusNode; 2], theme: &Theme) -> Widget {
        let shown = if self.open.get() {
            self.panel(nodes, theme)
        } else {
            let (open, [button, close]) = (self.open.clone(), nodes.clone());
            Button::new(self.label.clone())
                .variant(ButtonVariant::Outline)
                .trailing(|color| icon(Glyph::ChevronRight, 16.0, color))
                .on_press(move || {
                    open.set(true);
                    close.request_focus();
                })
                .into_pressable()
                .focus_node(button)
                .into()
        };
        AnimatedSize::new(DURATION, shown)
            .alignment(Alignment::TOP_LEFT)
            .clip_behavior(Clip::HardEdge)
            .into()
    }
}

impl From<SidePanel> for Widget {
    fn from(value: SidePanel) -> Self {
        // Of the button, and of what closes the panel.
        let nodes = || [FocusNode::new(), FocusNode::new()];
        Self::with_mounted_value(nodes, move |nodes, context| {
            value.build(nodes, &Theme::of(context))
        })
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
