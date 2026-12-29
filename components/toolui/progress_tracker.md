# Progress tracker

The steps of something that takes a while, and the time it took so far.

```sh
cargo incular add toolui/progress_tracker
```

- Works with incular 0.1.6
- Also adds: code_block, elapsed, theme, toolui/panel, toolui/task_state

## Usage

```rust
use crate::ui::{
    timer::every,
    toolui::{
        progress_tracker::{ProgressTracker, Step},
        task_state::TaskState,
    },
};
use incular::prelude::*;
use std::time::Duration;

const TESTS: u64 = 530;

pub fn preview() -> Widget {
    let seconds = Signal::new(163_u64);
    let elapsed = seconds.clone();
    let tracker = Builder::new(move |_| {
        let seconds = elapsed.get();
        let done = (seconds * 3 - 77).min(TESTS);
        let (test, publish) = if done < TESTS {
            (TaskState::Running, TaskState::Pending)
        } else {
            (TaskState::Done, TaskState::Running)
        };
        let steps = [
            Step::new("Build", TaskState::Done),
            Step::new("Test", test).detail(format!("{done} of {TESTS} tests")),
            Step::new("Publish", publish),
        ];
        ProgressTracker::new("Release 2.4", steps)
            .elapsed(Duration::from_secs(seconds))
            .into()
    });
    let tick = move || seconds.update(|seconds| *seconds += 1);
    let tracker = SizedBox::new().width(400.0).child(tracker);
    every(Duration::from_secs(1), Signal::new(true), tick, tracker)
}
```

## ui/toolui/progress_tracker.rs

```rust
//! The steps of something that takes a while, and the time it took so far.

use super::{
    super::{code_block::code_style, elapsed::elapsed, theme::Theme},
    panel::{panel, stack},
    task_state::TaskState,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug)]
pub struct Step {
    title: String,
    state: TaskState,
    detail: Option<String>,
}

impl Step {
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
pub struct ProgressTracker {
    title: String,
    steps: Rc<[Step]>,
    elapsed: Option<Duration>,
}

impl ProgressTracker {
    #[must_use]
    pub fn new(title: impl Into<String>, steps: impl IntoIterator<Item = Step>) -> Self {
        Self {
            title: title.into(),
            steps: steps.into_iter().collect(),
            elapsed: None,
        }
    }

    /// The time so far, which your app keeps up to date.
    #[must_use]
    pub const fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = Some(elapsed);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut bar: Vec<Widget> = vec![
            Expanded::new(Text::new(self.title.clone()).style(Theme::title(theme.card_foreground)))
                .into(),
        ];
        bar.extend(self.elapsed.map(|time| {
            Text::new(elapsed(time))
                .style(code_style(theme.muted_foreground))
                .into()
        }));
        let last = self.steps.len().saturating_sub(1);
        let steps = self.steps.iter().enumerate().map(|(index, step)| {
            let row = step.state.row(theme, &step.title, step.detail.as_deref());
            if index == last {
                return row;
            }
            connected(theme, row)
        });
        let steps = Semantics::new(stack(steps, 0.0))
            .role(SemanticRole::List)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true);
        let parts = [Row::new(bar).into(), steps.into()];
        panel(theme, &self.title, stack(parts, 16.0))
    }
}

/// A row with a line down to the mark of the next one.
fn connected(theme: &Theme, row: Widget) -> Widget {
    const GAP: f32 = 16.0;
    let line = Container::new().color(theme.border);
    Stack::new([
        Widget::from(
            Positioned::new(ExcludeSemantics::new(line))
                .left(9.5)
                .top(22.0)
                .bottom(2.0)
                .width(1.0),
        ),
        Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, GAP), row).into(),
    ])
    .into()
}

impl From<ProgressTracker> for Widget {
    fn from(value: ProgressTracker) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
