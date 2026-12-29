# Log stream

Lines of a log. It stays at the newest line until the reader scrolls up.

```sh
cargo incular add astryx/log_stream
```

- Works with incular 0.1.6
- Also adds: button, icon, scroll_area, theme

## Usage

```rust
use crate::ui::{
    astryx::log_stream::{LogEntry, LogLevel, LogStream},
    button::{Button, ButtonSize, ButtonVariant},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let entries = Signal::new(vec![
        LogEntry::new("14:02:11", LogLevel::Info, "Listening on port 8080").source("api"),
        LogEntry::new("14:02:12", LogLevel::Debug, "Opened 4 connections").source("db"),
        LogEntry::new("14:02:15", LogLevel::Info, "GET /orders 200 in 18 ms").source("api"),
        LogEntry::new("14:02:19", LogLevel::Warning, "Query took 1.2 s").source("db"),
        LogEntry::new("14:02:21", LogLevel::Error, "POST /orders 500").source("api"),
        LogEntry::new("14:02:22", LogLevel::Info, "Trying again in 2 s").source("api"),
        LogEntry::new("14:02:24", LogLevel::Info, "POST /orders 201 in 40 ms").source("api"),
    ]);
    let log = LogStream::new("Server log", entries.clone()).height(160.0);
    let add = Button::new("Send a request")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .on_press(move || {
            let entry = LogEntry::new("14:02:30", LogLevel::Info, "GET /orders 200 in 9 ms");
            entries.update(|entries| entries.push(entry.source("api")));
        });
    SizedBox::new()
        .width(460.0)
        .child(
            Column::new([Widget::from(log), add.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0),
        )
        .into()
}
```

## ui/astryx/log_stream.rs

```rust
//! Lines of a log. It stays at the newest line until the reader scrolls up.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    scroll_area::ScrollArea,
    theme::{Theme, mix},
};
use incular::{
    config::StackFit,
    prelude::*,
    scroll::ScrollNotificationType,
    widgets::{NotificationListener, ScrollNotification},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LogLevel {
    Debug,
    #[default]
    Info,
    Warning,
    Error,
}

impl LogLevel {
    const fn name(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warning => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogEntry {
    time: String,
    level: LogLevel,
    message: String,
    source: Option<String>,
}

impl LogEntry {
    /// `time` is shown as you write it.
    #[must_use]
    pub fn new(time: impl Into<String>, level: LogLevel, message: impl Into<String>) -> Self {
        Self {
            time: time.into(),
            level,
            message: message.into(),
            source: None,
        }
    }

    /// The part of the system that wrote it.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text =
            |text: &str, color: Color| Text::new(text).style(Theme::mono(Theme::small(color)));
        let color = match self.level {
            LogLevel::Error => theme.destructive_text(),
            LogLevel::Debug => theme.muted_foreground,
            LogLevel::Info | LogLevel::Warning => theme.foreground,
        };
        let level = match self.level {
            LogLevel::Error | LogLevel::Warning => color,
            LogLevel::Info | LogLevel::Debug => theme.muted_foreground,
        };
        let mut parts = vec![
            Widget::from(text(&self.time, theme.muted_foreground)),
            SizedBox::new()
                .width(40.0)
                .child(text(self.level.name(), level))
                .into(),
        ];
        parts.extend(
            self.source
                .as_ref()
                .map(|source| text(source, theme.muted_foreground).into()),
        );
        parts.push(Expanded::new(text(&self.message, color)).into());
        let fill = match self.level {
            LogLevel::Error => mix(theme.card, theme.destructive, 10),
            LogLevel::Warning => theme.muted,
            LogLevel::Info | LogLevel::Debug => Color::TRANSPARENT,
        };
        let row = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 3.0))
            .color(fill)
            .child(
                Row::new(parts)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(12.0),
            );
        Semantics::new(row)
            .role(SemanticRole::ListItem)
            .container(true)
            .into()
    }
}

/// The entries are a signal you own, oldest first.
#[derive(Clone)]
pub struct LogStream {
    label: String,
    entries: Signal<Vec<LogEntry>>,
    height: f32,
}

struct Local {
    scroll: ScrollController,
    /// Whether the newest line stays in view.
    following: Signal<bool>,
}

impl LogStream {
    /// How far from the end still counts as the end.
    const NEAR: f32 = 24.0;

    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, entries: Signal<Vec<LogEntry>>) -> Self {
        Self {
            label: label.into(),
            entries,
            height: 240.0,
        }
    }

    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let entries = self.entries.get();
        let list = Column::new(entries.iter().map(|entry| entry.build(theme)))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Semantics::new(Padding::new(EdgeInsets::symmetric(0.0, 8.0), list))
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let (scroll, following) = (local.scroll.clone(), local.following.clone());
        let area = NotificationListener::new(ScrollArea::new(list).controller(scroll.clone()))
            .on_notification(move |event| {
                follow(&scroll, &following, &event);
                false
            });
        let mut layers = vec![Widget::from(area)];
        if !local.following.get() {
            let (scroll, following) = (local.scroll.clone(), local.following.clone());
            let latest = Button::new("Jump to latest")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .leading(|color| icon(Glyph::ChevronDown, 14.0, color))
                .on_press(move || {
                    following.set(true);
                    scroll.jump_to(scroll.max_offset());
                });
            layers.push(
                Positioned::new(Align::new(Alignment::BOTTOM_CENTER, latest).height_factor(1.0))
                    .left(0.0)
                    .right(0.0)
                    .bottom(8.0)
                    .into(),
            );
        }
        Container::new()
            .height(self.height)
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ClipRRect::new(
                theme.radius,
                ColoredBox::new(theme.card, Stack::new(layers).fit(StackFit::Expand)),
            ))
            .into()
    }
}

/// New lines scroll into view; scrolling up stops that, and scrolling back
/// down starts it again.
fn follow(scroll: &ScrollController, following: &Signal<bool>, event: &ScrollNotification) {
    if event.kind == ScrollNotificationType::Metrics {
        if following.get_untracked() {
            scroll.jump_to(scroll.max_offset());
        }
    } else {
        let at_end = scroll.offset() >= scroll.max_offset() - LogStream::NEAR;
        if following.get_untracked() != at_end {
            following.set(at_end);
        }
    }
}

impl From<LogStream> for Widget {
    fn from(value: LogStream) -> Self {
        Self::with_mounted_value(
            || Local {
                scroll: ScrollController::new(),
                following: Signal::new(true),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
