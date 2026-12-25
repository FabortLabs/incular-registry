# Plan

What an assistant is going to do, with what is done ticked off.

```sh
cargo incular add toolui/plan
```

- Works with incular 0.1.6
- Also adds: collapsible, progress, theme, toolui/panel, toolui/task_state

## Usage

```rust
use crate::ui::toolui::{
    plan::{Plan, Task},
    task_state::TaskState,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tasks = [
        Task::new("Read the old reports", TaskState::Done),
        Task::new("Collect this year's numbers", TaskState::Done),
        Task::new("Write the summary", TaskState::Running).detail("Two of five pages"),
        Task::new("Draw the charts", TaskState::Pending),
        Task::new("Check the spelling", TaskState::Pending),
        Task::new("Print it", TaskState::Cancelled),
    ];
    let plan = Plan::new("Yearly report", tasks).description("Ready by Friday.");
    SizedBox::new().width(400.0).child(plan).into()
}
```

## ui/toolui/plan.rs

```rust
//! What an assistant is going to do, with what is done ticked off.

use super::{
    super::{collapsible::Collapsible, progress::Progress, theme::Theme},
    panel::{heading, panel, stack},
    task_state::TaskState,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Task {
    title: String,
    state: TaskState,
    detail: Option<String>,
}

impl Task {
    #[must_use]
    pub fn new(title: impl Into<String>, state: TaskState) -> Self {
        Self {
            title: title.into(),
            state,
            detail: None,
        }
    }

    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    title: String,
    description: Option<String>,
    tasks: Rc<[Task]>,
    shown: usize,
}

impl Plan {
    #[must_use]
    pub fn new(title: impl Into<String>, tasks: impl IntoIterator<Item = Task>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tasks: tasks.into_iter().collect(),
            shown: 4,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How many tasks show before the rest is folded away. Defaults to 4.
    #[must_use]
    pub const fn shown(mut self, count: usize) -> Self {
        self.shown = count;
        self
    }

    fn build(&self, theme: &Theme, open: &Signal<bool>) -> Widget {
        let count = self.tasks.len();
        let done = self
            .tasks
            .iter()
            .filter(|task| task.state == TaskState::Done)
            .count();
        let progress = f32::from(u16::try_from(done).unwrap_or(u16::MAX))
            / f32::from(u16::try_from(count).unwrap_or(u16::MAX).max(1));
        let note = format!("{done} of {count} done");
        let (first, rest) = self.tasks.split_at(self.shown.min(count));
        let mut parts = vec![
            heading(theme, &self.title, self.description.as_deref()),
            stack(
                [
                    Text::new(note)
                        .style(Theme::small(theme.muted_foreground))
                        .into(),
                    Progress::new(self.title.clone(), progress).into(),
                ],
                8.0,
            ),
            list(theme, first),
        ];
        if !rest.is_empty() {
            let (theme, hidden) = (*theme, Rc::<[Task]>::from(rest));
            let title = format!("{} more", rest.len());
            parts.push(Collapsible::new(title, open.clone(), move || list(&theme, &hidden)).into());
        }
        panel(theme, &self.title, stack(parts, 16.0))
    }
}

fn list(theme: &Theme, tasks: &[Task]) -> Widget {
    let rows = tasks
        .iter()
        .map(|task| task.state.row(theme, &task.title, task.detail.as_deref()));
    Semantics::new(stack(rows, 12.0))
        .role(SemanticRole::List)
        .container(true)
        .explicit_child_nodes(true)
        .into()
}

impl From<Plan> for Widget {
    fn from(value: Plan) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |open, context| value.build(&Theme::of(context), open),
        )
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
