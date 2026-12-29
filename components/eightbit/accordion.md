# Accordion

Blocky sections that fold open.

```sh
cargo incular add eightbit/accordion
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, theme

## Usage

```rust
use crate::ui::{
    eightbit::{accordion::Accordion, pixel::words},
    theme::Theme,
};
use incular::prelude::*;

fn answer(text: &'static str) -> Widget {
    Builder::new(move |context| words(text, Theme::of(context).muted_foreground, 12.0).into())
        .into()
}

pub fn preview() -> Widget {
    Accordion::new(Signal::new(Some(0)))
        .section("How do I save?", || answer("Find a camp fire and rest."))
        .section("Where is the key?", || answer("Under the third barrel."))
        .into()
}
```

## ui/eightbit/accordion.rs

```rust
//! Blocky sections that fold open.

use super::{
    super::{pressable::Pressable, theme::Theme},
    pixel::{frame, words},
};
use incular::prelude::*;
use std::rc::Rc;

type Content = Rc<dyn Fn() -> Widget>;

/// `open` is the section that is open, counted from 0. Opening one closes the
/// other.
#[derive(Clone)]
pub struct Accordion {
    open: Signal<Option<usize>>,
    sections: Vec<(String, Content)>,
}

impl Accordion {
    #[must_use]
    pub const fn new(open: Signal<Option<usize>>) -> Self {
        Self {
            open,
            sections: Vec::new(),
        }
    }

    #[must_use]
    pub fn section(
        mut self,
        title: impl Into<String>,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        self.sections.push((title.into(), Rc::new(content)));
        self
    }

    fn part(&self, index: usize, theme: &Theme) -> Widget {
        let (title, content) = &self.sections[index];
        let open = self.open.get() == Some(index);
        let (text, toggle) = (title.clone(), self.open.clone());
        let head = Pressable::new(title.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let mark = words(if open { "-" } else { "+" }, theme.foreground, 16.0);
            let title = words(text.clone(), theme.foreground, 13.0);
            Container::new()
                .padding(EdgeInsets::symmetric(12.0, 10.0))
                .color(fill)
                .child(Row::new([Widget::from(Expanded::new(title)), mark.into()]))
                .into()
        })
        .radius(0.0)
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            toggle.set((!open).then_some(index));
        });
        let mut parts = vec![Widget::from(head)];
        if open {
            let inside = EdgeInsets::only(12.0, 4.0, 12.0, 14.0);
            parts.push(Padding::new(inside, content()).into());
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        frame(parts, theme.card, theme.foreground)
    }
}

impl From<Accordion> for Widget {
    fn from(value: Accordion) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let parts = (0..value.sections.len()).map(|index| value.part(index, &theme));
            Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0)
                .into()
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
