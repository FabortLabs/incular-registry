# Status button

A button that shows that its work goes on, and then that it is done.

```sh
cargo incular add ncdai/status_button
```

- Works with incular 0.1.6
- Also adds: icon, motion, pressable, spinner, theme

## Usage

```rust
use crate::ui::{
    ncdai::status_button::{StatusButton, Work},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(Work::Idle), Signal::new(false)),
        |(work, running), _| {
            let (start, run) = (work.clone(), running.clone());
            let button = StatusButton::new("Save changes", work.clone(), move || {
                start.set(Work::Busy);
                run.set(true);
            });
            // Stands in for real work.
            let (work, run) = (work.clone(), running.clone());
            let next = move || {
                let done = work.get_untracked() == Work::Busy;
                work.set(if done { Work::Done } else { Work::Idle });
                run.set(done);
            };
            timer::every(
                Duration::from_millis(1500),
                running.clone(),
                next,
                button.done("Saved"),
            )
        },
    )
}

/// Done
pub fn done() -> Widget {
    StatusButton::new("Save changes", Signal::new(Work::Done), || {})
        .done("Saved")
        .into()
}
```

## Examples

### Busy

```rust
use crate::ui::ncdai::status_button::{StatusButton, Work};
use incular::prelude::*;

pub fn busy() -> Widget {
    StatusButton::new("Save changes", Signal::new(Work::Busy), || {}).into()
}
```

### Done

```rust
use crate::ui::ncdai::status_button::{StatusButton, Work};
use incular::prelude::*;

pub fn done() -> Widget {
    StatusButton::new("Save changes", Signal::new(Work::Done), || {})
        .done("Saved")
        .into()
}
```

## ui/ncdai/status_button.rs

```rust
//! A button that shows that its work goes on, and then that it is done.

use super::super::{
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    spinner::Spinner,
    theme::{Theme, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Work {
    #[default]
    Idle,
    Busy,
    Done,
}

/// `work` is yours: set it to `Busy` when the button is pressed, and to
/// `Done` and then `Idle` as the work goes on. The button stays as wide as it
/// is.
#[derive(Clone)]
pub struct StatusButton {
    label: String,
    done: String,
    work: Signal<Work>,
    on_press: Rc<dyn Fn()>,
}

impl StatusButton {
    /// `on_press` is only called while it is idle.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        work: Signal<Work>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            done: "Done".to_owned(),
            work,
            on_press: Rc::new(on_press),
        }
    }

    /// What it says once the work is done.
    #[must_use]
    pub fn done(mut self, done: impl Into<String>) -> Self {
        self.done = done.into();
        self
    }

    /// One face, which comes from below and leaves to above.
    fn face(&self, face: Work, now: Work, theme: &Theme) -> Widget {
        let ink = theme.primary_foreground;
        let text = |text: &String| Text::new(text.clone()).style(Theme::label(ink));
        let content: Widget = match face {
            Work::Idle => text(&self.label).into(),
            Work::Busy => Spinner::new("Busy").size(16.0).color(ink).into(),
            Work::Done => Row::new([icon(Glyph::Check, 16.0, ink), text(&self.done).into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0)
                .into(),
        };
        let order = |work: Work| match work {
            Work::Idle => 0,
            Work::Busy => 1,
            Work::Done => 2,
        };
        let goal = match order(face).cmp(&order(now)) {
            std::cmp::Ordering::Less => -1.0,
            std::cmp::Ordering::Equal => 0.0,
            std::cmp::Ordering::Greater => 1.0,
        };
        let content = Widget::from(Center::new(content).width_factor(1.0));
        glide(goal, goal, Duration::from_millis(250), move |at: f32| {
            let moved = Transform::translation(Offset::new(0.0, at * 10.0), content.clone());
            Opacity::new((1.0 - at.abs()).max(0.0), moved).into()
        })
    }

    fn build(&self) -> Widget {
        let (value, now) = (self.clone(), self.work.get());
        let label = match now {
            Work::Idle => self.label.clone(),
            Work::Busy => format!("{}, busy", self.label),
            Work::Done => self.done.clone(),
        };
        let on_press = self.on_press.clone();
        let button = Pressable::new(label, move |theme, state| {
            let fill = if state.hovered && now == Work::Idle {
                mix(theme.primary, theme.primary_foreground, 12)
            } else {
                theme.primary
            };
            let faces = [Work::Idle, Work::Busy, Work::Done];
            let faces = faces.map(|face| value.face(face, now, theme));
            Container::new()
                .height(36.0)
                .padding(EdgeInsets::symmetric(16.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(ExcludeSemantics::new(
                    Stack::new(faces).alignment(Alignment::CENTER),
                ))
                .into()
        })
        .on_press(move || {
            if now == Work::Idle {
                on_press();
            }
        });
        Semantics::new(button).live_region(true).into()
    }
}

impl From<StatusButton> for Widget {
    fn from(value: StatusButton) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
