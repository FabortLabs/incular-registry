# Status island

A pill that tells how the tasks in the background go, and opens to list them.

```sh
cargo incular add kokonutui/status_island
```

- Works with incular 0.1.6
- Also adds: icon, marks, pressable, spinner, theme

## Usage

```rust
use crate::ui::kokonutui::status_island::{IslandTask, StatusIsland, TaskState};
use incular::prelude::*;

pub fn preview() -> Widget {
    StatusIsland::new([
        IslandTask::new("Uploading photos", TaskState::Running(Some(64))),
        IslandTask::new("Making thumbnails", TaskState::Running(None)),
        IslandTask::new("Backup", TaskState::Done),
    ])
    .into()
}
```

## Examples

### Something failed

```rust
use crate::ui::kokonutui::status_island::{IslandTask, StatusIsland, TaskState};
use incular::prelude::*;

pub fn failed() -> Widget {
    StatusIsland::new([
        IslandTask::new("Uploading photos", TaskState::Done),
        IslandTask::new("Publishing the album", TaskState::Failed),
    ])
    .into()
}
```

## ui/kokonutui/status_island.rs

```rust
//! A pill that tells how the tasks in the background go, and opens to list
//! them.

use super::super::{
    icon::{Glyph, icon},
    marks::{Mark, mark},
    pressable::Pressable,
    spinner::Spinner,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ExcludeSemantics},
};
use std::time::Duration;

/// How far a task is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskState {
    /// With the percent that is done, if that is known.
    Running(Option<u8>),
    Done,
    Failed,
}

#[derive(Clone, Debug)]
pub struct IslandTask {
    name: String,
    state: TaskState,
}

impl IslandTask {
    #[must_use]
    pub fn new(name: impl Into<String>, state: TaskState) -> Self {
        Self {
            name: name.into(),
            state,
        }
    }
}

/// It is always dark. While it is closed, the task that needs looking at
/// most is shown.
#[derive(Clone, Debug)]
pub struct StatusIsland {
    tasks: Vec<IslandTask>,
}

const TEXT: Color = hex(0x00fa_fafa);
const FAINT: Color = hex(0x00a1_a1aa);

impl StatusIsland {
    #[must_use]
    pub fn new(tasks: impl IntoIterator<Item = IslandTask>) -> Self {
        Self {
            tasks: tasks.into_iter().collect(),
        }
    }

    /// What failed first, then what runs, then what is done.
    fn first(&self) -> Option<&IslandTask> {
        self.tasks.iter().min_by_key(|task| match task.state {
            TaskState::Failed => 0,
            TaskState::Running(_) => 1,
            TaskState::Done => 2,
        })
    }

    fn line(task: &IslandTask) -> Widget {
        let (sign, word) = match task.state {
            TaskState::Running(percent) => (
                Spinner::new("Running").size(14.0).color(TEXT).into(),
                percent.map_or_else(|| "Running".to_owned(), |percent| format!("{percent}%")),
            ),
            TaskState::Done => (mark(Mark::Done, 15.0, hex(0x004a_de80)), "Done".to_owned()),
            TaskState::Failed => (
                mark(Mark::Failed, 15.0, hex(0x00f8_7171)),
                "Failed".to_owned(),
            ),
        };
        Row::new([
            sign,
            Expanded::new(
                Text::new(task.name.clone())
                    .style(Theme::label(TEXT))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            )
            .into(),
            Text::new(word).style(Theme::small(FAINT)).into(),
        ])
        .spacing(10.0)
        .into()
    }

    fn build(&self, open: &Signal<bool>) -> Widget {
        let Some(first) = self.first() else {
            return SizedBox::shrink().into();
        };
        let shows = open.get();
        let running = self.tasks.iter();
        let running = running.filter(|task| matches!(task.state, TaskState::Running(_)));
        let summary = match running.count() {
            0 => "Nothing is running".to_owned(),
            1 => "1 task is running".to_owned(),
            count => format!("{count} tasks are running"),
        };
        let inside: Widget = if shows {
            let head = Text::new(summary.clone()).style(Theme::small(FAINT));
            let lines = self.tasks.iter().map(Self::line);
            Column::new(std::iter::once(head.into()).chain(lines))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0)
                .into()
        } else {
            Self::line(first)
        };
        let more = self.tasks.len() - 1;
        let sign = icon(
            if shows {
                Glyph::ChevronUp
            } else {
                Glyph::ChevronDown
            },
            14.0,
            FAINT,
        );
        let end: Widget = if more > 0 && !shows {
            let more = Text::new(format!("+{more}")).style(Theme::small(FAINT));
            Row::new([more.into(), sign])
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0)
                .into()
        } else {
            sign
        };
        let toggle = open.clone();
        let radius = if shows { 22.0 } else { 20.0 };
        let names = self.tasks.iter().map(|task| {
            let state = match task.state {
                TaskState::Running(Some(percent)) => format!("{percent}%"),
                TaskState::Running(None) => "running".to_owned(),
                TaskState::Done => "done".to_owned(),
                TaskState::Failed => "failed".to_owned(),
            };
            format!("{}: {state}", task.name)
        });
        let names = names.collect::<Vec<_>>().join(", ");
        Pressable::new(summary, move |_, state| {
            let fill = if state.hovered {
                hex(0x0027_272a)
            } else {
                hex(0x0018_181b)
            };
            let line = Row::new([Expanded::new(inside.clone()).into(), end.clone()])
                .cross_axis_alignment(if shows {
                    CrossAxisAlignment::Start
                } else {
                    CrossAxisAlignment::Center
                })
                .spacing(12.0);
            let pill = Container::new()
                .width(if shows { 320.0 } else { 270.0 })
                .padding(EdgeInsets::symmetric(16.0, if shows { 16.0 } else { 11.0 }))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, hex(0x003f_3f46)))
                        .border_radius(BorderRadius::circular(radius))
                        .box_shadow(Theme::elevation()),
                )
                .child(ExcludeSemantics::new(line));
            AnimatedSize::new(Duration::from_millis(280), pill)
                .alignment(Alignment::TOP_CENTER)
                .into()
        })
        .radius(radius)
        .semantics(move |semantics| semantics.expanded(shows).description(names.clone()))
        .on_press(move || {
            toggle.set(!shows);
        })
        .into()
    }
}

impl From<StatusIsland> for Widget {
    fn from(value: StatusIsland) -> Self {
        Self::with_mounted_value(|| Signal::new(false), move |open, _| value.build(open))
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
