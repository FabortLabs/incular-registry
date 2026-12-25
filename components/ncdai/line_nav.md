# Line nav

Links drawn as lines, the current one longer than the rest.

```sh
cargo incular add ncdai/line_nav
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::ncdai::line_nav::LineNav;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |current, _| {
            let titles = ["Overview", "Install", "Usage", "Examples", "Questions"];
            let nav = LineNav::new("On this page", titles, current.clone());
            SizedBox::new().width(160.0).child(nav).into()
        },
    )
}
```

## ui/ncdai/line_nav.rs

```rust
//! Links drawn as lines, the current one longer than the rest.

use super::super::{pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

/// Bound to a signal with the index of the current link. The names of the
/// others show under the pointer or with the keyboard focus.
#[derive(Clone)]
pub struct LineNav {
    label: String,
    titles: Vec<String>,
    current: Signal<usize>,
}

impl LineNav {
    /// `label` is the accessible name of the whole.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        titles: impl IntoIterator<Item = impl Into<String>>,
        current: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            titles: titles.into_iter().map(Into::into).collect(),
            current,
        }
    }

    fn build(&self) -> Widget {
        let current = self.current.get();
        let links = self.titles.iter().enumerate();
        let links = links.map(|(index, title)| self.link(index, title, index == current));
        let column = Column::new(links)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        Semantics::new(column)
            .role(SemanticRole::Navigation)
            .label(self.label.clone())
            .into()
    }

    fn link(&self, index: usize, title: &str, active: bool) -> Widget {
        let (drawn, chosen) = (title.to_owned(), self.current.clone());
        Pressable::new(title, move |theme, state| {
            line(theme, &drawn, active, state.hovered || state.focus_visible)
        })
        .radius(4.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Link).selected(active))
        .on_press(move || {
            chosen.set(index);
        })
        .into()
    }
}

fn line(theme: &Theme, title: &str, active: bool, near: bool) -> Widget {
    /// How fast lines grow and names appear.
    const QUICK: Duration = Duration::from_millis(200);
    let shown = active || near;
    let color = if active {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let line = AnimatedContainer::new(QUICK)
        .width(if shown { 40.0 } else { 24.0 })
        .height(if active { 2.0 } else { 1.0 })
        .decoration(BoxDecoration::new().color(color));
    let title = Text::new(title)
        .style(Theme::label(color))
        .max_lines(Some(1));
    let title = AnimatedOpacity::new(if shown { 1.0 } else { 0.0 }, QUICK, title);
    let row = Row::new([Widget::from(line), title.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0);
    SizedBox::new()
        .height(28.0)
        .child(Padding::new(EdgeInsets::symmetric(4.0, 0.0), row))
        .into()
}

impl From<LineNav> for Widget {
    fn from(value: LineNav) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
