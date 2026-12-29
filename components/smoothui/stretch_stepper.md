# Stretch stepper

A number whose pill can be pulled to a side: the further, the faster it counts.

```sh
cargo incular add smoothui/stretch_stepper
```

- Works with incular 0.1.6
- Also adds: drawing, icon, motion, pressable, theme, timer

## Usage

```rust
use crate::ui::smoothui::stretch_stepper::StretchStepper;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(24),
        |value, _| StretchStepper::new("Guests", value.clone(), 0..=500).into(),
    )
}
```

## Examples

### At its end

It cannot go below its lowest number.

```rust
use crate::ui::smoothui::stretch_stepper::StretchStepper;
use incular::prelude::*;

pub fn end() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |value, _| StretchStepper::new("Copies", value.clone(), 1..=20).into(),
    )
}
```

## ui/smoothui/stretch_stepper.rs

```rust
//! A number whose pill can be pulled to a side: the further, the faster it
//! counts.

use super::super::{
    drawing::fade,
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
    timer,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{ops::RangeInclusive, time::Duration};

/// Pull it, press its ends, or use the arrow keys.
#[derive(Clone)]
pub struct StretchStepper {
    label: String,
    value: Signal<i64>,
    range: RangeInclusive<i64>,
}

const WIDTH: f32 = 184.0;
const HEIGHT: f32 = 56.0;
/// How far it can be pulled.
const PULL: f32 = 70.0;

#[derive(Clone)]
struct Local {
    pull: Signal<f32>,
    held: Signal<bool>,
    /// What the pull has gathered of the next step.
    part: Signal<f32>,
    focus: FocusNode,
}

impl StretchStepper {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<i64>, range: RangeInclusive<i64>) -> Self {
        Self {
            label: label.into(),
            value,
            range,
        }
    }

    fn step(&self, by: i64) {
        let to = self.value.get_untracked().saturating_add(by);
        let to = to.max(*self.range.start()).min(*self.range.end());
        self.value.set(to);
    }

    /// The tick of the clock while it is pulled.
    fn count(&self, local: &Local) {
        let pull = local.pull.get_untracked() / PULL;
        // From two steps in a second up to more than twenty.
        let speed = pull.abs().mul_add(pull.abs() * 1.1, 0.08);
        let gathered = local.part.get_untracked() + speed;
        if pull.abs() > 0.08 && gathered >= 1.0 {
            self.step(if pull > 0.0 { 1 } else { -1 });
            local.part.set(0.0);
        } else {
            local.part.set(gathered);
        }
    }

    fn pill(&self, pull: f32, theme: &Theme) -> Widget {
        let value = self.value.get_untracked();
        let share = (pull / PULL).clamp(-1.0, 1.0);
        let wide = share.abs().mul_add(34.0, WIDTH);
        let high = share.abs().mul_add(-10.0, HEIGHT);
        let end = |glyph, on: f32, open: bool| {
            let color = if open {
                mix(theme.muted_foreground, theme.foreground, percent(on))
            } else {
                fade(theme.muted_foreground, 0.35)
            };
            SizedBox::new()
                .width(48.0)
                .child(Center::new(icon(glyph, 18.0, color)))
        };
        let number = Text::new(value.to_string())
            .style(Theme::title(theme.foreground).font_size(24.0))
            .align(TextAlign::Center);
        let number = Transform::translation(Offset::new(share * 8.0, 0.0), number);
        let row = Row::new([
            Widget::from(end(Glyph::Minus, -share, value > *self.range.start())),
            Expanded::new(number).into(),
            end(Glyph::Plus, share, value < *self.range.end()).into(),
        ]);
        let pill = Container::new().width(wide).height(high).decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(high / 2.0)),
        );
        let pill = Transform::translation(Offset::new(share * 17.0, 0.0), pill.child(row));
        SizedBox::new()
            .width(WIDTH + 70.0)
            .height(HEIGHT)
            .child(Center::new(pill))
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let value = self.value.get();
        let held = local.held.get();
        let pull = local.pull.get();
        let time = Duration::from_millis(if held { 0 } else { 260 });
        let (own, colors) = (self.clone(), *theme);
        let pill = glide(pull, pull, time, move |pull| own.pill(pull, &colors));
        let (own, down) = (self.clone(), local.clone());
        let (moved, end, cancel) = (local.clone(), local.clone(), local.clone());
        let let_go = |local: &Local| {
            local.held.set(false);
            local.pull.set(0.0);
            local.part.set(0.0);
        };
        let pill = GestureDetector::new(ExcludeSemantics::new(pill))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_tap_up(move |event| {
                down.focus.request_focus();
                let left = event.local_position.x < f32::midpoint(WIDTH, 70.0);
                own.step(if left { -1 } else { 1 });
            })
            .on_horizontal_drag_update(move |event| {
                moved.focus.request_focus();
                moved.held.set(true);
                moved.pull.update(|pull| {
                    *pull = (*pull + event.delta.x).clamp(-PULL, PULL);
                });
            })
            .on_horizontal_drag_end(move |_| let_go(&end))
            .on_horizontal_drag_cancel(move || let_go(&cancel));
        let pill = Widget::from(pill);
        let (own, keys) = (self.clone(), self.clone());
        let ticks = local.clone();
        let pill = Pressable::new(self.label.clone(), move |_, _| pill.clone())
            .radius(HEIGHT / 2.0)
            .focus_node(local.focus.clone())
            .semantics(move |semantics| {
                semantics
                    .role(SemanticRole::Slider)
                    .value(value.to_string())
            })
            .on_key(move |event| {
                let by = match event.code {
                    Code::ArrowUp | Code::ArrowRight => 1,
                    Code::ArrowDown | Code::ArrowLeft => -1,
                    Code::PageUp => 10,
                    Code::PageDown => -10,
                    _ => return false,
                };
                keys.step(by);
                true
            });
        timer::every(
            Duration::from_millis(45),
            local.held.clone(),
            move || own.count(&ticks),
            pill,
        )
    }
}

/// A share as whole percent.
fn percent(share: f32) -> u8 {
    let percent = share.clamp(0.0, 1.0) * 100.0;
    (0..=100)
        .rev()
        .find(|step| f32::from(*step) <= percent)
        .unwrap_or(0)
}

impl From<StretchStepper> for Widget {
    fn from(value: StretchStepper) -> Self {
        let local = || Local {
            pull: Signal::new(0.0),
            held: Signal::new(false),
            part: Signal::new(0.0),
            focus: FocusNode::new(),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
