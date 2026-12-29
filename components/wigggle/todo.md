# Todo

A few things to do, crossed out once they are done.

```sh
cargo incular add wigggle/todo
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::todo::Todo;
use incular::prelude::*;

pub fn preview() -> Widget {
    let task = |name, done| (name, Signal::new(done));
    Todo::new(
        "Today",
        [
            task("Water the plants", true),
            task("Call the bank", false),
            task("Buy bread", false),
        ],
    )
    .into()
}
```

## ui/wigggle/todo.rs

```rust
//! A few things to do, crossed out once they are done.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::{Interaction, Pressable},
        theme::Theme,
    },
    tile::{Shape, header, tile},
};
use incular::prelude::*;
use std::rc::Rc;

/// Four things fit. Whether each is done is a signal you own.
#[derive(Clone)]
pub struct Todo {
    title: String,
    tasks: Rc<[(String, Signal<bool>)]>,
}

impl Todo {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        tasks: impl IntoIterator<Item = (impl Into<String>, Signal<bool>)>,
    ) -> Self {
        Self {
            title: title.into(),
            tasks: tasks
                .into_iter()
                .map(|(name, done)| (name.into(), done))
                .collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let left = self.tasks.iter().filter(|(_, done)| !done.get()).count();
        let rows = self.tasks.iter().map(|(name, done)| {
            let (text, signal, is_done) = (name.clone(), done.clone(), done.get());
            Pressable::new(name.clone(), move |theme, state| {
                draw(theme, &text, is_done, state)
            })
            .semantics(move |semantics| semantics.role(SemanticRole::Checkbox).checked(is_done))
            .on_press(move || {
                signal.set(!is_done);
            })
        });
        let content = Column::new([
            header(theme, &self.title, Some(&format!("{left} left"))),
            Expanded::new(
                Column::new(rows)
                    .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
            )
            .into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0);
        tile(theme, Shape::Square, content)
    }
}

fn draw(theme: &Theme, name: &str, done: bool, state: Interaction) -> Widget {
    const MARK: f32 = 16.0;
    let style = if done {
        Theme::text(theme.muted_foreground).decoration(TextDecoration::LINE_THROUGH)
    } else {
        Theme::text(theme.card_foreground)
    };
    let (fill, line, check) = if done {
        (
            theme.primary,
            theme.primary,
            icon(Glyph::Check, 11.0, theme.primary_foreground),
        )
    } else {
        (Color::TRANSPARENT, theme.input, SizedBox::shrink().into())
    };
    let mark = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(MARK / 2.0)),
        )
        .child(check);
    let back = if state.hovered {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    Container::new()
        .height(28.0)
        .padding(EdgeInsets::symmetric(4.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(back)
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(
            Row::new([
                Widget::from(mark),
                Expanded::new(
                    Text::new(name)
                        .style(style)
                        .max_lines(Some(1))
                        .overflow(TextOverflow::Ellipsis),
                )
                .into(),
            ])
            .spacing(8.0),
        )
        .into()
}

impl From<Todo> for Widget {
    fn from(value: Todo) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
