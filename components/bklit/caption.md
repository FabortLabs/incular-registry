# Caption

A chart whose parts explain themselves in a line below it.

```sh
cargo incular add bklit/caption
```

- Works with incular 0.1.6
- Also adds: evilcharts/chart, theme

## ui/bklit/caption.rs

```rust
//! A chart whose parts explain themselves in a line below it.

use super::super::{evilcharts::chart::HEIGHT, theme::Theme};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::rc::Rc;

/// Draws the parts, told which one is under the pointer.
type Parts = Rc<dyn Fn(&Theme, &Hovered) -> Widget>;

/// Which part the pointer is on.
#[derive(Clone)]
pub struct Hovered(Signal<Option<usize>>);

impl Hovered {
    #[must_use]
    pub fn get(&self) -> Option<usize> {
        self.0.get()
    }

    /// For parts that are not rectangles: says which one the pointer is on.
    pub fn set(&self, part: Option<usize>) {
        self.0.set(part);
    }

    /// Notices the pointer on `child`, the part with this index.
    #[must_use]
    pub fn watch(&self, index: usize, child: impl Into<Widget>) -> Widget {
        let (enter, leave) = (self.0.clone(), self.0.clone());
        MouseRegion::new(child)
            .on_enter(move |_| {
                enter.set(Some(index));
            })
            .on_exit(move |_| {
                // The next part may have been entered already.
                if leave.get_untracked() == Some(index) {
                    leave.set(None);
                }
            })
            .into()
    }
}

/// As large as its parent allows, and [`HEIGHT`] high where that sets no limit.
#[derive(Clone)]
pub struct Captioned {
    /// What the chart shows, for assistive technology.
    pub label: String,
    /// The line below while the pointer is elsewhere.
    pub summary: String,
    /// What each part shows.
    pub parts: Rc<[String]>,
    pub draw: Parts,
}

impl Captioned {
    fn build(&self, theme: &Theme, hovered: &Hovered) -> Widget {
        let line = hovered
            .get()
            .and_then(|index| self.parts.get(index))
            .unwrap_or(&self.summary);
        let caption = Text::new(line.clone())
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let chart = Column::new([
            Widget::from(Expanded::new((self.draw)(theme, hovered))),
            caption.into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(self.parts.join("; "))
            .into()
    }
}

impl From<Captioned> for Widget {
    fn from(value: Captioned) -> Self {
        let chart = Self::with_mounted_value(
            || Hovered(Signal::new(None)),
            move |hovered, context| value.build(&Theme::of(context), hovered),
        );
        LimitedBox::new(chart).max_height(HEIGHT).into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
