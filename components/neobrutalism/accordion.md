# Accordion

Outlined sections that fold open.

```sh
cargo incular add neobrutalism/accordion
```

- Works with incular 0.1.6
- Also adds: icon, neobrutalism/brutal, pressable, theme

## Usage

```rust
use crate::ui::{neobrutalism::accordion::Accordion, theme::Theme};
use incular::prelude::*;

fn answer(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

pub fn preview() -> Widget {
    Accordion::new(Signal::new(Some(0)))
        .section("Is it loud?", || {
            answer("Yes. Thick lines, hard shadows and strong colours.")
        })
        .section("Can I change the colour?", || {
            answer("Edit the colours in brutal.rs, once for the whole group.")
        })
        .into()
}
```

## ui/neobrutalism/accordion.rs

```rust
//! Outlined sections that fold open.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    brutal::{Brutal, SHADOW},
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
        let brutal = Brutal::of(theme);
        let text = title.clone();
        let toggle = self.open.clone();
        let head =
            Pressable::new(title.clone(), move |_, _| {
                let ink = brutal.main_foreground;
                let glyph = if open {
                    Glyph::ChevronUp
                } else {
                    Glyph::ChevronDown
                };
                let title = Text::new(text.clone()).style(Theme::label(ink));
                let row = Row::new([Widget::from(Expanded::new(title)), icon(glyph, 18.0, ink)]);
                let square = if open { 0.0 } else { brutal.radius - 2.0 };
                let top = Radius::circular(brutal.radius - 2.0);
                let low = Radius::circular(square);
                Container::new()
                    .padding(EdgeInsets::symmetric(16.0, 14.0))
                    .decoration(BoxDecoration::new().color(brutal.main).border_radius(
                        BorderRadius {
                            top_left: top,
                            top_right: top,
                            bottom_left: low,
                            bottom_right: low,
                        },
                    ))
                    .child(row)
                    .into()
            })
            .radius(brutal.radius)
            .semantics(move |semantics| semantics.expanded(open))
            .on_press(move || {
                toggle.set((!open).then_some(index));
            });
        let mut parts = vec![Widget::from(head)];
        if open {
            let line = Container::new().height(2.0).color(brutal.outline);
            parts.push(line.into());
            parts.push(Padding::new(EdgeInsets::all(16.0), content()).into());
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let shadow = if open { SHADOW } else { 0.0 };
        Container::new()
            .padding(EdgeInsets::all(2.0))
            .decoration(brutal.decoration(theme.card, shadow))
            .child(parts)
            .into()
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

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
