# Timeline

Events down a line, with those that are done marked.

```sh
cargo incular add diceui/timeline
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::diceui::timeline::{Event, Timeline};
use incular::prelude::*;

pub fn preview() -> Widget {
    Timeline::new([
        Event::new("Ordered", "Monday", "We have your order."),
        Event::new("Shipped", "Tuesday", "It left the warehouse."),
        Event::new("Delivered", "Thursday", "Not there yet."),
    ])
    .active(1)
    .into()
}
```

## ui/diceui/timeline.rs

```rust
//! Events down a line, with those that are done marked.

use super::super::{
    drawing::{drawing, stroke},
    theme::Theme,
};
use incular::prelude::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    title: String,
    time: String,
    description: String,
}

impl Event {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        time: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            time: time.into(),
            description: description.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Timeline {
    events: Vec<Event>,
    active: Option<usize>,
}

impl Timeline {
    #[must_use]
    pub fn new(events: impl IntoIterator<Item = Event>) -> Self {
        Self {
            events: events.into_iter().collect(),
            active: None,
        }
    }

    /// The event going on now. Those before it are done.
    #[must_use]
    pub fn active(mut self, index: usize) -> Self {
        self.active = Some(index);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const GUTTER: f32 = 28.0;
        let last = self.events.len().saturating_sub(1);
        let events = self.events.iter().enumerate().map(|(index, event)| {
            let reached = self.active.is_some_and(|active| index <= active);
            let passed = self.active.is_some_and(|active| index < active);
            let (dot, line) = (
                if reached { theme.primary } else { theme.input },
                if passed { theme.primary } else { theme.border },
            );
            let mark = drawing(
                Size::new(12.0, 12.0),
                (dot, self.active == Some(index)),
                |(color, filled), canvas, _| {
                    let middle = Offset::new(6.0, 6.0);
                    canvas.draw_circle(middle, 5.0, &stroke(*color, 2.0));
                    if *filled {
                        canvas.draw_circle(middle, 2.5, &Paint::new().color(*color));
                    }
                },
            );
            let text = Column::new([
                Text::new(event.title.clone()).style(Theme::label(theme.foreground)),
                Text::new(event.time.clone()).style(Theme::small(theme.muted_foreground)),
                Text::new(event.description.clone()).style(Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            let bottom = if index == last { 0.0 } else { 20.0 };
            let mut layers: Vec<Widget> = vec![
                Padding::new(EdgeInsets::only(GUTTER, 0.0, 0.0, bottom), text).into(),
                Positioned::new(mark).left(0.0).top(4.0).into(),
            ];
            if index != last {
                let line = Container::new().width(2.0).color(line);
                layers.push(Positioned::new(line).left(5.0).top(20.0).bottom(0.0).into());
            }
            let state = match (passed, reached) {
                (true, _) => "done",
                (false, true) => "now",
                (false, false) => "to come",
            };
            Semantics::new(Stack::new(layers))
                .role(SemanticRole::ListItem)
                .container(true)
                .value(if self.active.is_some() { state } else { "" })
        });
        let list = Column::new(events)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        Semantics::new(list)
            .role(SemanticRole::List)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<Timeline> for Widget {
    fn from(value: Timeline) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
