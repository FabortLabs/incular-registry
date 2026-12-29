# Code run

Code that an assistant wrote, with what it printed when it ran.

```sh
cargo incular add kokonutui/code_run
```

- Works with incular 0.1.6
- Also adds: button, code_block, icon, marks, spinner, theme

## Usage

```rust
use crate::ui::{
    kokonutui::code_run::{CodeRun, RunState},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const CODE: &str = "let nights = [82, 91, 78];
let total: u32 = nights.iter().sum();
println!(\"{} on average\", total / 3);";

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(RunState::Ready), Signal::new(false)),
        |(state, running), _| {
            let (start, go) = (state.clone(), running.clone());
            let code = CodeRun::new("average.rs", CODE, move || {
                start.set(RunState::Running);
                go.set(true);
            });
            let done = matches!(state.get(), RunState::Done(_));
            let output = if done { "83 on average" } else { "" };
            let code = code.output(output).state(state.get());
            let code = SizedBox::new().width(400.0).child(code);
            // Stands in for a sandbox that runs it.
            let time = Duration::from_millis(1200);
            let (end, stop) = (state.clone(), running.clone());
            let tick = move || {
                stop.set(false);
                end.set(RunState::Done(time));
            };
            every(time, running.clone(), tick, code)
        },
    )
}

/// It ran
pub fn done() -> Widget {
    let code = CodeRun::new("average.rs", CODE, || {})
        .output("83 on average")
        .state(RunState::Done(Duration::from_millis(800)));
    SizedBox::new().width(400.0).child(code).into()
}
```

## Examples

### It ran

```rust
use crate::ui::kokonutui::code_run::{CodeRun, RunState};
use incular::prelude::*;
use std::time::Duration;

const CODE: &str = "let nights = [82, 91, 78];
let total: u32 = nights.iter().sum();
println!(\"{} on average\", total / 3);";

pub fn done() -> Widget {
    let code = CodeRun::new("average.rs", CODE, || {})
        .output("83 on average")
        .state(RunState::Done(Duration::from_millis(800)));
    SizedBox::new().width(400.0).child(code).into()
}
```

### It failed

```rust
use crate::ui::kokonutui::code_run::{CodeRun, RunState};
use incular::prelude::*;

pub fn failed() -> Widget {
    let code = CodeRun::new("average.rs", "let nights = [];\nnights.sum()", || {})
        .output("error[E0282]: type annotations needed")
        .state(RunState::Failed);
    SizedBox::new().width(400.0).child(code).into()
}
```

## ui/kokonutui/code_run.rs

```rust
//! Code that an assistant wrote, with what it printed when it ran.

use super::super::{
    button::{Button, ButtonVariant},
    code_block::{code_style, frame},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    spinner::Spinner,
    theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// How the last run went.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RunState {
    /// It has not run yet.
    #[default]
    Ready,
    Running,
    /// With the time that it took.
    Done(Duration),
    Failed,
}

#[derive(Clone)]
pub struct CodeRun {
    file: String,
    code: String,
    output: String,
    state: RunState,
    on_run: Rc<dyn Fn()>,
}

impl CodeRun {
    #[must_use]
    pub fn new(
        file: impl Into<String>,
        code: impl Into<String>,
        on_run: impl Fn() + 'static,
    ) -> Self {
        Self {
            file: file.into(),
            code: code.into(),
            output: String::new(),
            state: RunState::default(),
            on_run: Rc::new(on_run),
        }
    }

    /// What it printed so far. It can be given more while it runs.
    #[must_use]
    pub fn output(mut self, output: impl Into<String>) -> Self {
        self.output = output.into();
        self
    }

    #[must_use]
    pub const fn state(mut self, state: RunState) -> Self {
        self.state = state;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let running = self.state == RunState::Running;
        let run = self.on_run.clone();
        let again = !matches!(self.state, RunState::Ready | RunState::Running);
        let label = if again { "Run again" } else { "Run" };
        let button = Button::icon(label, move |color| {
            if again {
                mark(Mark::Retry, 16.0, color)
            } else {
                icon(Glyph::Play, 16.0, color)
            }
        });
        let button = button
            .variant(ButtonVariant::Ghost)
            .enabled(!running)
            .on_press(move || run());
        let name = Text::new(self.file.clone()).style(Theme::small(theme.muted_foreground));
        let bar = Row::new([Expanded::new(name).into(), Widget::from(button)]);
        let text = |text: &str, color| {
            let text = Text::new(text).style(code_style(color));
            Padding::new(EdgeInsets::all(14.0), text)
        };
        let mut content: Vec<Widget> = vec![text(&self.code, theme.foreground).into()];
        let state: Option<(Widget, String)> = match self.state {
            RunState::Ready => None,
            RunState::Running => {
                let spinner = Spinner::new("Running").size(14.0);
                Some((spinner.into(), "Running".to_owned()))
            }
            RunState::Done(time) => {
                let said = format!("Ran in {:.1} s", time.as_secs_f32());
                Some((mark(Mark::Done, 14.0, theme.primary), said))
            }
            RunState::Failed => {
                let sign = mark(Mark::Failed, 14.0, theme.destructive_text());
                Some((sign, "It failed".to_owned()))
            }
        };
        if let Some((sign, said)) = state {
            let color = if self.state == RunState::Failed {
                theme.destructive_text()
            } else {
                theme.muted_foreground
            };
            let said = Text::new(said).style(Theme::small(color));
            let said = Semantics::new(said).live_region(true);
            let head = Row::new([sign, said.into()]).spacing(8.0);
            let head = Padding::new(EdgeInsets::only(14.0, 10.0, 14.0, 0.0), head);
            let printed = (!self.output.is_empty()).then(|| {
                let color = if self.state == RunState::Failed {
                    theme.destructive_text()
                } else {
                    theme.foreground
                };
                Widget::from(text(&self.output, color))
            });
            let printed = printed.unwrap_or_else(|| SizedBox::new().height(10.0).into());
            let result = Column::new([Widget::from(head), printed])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            content.push(Container::new().color(theme.muted).child(result).into());
        }
        let content = Column::new(content)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        frame(theme, Some(bar.into()), content)
    }
}

impl From<CodeRun> for Widget {
    fn from(value: CodeRun) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
