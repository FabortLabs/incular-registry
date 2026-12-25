# Table of contents

The headings of a page as short bars that open into a list.

```sh
cargo incular add fluid/table_of_contents
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::fluid::table_of_contents::{Heading, TableOfContents};
use incular::prelude::*;

pub fn preview() -> Widget {
    let current = Signal::new(1);
    Builder::new(move |_| {
        let select = current.clone();
        let headings = [
            Heading::new("Getting started"),
            Heading::new("Theme"),
            Heading::new("Colors").level(1),
            Heading::new("Text").level(1),
            Heading::new("Components"),
        ];
        TableOfContents::new(headings, current.get(), move |index| {
            select.set(index);
        })
        .into()
    })
    .into()
}
```

## ui/fluid/table_of_contents.rs

```rust
//! The headings of a page as short bars that open into a list.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug)]
pub struct Heading {
    text: String,
    level: u8,
}

impl Heading {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: 0,
        }
    }

    /// 0 for a section, 1 for a part of the section before it and so on.
    #[must_use]
    pub const fn level(mut self, level: u8) -> Self {
        self.level = level;
        self
    }
}

/// It opens while the pointer or the keyboard is on it. Every heading is a
/// link all the time, also for screen readers.
#[derive(Clone)]
pub struct TableOfContents {
    headings: Rc<[Heading]>,
    current: usize,
    on_select: Rc<dyn Fn(usize)>,
}

/// Why one mounted table is open.
struct Local {
    hovered: Signal<bool>,
    focused: Signal<bool>,
}

impl TableOfContents {
    /// `current` is the place of the heading being read. `on_select` should
    /// scroll to the one it gets.
    #[must_use]
    pub fn new(
        headings: impl IntoIterator<Item = Heading>,
        current: usize,
        on_select: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            headings: headings.into_iter().collect(),
            current,
            on_select: Rc::new(on_select),
        }
    }

    fn row(&self, index: usize, open: bool) -> Widget {
        let (heading, on_select) = (self.headings[index].clone(), self.on_select.clone());
        let current = index == self.current;
        Pressable::new(heading.text.clone(), move |theme, state| {
            let strong = current || state.hovered;
            if open {
                item(theme, &heading, strong)
            } else {
                bar(theme, heading.level, strong)
            }
        })
        .radius(4.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Link).selected(current))
        .on_press(move || on_select(index))
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let open = local.hovered.get() || local.focused.get();
        let rows = (0..self.headings.len()).map(|index| self.row(index, open));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        // Always decorated: the links would lose their focus if the widgets
        // around them changed.
        let decoration = if open {
            theme.popover_decoration()
        } else {
            BoxDecoration::new()
        };
        let card = Container::new()
            .padding(EdgeInsets::all(8.0))
            .decoration(decoration);
        let (enter, leave) = (local.hovered.clone(), local.hovered.clone());
        let card = MouseRegion::new(AnimatedSize::new(
            Duration::from_millis(150),
            card.child(rows),
        ))
        .on_enter(move |_| {
            enter.set(true);
        })
        .on_exit(move |_| {
            leave.set(false);
        });
        let focused = local.focused.clone();
        let card = Focus::new(card)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |focus| {
                focused.set(focus);
            });
        Semantics::new(card)
            .role(SemanticRole::Navigation)
            .label("On this page")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// A heading while the table is closed. Tall enough to press.
fn bar(theme: &Theme, level: u8, strong: bool) -> Widget {
    let color = if strong {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let line = Container::new()
        .width((f32::from(level).mul_add(-6.0, 24.0)).max(8.0))
        .height(if strong { 3.0 } else { 2.0 })
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(1.5)),
        );
    Container::new()
        .width(24.0)
        .height(24.0)
        .alignment(Alignment::CENTER_LEFT)
        .child(ExcludeSemantics::new(line))
        .into()
}

/// A heading while the table is open.
fn item(theme: &Theme, heading: &Heading, strong: bool) -> Widget {
    let style = if strong {
        Theme::label(theme.popover_foreground)
    } else {
        Theme::text(theme.muted_foreground)
    };
    let indent = f32::from(heading.level).mul_add(14.0, 8.0);
    Container::new()
        .height(30.0)
        .padding(EdgeInsets::only(indent, 0.0, 12.0, 0.0))
        .child(
            Row::new([Text::new(heading.text.clone())
                .style(style)
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        )
        .into()
}

impl From<TableOfContents> for Widget {
    fn from(value: TableOfContents) -> Self {
        Self::with_mounted_value(
            || Local {
                hovered: Signal::new(false),
                focused: Signal::new(false),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
