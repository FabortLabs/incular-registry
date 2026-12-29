# Tail view

A log that keeps to its newest line until you look back.

```sh
cargo incular add diceui/tail_view
```

- Works with incular 0.1.6
- Also adds: button, input, marks, theme

## Usage

```rust
use crate::ui::{
    diceui::tail_view::{Level, LogLine, TailView},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const MESSAGES: [(Level, &str); 11] = [
    (Level::Info, "GET /api/orders 200 in 42ms"),
    (Level::Info, "GET /api/orders/1042 200 in 18ms"),
    (Level::Info, "cache hit orders:recent"),
    (Level::Info, "POST /api/checkout 201 in 131ms"),
    (
        Level::Warning,
        "slow query: select * from orders took 812ms",
    ),
    (Level::Info, "GET /api/customers 200 in 37ms"),
    (Level::Info, "worker 3 picked up job send-receipt"),
    (Level::Info, "GET /health 200 in 1ms"),
    (Level::Info, "job send-receipt finished in 240ms"),
    (
        Level::Error,
        "POST /api/refunds 500: payment provider timed out",
    ),
    (Level::Info, "retrying refund in 5s"),
];

fn line(index: usize) -> LogLine {
    let (level, text) = MESSAGES[index % MESSAGES.len()];
    let (hours, minutes, seconds) = (9 + index / 3600, index / 60 % 60, index % 60);
    LogLine::new(format!("{hours:02}:{minutes:02}:{seconds:02}"), level, text)
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let lines: Vec<_> = (0..200).map(line).collect();
            (Signal::new(lines), Signal::new(true))
        },
        |(lines, running), _| {
            let log = TailView::new("Server log", lines.clone());
            let lines = lines.clone();
            let more = move || lines.update(|lines| lines.push(line(lines.len())));
            every(Duration::from_millis(700), running.clone(), more, log)
        },
    )
}
```

## ui/diceui/tail_view.rs

