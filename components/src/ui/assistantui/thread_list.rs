//! All conversations, by when they were, with a field to search them.

use super::super::{
    input::Input,
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Thread {
    title: String,
    group: String,
    unread: bool,
}

impl Thread {
    /// Threads next to each other with the same `group`, such as "Today" or
    /// "Pinned", stand under one heading.
    #[must_use]
    pub fn new(title: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            group: group.into(),
            unread: false,
        }
    }

    /// Something in it was not seen yet.
    #[must_use]
    pub const fn unread(mut self) -> Self {
        self.unread = true;
        self
    }
}

/// `chosen` counts from 0, whatever is searched for.
#[derive(Clone)]
pub struct ThreadList {
    threads: Rc<[Thread]>,
    chosen: Signal<Option<usize>>,
}

struct Local {
    query: TextEditingController,
    wanted: Signal<String>,
}

impl ThreadList {
    #[must_use]
    pub fn new(threads: impl IntoIterator<Item = Thread>, chosen: Signal<Option<usize>>) -> Self {
        Self {
            threads: threads.into_iter().collect(),
            chosen,
        }
    }

    fn row(&self, index: usize, thread: &Thread) -> Widget {
        let here = self.chosen.get() == Some(index);
        let (own, chosen) = (thread.clone(), self.chosen.clone());
        let row = Pressable::new(thread.title.clone(), move |theme, state| {
            let fill = if here || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let weight = if own.unread {
                Theme::label(theme.foreground)
            } else {
                Theme::text(theme.foreground)
            };
            let title = Text::new(own.title.clone())
                .style(weight)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let dot: Option<Widget> = own.unread.then(|| {
                Container::new()
                    .width(7.0)
                    .height(7.0)
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.primary)
                            .border_radius(BorderRadius::circular(3.5)),
                    )
                    .into()
            });
            let line = std::iter::once(Expanded::new(title).into()).chain(dot);
            Container::new()
                .padding(EdgeInsets::symmetric(10.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Row::new(line).spacing(8.0))
                .into()
        });
        let row = if thread.unread {
            row.semantics(move |semantics| semantics.selected(here).description("Unread"))
        } else {
            row.semantics(move |semantics| semantics.selected(here))
        };
        row.on_press(move || {
            chosen.set(Some(index));
        })
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let wanted = local.wanted.get().trim().to_lowercase();
        let gray = theme.muted_foreground;
        let signal = local.wanted.clone();
        let search = Input::new("Search", local.query.clone())
            .placeholder("Search")
            .leading(mark(Mark::Search, 14.0, gray))
            .on_change(move |text| {
                signal.set(text);
            });
        let mut rows: Vec<Widget> = Vec::new();
        let mut group = None;
        for (index, thread) in self.threads.iter().enumerate() {
            if !thread.title.to_lowercase().contains(&wanted) {
                continue;
            }
            if group != Some(&thread.group) {
                let name = Text::new(thread.group.clone()).style(Theme::small(gray));
                rows.push(Padding::new(EdgeInsets::only(10.0, 10.0, 0.0, 4.0), name).into());
                group = Some(&thread.group);
            }
            rows.push(self.row(index, thread));
        }
        if rows.is_empty() {
            let none = Text::new("Nothing found").style(Theme::text(gray));
            rows.push(Padding::new(EdgeInsets::all(10.0), none).into());
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(1.0);
        Column::new([Widget::from(search), rows.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0)
            .into()
    }
}

impl From<ThreadList> for Widget {
    fn from(value: ThreadList) -> Self {
        let local = || Local {
            query: TextEditingController::new(),
            wanted: Signal::new(String::new()),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
