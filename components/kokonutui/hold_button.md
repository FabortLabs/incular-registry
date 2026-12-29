# Hold button

A button that must be held down before it acts.

```sh
cargo incular add kokonutui/hold_button
```

- Works with incular 0.1.6
- Also adds: countdown, drawing, icon, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::hold_button::HoldButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoldButton::new("Hold to archive", || {})
        .done("Archived")
        .into()
}
```

## Examples

### Destructive

```rust
use crate::ui::kokonutui::hold_button::HoldButton;
use incular::prelude::*;

pub fn destructive() -> Widget {
    HoldButton::new("Hold to delete", || {})
        .done("Deleted")
        .destructive()
        .into()
}
```

### Disabled

```rust
use crate::ui::kokonutui::hold_button::HoldButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    HoldButton::new("Nothing to archive", || {})
        .enabled(false)
        .into()
}
```

## ui/kokonutui/hold_button.rs

```rust
//! A button that must be held down before it acts.

use super::super::{
    countdown::{countdown, pause},
    drawing::{behind, bounds},
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::{cell::Cell, rc::Rc, time::Duration};

/// For what cannot be undone. With the keyboard or assistive technology, one
/// press starts the wait and another stops it.
#[derive(Clone)]
pub struct HoldButton {
    label: String,
    done: String,
    duration: Duration,
    destructive: bool,
    enabled: bool,
    on_hold: Rc<dyn Fn()>,
}

#[derive(Clone)]
struct Local {
    /// Started by a press of a key rather than held by the pointer.
    started: Signal<bool>,
    done: Signal<bool>,
    /// Whether the press under way is the pointer's.
    by_pointer: Rc<Cell<bool>>,
}

impl HoldButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_hold: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            done: "Done".into(),
            duration: Duration::from_millis(1200),
            destructive: false,
            enabled: true,
            on_hold: Rc::new(on_hold),
        }
    }

    /// What it says for a moment afterwards.
    #[must_use]
    pub fn done(mut self, label: impl Into<String>) -> Self {
        self.done = label.into();
        self
    }

    /// How long to hold it.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.max(Duration::from_millis(1));
        self
    }

    /// For actions that delete.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn build(&self, local: &Local) -> Widget {
        let done = local.done.get();
        let label = if done { &self.done } else { &self.label };
        let (drawn, state, pressed) = (self.clone(), local.clone(), local.clone());
        Pressable::new(label.clone(), move |theme, interaction| {
            state.by_pointer.set(interaction.pressed);
            drawn.draw(&state, theme, interaction)
        })
        .enabled(self.enabled)
        .semantics(|semantics| semantics.live_region(true))
        .on_press(move || {
            if !pressed.by_pointer.take() && !pressed.done.get_untracked() {
                pressed.started.update(|started| *started = !*started);
            }
        })
        .into()
    }

    fn draw(&self, local: &Local, theme: &Theme, state: Interaction) -> Widget {
        let done = local.done.get();
        let color = if self.destructive {
            theme.destructive
        } else {
            theme.primary
        };
        if done {
            let finished = local.done.clone();
            let face = self.face(theme, color, 1.0, state, true);
            return if state.pressed {
                face
            } else {
                pause(Duration::from_millis(1500), face, move || {
                    finished.set(false);
                })
            };
        }
        if !state.pressed && !local.started.get() {
            return self.face(theme, color, 0.0, state, false);
        }
        let (value, theme) = (self.clone(), *theme);
        let (local, on_hold) = (local.clone(), self.on_hold.clone());
        countdown(
            self.duration,
            move || {
                local.started.set(false);
                local.done.set(true);
                on_hold();
            },
            move |part| value.face(&theme, color, part, state, false),
        )
    }

    /// The button when `part` of the wait is over.
    fn face(
        &self,
        theme: &Theme,
        color: Color,
        part: f32,
        state: Interaction,
        done: bool,
    ) -> Widget {
        let ink = match (done, self.destructive) {
            (true, true) => theme.destructive_foreground,
            (true, false) => theme.primary_foreground,
            (false, true) => mix(theme.foreground, theme.destructive_text(), 60),
            (false, false) => theme.foreground,
        };
        let text = Text::new(if done { &self.done } else { &self.label }.clone())
            .style(Theme::label(ink))
            .max_lines(Some(1));
        let parts: Vec<Widget> = if done {
            vec![icon(Glyph::Check, 16.0, ink), text.into()]
        } else {
            vec![text.into()]
        };
        let label = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(8.0);
        let fill = Fill {
            part,
            base: mix(theme.background, color, if state.hovered { 14 } else { 8 }),
            // Pale until it is done, so that the label can be read on it.
            color: if done {
                color
            } else {
                mix(theme.background, color, 30)
            },
            border: mix(theme.background, color, 30),
            radius: theme.radius,
        };
        let face = SizedBox::new().height(40.0).child(Padding::new(
            EdgeInsets::symmetric(16.0, 0.0),
            Center::new(label).width_factor(1.0),
        ));
        let opacity = if state.enabled { 1.0 } else { 0.5 };
        Opacity::new(opacity, behind(face, fill, draw)).into()
    }
}

#[derive(PartialEq)]
struct Fill {
    part: f32,
    base: Color,
    color: Color,
    border: Color,
    radius: f32,
}

fn draw(fill: &Fill, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let rounded = RRect::uniform(all, fill.radius);
    canvas.draw_rrect(rounded, &Paint::new().color(fill.border));
    let inner = bounds(size, 1.0);
    let inner = RRect::uniform(inner, fill.radius - 1.0);
    canvas.draw_rrect(inner, &Paint::new().color(fill.base));
    if fill.part > 0.0 {
        let filled =
            Rect::from_origin_size(Offset::ZERO, Size::new(size.width * fill.part, size.height));
        canvas.save();
        canvas.clip_rect(filled, ClipOp::Intersect, true);
        canvas.draw_rrect(rounded, &Paint::new().color(fill.color));
        canvas.restore();
    }
}

impl From<HoldButton> for Widget {
    fn from(value: HoldButton) -> Self {
        Self::with_mounted_value(
            || Local {
                started: Signal::new(false),
                done: Signal::new(false),
                by_pointer: Rc::default(),
            },
            move |local, _| value.build(local),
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
