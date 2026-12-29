# Todo

What an assistant has planned, with the task it is on.

```sh
cargo incular add kokonutui/todo
```

- Works with incular 0.1.6
- Also adds: card, drawing, letters, marks, spinner, theme

## Usage

```rust
use crate::ui::kokonutui::todo::{Todo, TodoItem, TodoState};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        TodoItem::new("Find three flats near the station", TodoState::Completed),
        TodoItem::new("Compare the rents", TodoState::InProgress).doing("Comparing the rents"),
        TodoItem::new("Book a visit", TodoState::Pending),
        TodoItem::new("Write to the agent", TodoState::Pending),
    ];
    SizedBox::new()
        .width(340.0)
        .child(Todo::new("Plan", items))
        .into()
}
```

## ui/kokonutui/todo.rs

```rust
//! What an assistant has planned, with the task it is on.

use super::super::{
    card::Card,
    drawing::{center, drawing, stroke},
    letters::shimmer,
    marks::{Mark, mark},
    spinner::Spinner,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TodoState {
    Pending,
    InProgress,
    Completed,
}

#[derive(Clone, Debug)]
pub struct TodoItem {
    text: String,
    doing: Option<String>,
    state: TodoState,
}

impl TodoItem {
    #[must_use]
    pub fn new(text: impl Into<String>, state: TodoState) -> Self {
        Self {
            text: text.into(),
            doing: None,
            state,
        }
    }

    /// What to say while it is in progress, such as "Booking the train".
    #[must_use]
    pub fn doing(mut self, text: impl Into<String>) -> Self {
        self.doing = Some(text.into());
        self
    }

    fn row(&self, theme: &Theme) -> Widget {
        let quiet = theme.muted_foreground;
        let (glyph, state): (Widget, _) = match self.state {
            TodoState::Pending => (empty(quiet), "to do"),
            TodoState::InProgress => (Spinner::new("In progress").size(16.0).into(), "in progress"),
            TodoState::Completed => (mark(Mark::Done, 16.0, quiet), "done"),
        };
        let text = if self.state == TodoState::InProgress {
            self.doing.as_ref().unwrap_or(&self.text)
        } else {
            &self.text
        };
        let shown = match self.state {
            TodoState::InProgress => shimmer(
                text,
                &Theme::label(quiet),
                theme.card_foreground,
                Duration::from_secs(2),
            ),
            TodoState::Pending => Text::new(text.clone())
                .style(Theme::text(theme.card_foreground))
                .into(),
            TodoState::Completed => Text::new(text.clone())
                .style(Theme::text(quiet).decoration(TextDecoration::LINE_THROUGH))
                .into(),
        };
        let row = Row::new([
            Padding::new(EdgeInsets::symmetric(0.0, 2.0), glyph).into(),
            Widget::from(Expanded::new(shown)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(10.0);
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::ListItem)
            .label(format!("{text}, {state}"))
            .into()
    }
}

#[derive(Clone, Debug)]
pub struct Todo {
    title: String,
    items: Vec<TodoItem>,
}

impl Todo {
    #[must_use]
    pub fn new(title: impl Into<String>, items: impl IntoIterator<Item = TodoItem>) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let done = self
            .items
            .iter()
            .filter(|item| item.state == TodoState::Completed);
        let count = format!("{} of {}", done.count(), self.items.len());
        let header = Row::new([
            Widget::from(Expanded::new(
                Text::new(self.title.clone()).style(Theme::title(theme.card_foreground)),
            )),
            Semantics::new(ExcludeSemantics::new(
                Text::new(count.clone()).style(Theme::small(theme.muted_foreground)),
            ))
            .role(SemanticRole::Status)
            .label(format!("{count} done"))
            .live_region(true)
            .into(),
        ])
        .spacing(12.0);
        let items = Column::new(self.items.iter().map(|item| item.row(theme)))
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        let list = Semantics::new(items)
            .role(SemanticRole::List)
            .label(self.title.clone());
        let content = Column::new([header.into(), Widget::from(list)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        Card::new().child(content).into()
    }
}

/// The ring of a task that is still to do.
fn empty(color: Color) -> Widget {
    drawing(Size::new(16.0, 16.0), color, |color, canvas, size| {
        canvas.draw_circle(center(size), 6.0, &stroke(*color, 1.5));
    })
}

impl From<Todo> for Widget {
    fn from(value: Todo) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