```rust
//! A log that keeps to its newest line until you look back.

use super::super::{
    button::{Button, ButtonSize},
    input::Input,
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Level {
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogLine {
    pub time: String,
    pub level: Level,
    pub text: String,
}

impl LogLine {
    #[must_use]
    pub fn new(time: impl Into<String>, level: Level, text: impl Into<String>) -> Self {
        Self {
            time: time.into(),
            level,
            text: text.into(),
        }
    }

    fn matches(&self, filter: &str) -> bool {
        let level = match self.level {
            Level::Info => "info",
            Level::Warning => "warn",
            Level::Error => "error",
        };
        let line = format!("{level} {} {}", self.time, self.text).to_lowercase();
        line.contains(filter)
    }
}

/// Only the lines in view are built, so there can be many thousands of them.
/// The lines are a signal you own.
#[derive(Clone)]
pub struct TailView {
    label: String,
    lines: Signal<Vec<LogLine>>,
    height: f32,
}

struct Local {
    filter: TextEditingController,
    scroll: ScrollController,
    /// Whether it keeps to the newest line.
    follows: Rc<Cell<bool>>,
    /// How many lines there were when it stopped to follow.
    left_at: Signal<Option<usize>>,
}

impl Local {
    fn follow(&self) {
        self.follows.set(true);
        self.left_at.set(None);
        self.scroll.jump_to(self.scroll.max_offset());
    }
}

const ROW: f32 = 22.0;

impl TailView {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, lines: Signal<Vec<LogLine>>) -> Self {
        Self {
            label: label.into(),
            lines,
            height: 260.0,
        }
    }

    /// The height of the lines. Defaults to 260.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn lines(&self, lines: Rc<[(usize, LogLine)]>, local: &Rc<Local>, theme: &Theme) -> Widget {
        let look = *theme;
        let count = lines.len();
        let list = ListView::builder(count, move |index| line(&lines[index], &look))
            .item_extent(ROW)
            .padding(EdgeInsets::symmetric(0.0, 8.0))
            .controller(local.scroll.clone());
        let (watch, all) = (local.clone(), self.lines.clone());
        let list = NotificationListener::new(list).on_notification(move |event| {
            /// How far from the end still counts as being there.
            const NEAR: f32 = ROW;
            let end = watch.scroll.max_offset();
            if event.kind == ScrollNotificationType::Metrics {
                if watch.follows.get() {
                    watch.scroll.jump_to(end);
                }
                return false;
            }
            let follows = end - watch.scroll.offset() <= NEAR;
            if watch.follows.replace(follows) != follows {
                let count = all.get_untracked().len();
                watch.left_at.set((!follows).then_some(count));
            }
            false
        });
        let mut layers: Vec<Widget> = vec![Positioned::fill(list).into()];
        if let Some(left_at) = local.left_at.get() {
            let jump = local.clone();
            let label = match self.lines.get().len().saturating_sub(left_at) {
                0 => "Jump to latest".to_owned(),
                1 => "1 new line".to_owned(),
                more => format!("{more} new lines"),
            };
            let button = Button::new(label)
                .size(ButtonSize::Small)
                .leading(|color| mark(Mark::ArrowDown, 14.0, color))
                .on_press(move || jump.follow());
            let button = Align::new(Alignment::BOTTOM_CENTER, button);
            let button = Positioned::new(button).left(0.0).right(0.0).bottom(12.0);
            layers.push(button.into());
        }
        if count == 0 {
            let filter = local.filter.text();
            let empty = if filter.is_empty() {
                "No lines yet.".to_owned()
            } else {
                format!("No lines match “{filter}”.")
            };
            let empty = Text::new(empty).style(Theme::text(theme.muted_foreground));
            layers.push(Positioned::fill(Center::new(empty)).into());
        }
        let lines = SizedBox::new()
            .height(self.height)
            .child(Stack::new(layers));
        Semantics::new(lines)
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let filter = local.filter.text().trim().to_lowercase();
        let all = self.lines.get();
        let total = all.len();
        let lines: Rc<[_]> = (1..)
            .zip(all)
            .filter(|(_, line)| filter.is_empty() || line.matches(&filter))
            .collect();
        let status = if filter.is_empty() {
            format!("{total} lines")
        } else {
            format!("{} of {total}", lines.len())
        };
        let state = if local.left_at.get().is_some() {
            "Paused"
        } else {
            "Following"
        };
        let status = Text::new(format!("{status} · {state}"))
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(1));
        let changed = local.clone();
        let search = Input::new("Filter lines", local.filter.clone())
            .placeholder("Filter lines")
            .on_change(move |_| changed.follow());
        let bar = Row::new([
            Widget::from(Expanded::new(search)),
            Semantics::new(status).into(),
        ])
        .spacing(12.0);
        let bar = Padding::new(EdgeInsets::all(8.0), bar);
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([
            Widget::from(bar),
            line.into(),
            self.lines(lines, local, theme),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(all)
            .into()
    }
}

fn line((number, line): &(usize, LogLine), theme: &Theme) -> Widget {
    let color = match line.level {
        Level::Info => theme.foreground,
        Level::Warning => theme
            .foreground
            .lerp_unclamped(Color::rgba(217, 119, 6, 255), 0.8),
        Level::Error => theme.destructive_text(),
    };
    let text = |text: &str, color| {
        Text::new(text)
            .style(Theme::mono(Theme::small(color)))
            .max_lines(Some(1))
    };
    let number = text(&number.to_string(), theme.muted_foreground).align(TextAlign::End);
    let level = match line.level {
        Level::Info => "info ",
        Level::Warning => "warn ",
        Level::Error => "error",
    };
    let words = text(&format!("{level} {}", line.text), color).overflow(TextOverflow::Ellipsis);
    let row = Row::new([
        Widget::from(SizedBox::new().width(44.0).child(number)),
        text(&line.time, theme.muted_foreground).into(),
        Expanded::new(words).into(),
    ])
    .spacing(12.0);
    Container::new()
        .height(ROW)
        .padding(EdgeInsets::only(8.0, 0.0, 12.0, 0.0))
        .child(row)
        .into()
}

impl From<TailView> for Widget {
    fn from(value: TailView) -> Self {
        Self::with_mounted_value(
            || {
                Rc::new(Local {
                    filter: TextEditingController::new(),
                    scroll: ScrollController::new(),
                    follows: Rc::new(Cell::new(true)),
                    left_at: Signal::new(None),
                })
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
