# Frame

A quiet box that holds panels, with a title over them and a line under.

```sh
cargo incular add reui/frame
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    reui::frame::Frame, theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

fn sample() -> Frame {
    Frame::new([
        text("Harbour, 14 boats"),
        text("Pier, 3 boats"),
        text("Boathouse, empty"),
    ])
    .title("Moorings")
    .description("Counted this morning")
}

fn show(frame: Frame) -> Widget {
    SizedBox::new().width(400.0).child(frame).into()
}

pub fn preview() -> Widget {
    let edit = Button::new("Edit")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small);
    show(sample().actions(edit).footer(text("Next count at six")))
}
```

## Examples

### Joined

```rust
use crate::ui::{reui::frame::Frame, theme::Theme};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

fn sample() -> Frame {
    Frame::new([
        text("Harbour, 14 boats"),
        text("Pier, 3 boats"),
        text("Boathouse, empty"),
    ])
    .title("Moorings")
    .description("Counted this morning")
}

fn show(frame: Frame) -> Widget {
    SizedBox::new().width(400.0).child(frame).into()
}

pub fn joined() -> Widget {
    show(sample().joined(true).padding(12.0))
}
```

### Inverse

```rust
use crate::ui::{
    reui::frame::{Frame, FrameLook},
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

fn sample() -> Frame {
    Frame::new([
        text("Harbour, 14 boats"),
        text("Pier, 3 boats"),
        text("Boathouse, empty"),
    ])
    .title("Moorings")
    .description("Counted this morning")
}

fn show(frame: Frame) -> Widget {
    SizedBox::new().width(400.0).child(frame).into()
}

pub fn inverse() -> Widget {
    show(sample().look(FrameLook::Inverse))
}
```

### Ghost

```rust
use crate::ui::{
    reui::frame::{Frame, FrameLook},
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

fn sample() -> Frame {
    Frame::new([
        text("Harbour, 14 boats"),
        text("Pier, 3 boats"),
        text("Boathouse, empty"),
    ])
    .title("Moorings")
    .description("Counted this morning")
}

fn show(frame: Frame) -> Widget {
    SizedBox::new().width(400.0).child(frame).into()
}

pub fn ghost() -> Widget {
    show(sample().look(FrameLook::Ghost))
}
```

## ui/reui/frame.rs

```rust
//! A quiet box that holds panels, with a title over them and a line under.

use super::super::theme::{Theme, mix};
use incular::prelude::*;
use std::rc::Rc;

/// How the box around the panels looks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FrameLook {
    #[default]
    Tinted,
    /// The panels are tinted, and the frame is not.
    Inverse,
    /// Without a border.
    Ghost,
}

/// It is as wide as its parent.
#[derive(Clone)]
pub struct Frame {
    title: Option<String>,
    description: Option<String>,
    actions: Option<Widget>,
    footer: Option<Widget>,
    panels: Rc<[Widget]>,
    look: FrameLook,
    joined: bool,
    padding: f32,
}

impl Frame {
    #[must_use]
    pub fn new(panels: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            title: None,
            description: None,
            actions: None,
            footer: None,
            panels: panels.into_iter().map(Into::into).collect(),
            look: FrameLook::default(),
            joined: false,
            padding: 16.0,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is at the end of the title, such as a button.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    #[must_use]
    pub fn footer(mut self, footer: impl Into<Widget>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    #[must_use]
    pub const fn look(mut self, look: FrameLook) -> Self {
        self.look = look;
        self
    }

    /// Whether the panels touch, with a line between them.
    #[must_use]
    pub const fn joined(mut self, joined: bool) -> Self {
        self.joined = joined;
        self
    }

    /// The space in each panel. Defaults to 16.
    #[must_use]
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    fn panel(&self, theme: &Theme, child: Widget, corners: BorderRadius, line: bool) -> Widget {
        let color = match self.look {
            FrameLook::Inverse => mix(theme.background, theme.muted, 60),
            FrameLook::Tinted | FrameLook::Ghost => theme.card,
        };
        let mut layers = vec![Widget::from(
            Container::new()
                .width(f32::INFINITY)
                .padding(EdgeInsets::all(self.padding))
                .child(child),
        )];
        if line {
            // The line between two panels belongs to the lower one.
            let line = Container::new().height(1.0).color(theme.border);
            let line = Positioned::new(line).left(0.0).right(0.0).top(0.0);
            layers.push(line.into());
        }
        Container::new()
            .decoration(BoxDecoration::new().color(color).border_radius(corners))
            .child(Stack::new(layers))
            .into()
    }

    fn head(&self, theme: &Theme) -> Option<Widget> {
        if self.title.is_none() && self.description.is_none() && self.actions.is_none() {
            return None;
        }
        let mut words: Vec<Widget> = Vec::new();
        if let Some(title) = &self.title {
            let title = Text::new(title.clone())
                .style(Theme::label(theme.foreground).font_weight(FontWeight::W600));
            words.push(title.into());
        }
        if let Some(description) = &self.description {
            let text = Text::new(description.clone()).style(Theme::text(theme.muted_foreground));
            words.push(text.into());
        }
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let mut parts = vec![Widget::from(Expanded::new(words))];
        parts.extend(self.actions.clone());
        Some(self.bar(Row::new(parts).spacing(12.0)))
    }

    /// Its text starts where that of the panels does.
    fn bar(&self, child: impl Into<Widget>) -> Widget {
        let sides = self.padding;
        Padding::new(EdgeInsets::symmetric(sides, sides / 2.0), child).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        const GAP: f32 = 4.0;
        let outer = theme.radius * 1.5;
        let inner = (outer - GAP).max(0.0);
        let last = self.panels.len().saturating_sub(1);
        let panels = self.panels.iter().enumerate().map(|(index, panel)| {
            let round = Radius::circular(inner);
            let corner = |on: bool| if on { round } else { Radius::circular(0.0) };
            let top = corner(!self.joined || index == 0);
            let low = corner(!self.joined || index == last);
            let corners = BorderRadius::only(top, top, low, low);
            self.panel(theme, panel.clone(), corners, self.joined && index > 0)
        });
        let panels = Column::new(panels)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(if self.joined { 0.0 } else { GAP });
        let mut parts: Vec<Widget> = self.head(theme).into_iter().collect();
        parts.push(panels.into());
        if let Some(footer) = &self.footer {
            parts.push(self.bar(footer.clone()));
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let look = BoxDecoration::new().border_radius(BorderRadius::circular(outer));
        let look = match self.look {
            FrameLook::Tinted => look
                .color(mix(theme.background, theme.muted, 80))
                .border(Border::new(1.0, theme.border)),
            FrameLook::Inverse => look
                .color(theme.background)
                .border(Border::new(1.0, theme.border)),
            FrameLook::Ghost => look.color(mix(theme.background, theme.muted, 80)),
        };
        Container::new()
            .padding(EdgeInsets::all(GAP))
            .decoration(look)
            .child(parts)
            .into()
    }
}

impl From<Frame> for Widget {
    fn from(value: Frame) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
