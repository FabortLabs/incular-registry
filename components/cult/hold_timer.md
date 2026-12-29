# Hold timer

A timer that you start, hold and set back.

```sh
cargo incular add cult/hold_timer
```

- Works with incular 0.1.6
- Also adds: button, icon, theme, timer

## Usage

```rust
use crate::ui::cult::hold_timer::HoldTimer;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoldTimer::new("Tea", 180).into()
}
```

## ui/cult/hold_timer.rs

```rust
//! A timer that you start, hold and set back.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    theme::Theme,
    timer::every,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// Counts down to 0.
#[derive(Clone)]
pub struct HoldTimer {
    label: String,
    seconds: u32,
    on_end: Option<Rc<dyn Fn()>>,
}

#[derive(Clone)]
struct Local {
    left: Signal<u32>,
    running: Signal<bool>,
}

impl HoldTimer {
    /// `label` says what it is for.
    #[must_use]
    pub fn new(label: impl Into<String>, seconds: u32) -> Self {
        Self {
            label: label.into(),
            seconds,
            on_end: None,
        }
    }

    /// Called at 0.
    #[must_use]
    pub fn on_end(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_end = Some(Rc::new(callback));
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let (left, running) = (local.left.get(), local.running.get());
        let (color, light) = if running {
            (theme.primary_foreground, theme.primary)
        } else {
            (theme.foreground, theme.muted)
        };
        let time = Text::new(format!("{:02}:{:02}", left / 60, left % 60)).style(
            Theme::title(color)
                .font_size(20.0)
                .font_features("\"tnum\""),
        );
        let name = Text::new(self.label.clone()).style(Theme::small(color));
        let toggle = local.running.clone();
        let (word, glyph) = if running {
            ("Hold", Glyph::Pause)
        } else {
            ("Start", Glyph::Play)
        };
        let toggle = Button::icon(word, move |color| icon(glyph, 14.0, color))
            .variant(ButtonVariant::Outline)
            .enabled(left > 0)
            .on_press(move || {
                toggle.set(!running);
            });
        let (reset, seconds) = (local.clone(), self.seconds);
        let reset = Button::new("Reset")
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Outline)
            .enabled(left != seconds)
            .on_press(move || {
                reset.running.set(false);
                reset.left.set(seconds);
            });
        let row = Row::new([Widget::from(name), time.into(), toggle.into(), reset.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let row = Container::new()
            .padding(EdgeInsets::only(16.0, 8.0, 8.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .color(light)
                    .border_radius(BorderRadius::circular(999.0)),
            )
            .child(row);
        let done = if left == 0 { "Time is up" } else { "" };
        Semantics::new(row)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .value(done)
            .live_region(left == 0)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<HoldTimer> for Widget {
    fn from(value: HoldTimer) -> Self {
        let seconds = value.seconds;
        let local = move || Local {
            left: Signal::new(seconds),
            running: Signal::new(false),
        };
        Self::with_mounted_value(local, move |local, _| {
            let (own, state) = (value.clone(), local.clone());
            let shown = Builder::new(move |context| own.build(&state, &Theme::of(context)));
            let (state, on_end) = (local.clone(), value.on_end.clone());
            let tick = move || {
                let left = state.left.get_untracked().saturating_sub(1);
                state.left.set(left);
                if left == 0 {
                    state.running.set(false);
                    if let Some(on_end) = &on_end {
                        on_end();
                    }
                }
            };
            every(Duration::from_secs(1), local.running.clone(), tick, shown)
        })
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
