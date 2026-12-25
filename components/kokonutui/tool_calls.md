# Tool calls

The tools that an assistant used for an answer, folded into one line.

```sh
cargo incular add kokonutui/tool_calls
```

- Works with incular 0.1.6
- Also adds: code_block, icon, marks, pressable, spinner, theme

## Usage

```rust
use crate::ui::kokonutui::tool_calls::{ToolCall, ToolCalls};
use incular::prelude::*;

pub fn preview() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"harbour opening hours\"", "3 pages"),
        ToolCall::new(
            "Read",
            "harbour.example/visit",
            "Open from 9 to 17, closed on Mondays.",
        ),
        ToolCall::new("Calendar", "next Tuesday", "Free from 14 to 16."),
    ])
    .into()
}
```

## Examples

### While it runs

```rust
use crate::ui::kokonutui::tool_calls::{CallState, ToolCall, ToolCalls};
use incular::prelude::*;

pub fn running() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"ferry times\"", "5 pages"),
        ToolCall::new("Read", "ferry.example", "").state(CallState::Running),
    ])
    .into()
}
```

### One failed

```rust
use crate::ui::kokonutui::tool_calls::{CallState, ToolCall, ToolCalls};
use incular::prelude::*;

pub fn failed() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"tides\"", "2 pages"),
        ToolCall::new("Read", "tides.example", "It took longer than 30 seconds.")
            .state(CallState::Failed),
    ])
    .into()
}
```

## ui/kokonutui/tool_calls.rs

```rust
//! The tools that an assistant used for an answer, folded into one line.

use super::super::{
    code_block::code_style,
    icon::{Glyph, icon},
    marks::{Mark, mark},
    pressable::Pressable,
    spinner::Spinner,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// How far a call is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CallState {
    Running,
    #[default]
    Done,
    Failed,
}

#[derive(Clone, Debug)]
pub struct ToolCall {
    name: String,
    about: String,
    result: String,
    state: CallState,
}

impl ToolCall {
    /// `about` says what it was used on, and `result` is what came back.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        about: impl Into<String>,
        result: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            result: result.into(),
            state: CallState::Done,
        }
    }

    #[must_use]
    pub const fn state(mut self, state: CallState) -> Self {
        self.state = state;
        self
    }
}

#[derive(Clone, Debug)]
pub struct ToolCalls {
    calls: Rc<[ToolCall]>,
}

struct Local {
    all: Signal<bool>,
    one: Signal<Option<usize>>,
}

impl ToolCalls {
    #[must_use]
    pub fn new(calls: impl IntoIterator<Item = ToolCall>) -> Self {
        Self {
            calls: calls.into_iter().collect(),
        }
    }

    fn sign(state: CallState, theme: &Theme) -> Widget {
        match state {
            CallState::Running => Spinner::new("Running").size(14.0).into(),
            CallState::Done => mark(Mark::Done, 15.0, hex(0x0022_c55e)),
            CallState::Failed => mark(Mark::Failed, 15.0, theme.destructive),
        }
    }

    fn summary(&self) -> String {
        let count = |state| self.calls.iter().filter(|call| call.state == state).count();
        let (running, failed) = (count(CallState::Running), count(CallState::Failed));
        let now = self
            .calls
            .iter()
            .find(|call| call.state == CallState::Running);
        if let Some(now) = now {
            let done = self.calls.len() - running;
            return format!(
                "{} {} · {done} of {}",
                now.name,
                now.about,
                self.calls.len()
            );
        }
        let used = match self.calls.len() {
            1 => "Used 1 tool".to_owned(),
            count => format!("Used {count} tools"),
        };
        match failed {
            0 => used,
            failed => format!("{used}, {failed} failed"),
        }
    }

    /// A line that opens what is below it.
    fn opener(
        label: String,
        said: Option<String>,
        open: bool,
        look: impl Fn(&Theme) -> Vec<Widget> + 'static,
        press: impl Fn() + 'static,
    ) -> Widget {
        Pressable::new(label, move |theme, state| {
            let glyph = if open {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            };
            let sign = icon(glyph, 14.0, theme.muted_foreground);
            let line = Row::new(look(theme).into_iter().chain([sign]))
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            let light = if state.hovered { 1.0 } else { 0.85 };
            Padding::new(EdgeInsets::symmetric(4.0, 5.0), Opacity::new(light, line)).into()
        })
        .radius(6.0)
        .semantics(move |semantics| {
            let semantics = semantics.expanded(open);
            match &said {
                Some(said) => semantics.description(said.clone()),
                None => semantics,
            }
        })
        .on_press(press)
        .into()
    }

    fn call(&self, index: usize, local: &Local, theme: &Theme) -> Widget {
        let call = self.calls[index].clone();
        let open = local.one.get() == Some(index);
        let result = open.then(|| {
            let result = Text::new(call.result.clone()).style(code_style(theme.foreground));
            let result = Container::new()
                .padding(EdgeInsets::all(10.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(result);
            Widget::from(Padding::new(EdgeInsets::only(26.0, 2.0, 0.0, 6.0), result))
        });
        let choose = local.one.clone();
        let (name, about) = (call.name.clone(), call.about.clone());
        let look = move |theme: &Theme| {
            let text = |text: &str, style| Widget::from(Text::new(text).style(style));
            vec![
                Self::sign(call.state, theme),
                text(&call.name, Theme::label(theme.foreground)),
                text(&call.about, Theme::text(theme.muted_foreground)),
            ]
        };
        let press = move || {
            choose.set((!open).then_some(index));
        };
        let line = Self::opener(name, Some(about), open, look, press);
        Column::new(std::iter::once(line).chain(result))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let open = local.all.get();
        let summary = self.summary();
        let words = summary.clone();
        let running = self
            .calls
            .iter()
            .any(|call| call.state == CallState::Running);
        let failed = self
            .calls
            .iter()
            .any(|call| call.state == CallState::Failed);
        let state = if running {
            CallState::Running
        } else if failed {
            CallState::Failed
        } else {
            CallState::Done
        };
        let look = move |theme: &Theme| {
            let words = Text::new(words.clone()).style(Theme::text(theme.foreground));
            vec![Self::sign(state, theme), words.into()]
        };
        let all = local.all.clone();
        let head = Self::opener(summary, None, open, look, move || {
            all.set(!open);
        });
        let calls = open.then(|| {
            let calls = (0..self.calls.len()).map(|index| self.call(index, local, theme));
            let calls = Column::new(calls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start);
            let edge = Border {
                left: BorderSide::solid(theme.border, 1.0),
                ..Border::default()
            };
            Container::new()
                .margin(EdgeInsets::only(11.0, 2.0, 0.0, 0.0))
                .padding(EdgeInsets::only(10.0, 0.0, 0.0, 0.0))
                .decoration(BoxDecoration::new().border(edge))
                .child(calls)
                .into()
        });
        let all = Column::new(std::iter::once(head).chain(calls))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        AnimatedSize::new(Duration::from_millis(200), all)
            .alignment(Alignment::TOP_LEFT)
            .into()
    }
}

impl From<ToolCalls> for Widget {
    fn from(value: ToolCalls) -> Self {
        let local = || Local {
            all: Signal::new(false),
            one: Signal::new(None),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
