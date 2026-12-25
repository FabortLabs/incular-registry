# Announcement

A pill that announces something new, with a tag in front.

```sh
cargo incular add kibo/announcement
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::kibo::announcement::Announcement;
use incular::prelude::*;

pub fn preview() -> Widget {
    Announcement::new("New", "Components now come in groups")
        .on_press(|| {})
        .into()
}
```

## ui/kibo/announcement.rs

```rust
//! A pill that announces something new, with a tag in front.

use super::super::{pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Announcement {
    tag: String,
    title: String,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Announcement {
    #[must_use]
    pub fn new(tag: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            tag: tag.into(),
            title: title.into(),
            on_press: None,
        }
    }

    /// Makes the announcement a button.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn draw(&self, theme: &Theme, hovered: bool) -> Widget {
        let text = |text: &str, color: Color| {
            Text::new(text)
                .style(Theme::small(color).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let tag = Container::new()
            .padding(EdgeInsets::symmetric(10.0, 3.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.secondary)
                    .border_radius(BorderRadius::circular(11.0)),
            )
            .child(text(&self.tag, theme.secondary_foreground));
        let fill = if hovered {
            theme.accent
        } else {
            theme.background
        };
        Container::new()
            .padding(EdgeInsets::only(4.0, 4.0, 12.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(
                Row::new([
                    Widget::from(tag),
                    Flexible::new(text(&self.title, theme.foreground)).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0),
            )
            .into()
    }
}

impl From<Announcement> for Widget {
    fn from(value: Announcement) -> Self {
        let label = format!("{}: {}", value.tag, value.title);
        match value.on_press.clone() {
            Some(on_press) => {
                Pressable::new(label, move |theme, state| value.draw(theme, state.hovered))
                    .radius(16.0)
                    .on_press(move || on_press())
                    .into()
            }
            None => Builder::new(move |context| value.draw(&Theme::of(context), false)).into(),
        }
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
