# Undo button

A button that leaves a few seconds to take the action back.

```sh
cargo incular add kokonutui/undo_button
```

- Works with incular 0.1.6
- Also adds: button, countdown, drawing, icon

## Usage

```rust
use crate::ui::kokonutui::undo_button::UndoButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    UndoButton::new("Archive", || {}).done("Archived").into()
}
```

## ui/kokonutui/undo_button.rs

```rust
//! A button that leaves a few seconds to take the action back.

use super::super::{
    button::{Button, ButtonVariant},
    countdown::{countdown, pause},
    drawing::{center, drawing, square, stroke},
    icon::{Glyph, icon},
};
use incular::prelude::*;
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Nothing happens until the time is up: then `on_commit` runs, unless the
/// user pressed Undo.
#[derive(Clone)]
pub struct UndoButton {
    label: String,
    done: String,
    duration: Duration,
    variant: ButtonVariant,
    on_commit: Rc<dyn Fn()>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Waiting,
    Done,
}

impl UndoButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_commit: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            done: "Done".into(),
            duration: Duration::from_secs(5),
            variant: ButtonVariant::Outline,
            on_commit: Rc::new(on_commit),
        }
    }

    /// What it says for a moment afterwards.
    #[must_use]
    pub fn done(mut self, label: impl Into<String>) -> Self {
        self.done = label.into();
        self
    }

    /// How long the user has to change their mind.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.max(Duration::from_millis(1));
        self
    }

    /// How the button looks at first.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    fn build(&self, phase: &Signal<Phase>) -> Widget {
        let set = |next| {
            let phase = phase.clone();
            move || {
                phase.set(next);
            }
        };
        match phase.get() {
            Phase::Idle => Button::new(self.label.clone())
                .variant(self.variant)
                .on_press(set(Phase::Waiting))
                .into(),
            Phase::Waiting => {
                let (finish, commit) = (set(Phase::Done), self.on_commit.clone());
                let duration = self.duration;
                Button::new("Undo")
                    .variant(ButtonVariant::Secondary)
                    .leading(move |color| {
                        let (finish, commit) = (finish.clone(), commit.clone());
                        let end = move || {
                            finish();
                            commit();
                        };
                        countdown(duration, end, move |part| ring(1.0 - part, color))
                    })
                    .on_press(set(Phase::Idle))
                    .into()
            }
            Phase::Done => {
                let done = Button::new(self.done.clone())
                    .variant(ButtonVariant::Ghost)
                    .enabled(false)
                    .leading(|color| icon(Glyph::Check, 16.0, color));
                pause(Duration::from_millis(1500), done, set(Phase::Idle))
            }
        }
    }
}

/// A ring that is still `part` full.
fn ring(part: f32, color: Color) -> Widget {
    drawing(
        Size::new(16.0, 16.0),
        (part, color),
        |(part, color), canvas, size| {
            let paint = stroke(*color, 2.0);
            let area = square(center(size), 7.0);
            canvas.draw_arc(area, -TAU / 4.0, -TAU * part, false, &paint);
        },
    )
}

impl From<UndoButton> for Widget {
    fn from(value: UndoButton) -> Self {
        Self::with_mounted_value(
            || Signal::new(Phase::Idle),
            move |phase, _| value.build(phase),
        )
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
