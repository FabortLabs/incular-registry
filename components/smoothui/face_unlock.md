# Face unlock

Something private, which a look at the camera shows.

```sh
cargo incular add smoothui/face_unlock
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::face_unlock::{FaceUnlock, Lock},
    theme::Theme, timer,
};
use incular::prelude::*;
use std::time::Duration;

fn unlock(first: Lock) -> Widget {
    Widget::with_mounted_value(
        move || (Signal::new(first), Signal::new(false)),
        |(lock, looking), context| {
            let theme = Theme::of(context);
            let line = |text: &str, style| Text::new(text.to_owned()).style(style);
            let codes = Column::new([
                line("Recovery codes", Theme::label(theme.foreground)),
                line("4F7K-22MD   9QXA-71LC", Theme::text(theme.muted_foreground)),
                line("B0RT-58WE   K3ZN-06HU", Theme::text(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(8.0);
            let codes = Container::new()
                .width(300.0)
                .height(150.0)
                .color(theme.muted)
                .child(codes);
            let look = looking.clone();
            let private = FaceUnlock::new("Show the recovery codes", codes, lock.clone(), {
                move || {
                    look.set(true);
                }
            });
            let shut = lock.clone();
            let again = Button::new("Lock")
                .variant(ButtonVariant::Outline)
                .enabled(lock.get() == Lock::Open)
                .on_press(move || {
                    shut.set(Lock::Locked);
                });
            let all = Column::new([Widget::from(private), again.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(14.0);
            // The camera's answer takes a while.
            let (open, stop) = (lock.clone(), looking.clone());
            let wait = Duration::from_millis(2000);
            timer::every(
                wait,
                looking.clone(),
                move || {
                    stop.set(false);
                    open.set(Lock::Open);
                },
                all,
            )
        },
    )
}

pub fn preview() -> Widget {
    unlock(Lock::Locked)
}
```

## Examples

### A face that is not known

The next press tries again.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::face_unlock::{FaceUnlock, Lock},
    theme::Theme, timer,
};
use incular::prelude::*;
use std::time::Duration;

fn unlock(first: Lock) -> Widget {
    Widget::with_mounted_value(
        move || (Signal::new(first), Signal::new(false)),
        |(lock, looking), context| {
            let theme = Theme::of(context);
            let line = |text: &str, style| Text::new(text.to_owned()).style(style);
            let codes = Column::new([
                line("Recovery codes", Theme::label(theme.foreground)),
                line("4F7K-22MD   9QXA-71LC", Theme::text(theme.muted_foreground)),
                line("B0RT-58WE   K3ZN-06HU", Theme::text(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(8.0);
            let codes = Container::new()
                .width(300.0)
                .height(150.0)
                .color(theme.muted)
                .child(codes);
            let look = looking.clone();
            let private = FaceUnlock::new("Show the recovery codes", codes, lock.clone(), {
                move || {
                    look.set(true);
                }
            });
            let shut = lock.clone();
            let again = Button::new("Lock")
                .variant(ButtonVariant::Outline)
                .enabled(lock.get() == Lock::Open)
                .on_press(move || {
                    shut.set(Lock::Locked);
                });
            let all = Column::new([Widget::from(private), again.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(14.0);
            // The camera's answer takes a while.
            let (open, stop) = (lock.clone(), looking.clone());
            let wait = Duration::from_millis(2000);
            timer::every(
                wait,
                looking.clone(),
                move || {
                    stop.set(false);
                    open.set(Lock::Open);
                },
                all,
            )
        },
    )
}

pub fn failed() -> Widget {
    unlock(Lock::Failed)
}
```

## ui/smoothui/face_unlock.rs

```rust
//! Something private, which a look at the camera shows.

use super::super::{
    drawing::{drawing, stroke},
    motion::{Looping, glide},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, ImageFiltered},
};
use std::{f32::consts::TAU, rc::Rc, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Lock {
    #[default]
    Locked,
    Looking,
    /// The face was not known: a press tries again.
    Failed,
    Open,
}

/// `on_look` is called for each try: set the state when the answer is there.
/// Anything that asks a camera belongs into it.
#[derive(Clone)]
pub struct FaceUnlock {
    label: String,
    private: Widget,
    lock: Signal<Lock>,
    on_look: Rc<dyn Fn()>,
}

impl FaceUnlock {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        private: impl Into<Widget>,
        lock: Signal<Lock>,
        on_look: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            private: private.into(),
            lock,
            on_look: Rc::new(on_look),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let lock = self.lock.get();
        let private = self.private.clone();
        let hidden = if lock == Lock::Open { 0.0 } else { 1.0 };
        let private = glide(hidden, hidden, Duration::from_millis(500), move |hidden| {
            if hidden <= 0.01 {
                private.clone()
            } else {
                ImageFiltered::blur(hidden * 14.0, private.clone()).into()
            }
        });
        let shut = lock != Lock::Open;
        let private = ExcludeSemantics::new(IgnorePointer::new(private).ignoring(shut));
        let private = private.excluding(shut);
        let corners = BorderRadius::circular(theme.radius + 4.0);
        let private = ClipRRect::new(corners, private);
        if !shut {
            return private.into();
        }
        let (said, color) = match lock {
            Lock::Failed => ("Not known. Try again", theme.destructive),
            Lock::Looking => ("Looking for a face", theme.foreground),
            Lock::Locked | Lock::Open => ("Press to unlock", theme.foreground),
        };
        let face = Looping::new(Duration::from_millis(1800), move |phase| {
            let face = Face {
                color,
                turn: phase,
                looking: lock == Lock::Looking,
                sad: lock == Lock::Failed,
            };
            drawing(Size::new(56.0, 56.0), face, draw)
        });
        let face = face.still(0.0).paused(lock != Lock::Looking);
        let words = Text::new(said).style(Theme::label(color));
        let words = Column::new([Widget::from(face), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        let words = Widget::from(Center::new(words));
        let (state, look) = (self.lock.clone(), self.on_look.clone());
        let press = Pressable::new(self.label.clone(), move |_, _| words.clone())
            .radius(theme.radius + 4.0)
            .semantics(move |semantics| {
                semantics
                    .value(said)
                    .busy(lock == Lock::Looking)
                    .live_region(true)
            })
            .on_press(move || {
                if state.get_untracked() != Lock::Looking {
                    state.set(Lock::Looking);
                    look();
                }
            });
        Stack::new([Widget::from(private), Positioned::fill(press).into()]).into()
    }
}

#[derive(PartialEq)]
struct Face {
    color: Color,
    turn: f32,
    looking: bool,
    sad: bool,
}

fn draw(face: &Face, canvas: &mut Canvas, size: Size) {
    let place = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
    let line = stroke(face.color, 3.0);
    let mut path = Path::builder();
    // The corners of a frame, which turn into a ring while it looks.
    if face.looking {
        let ring = Rect::from_origin_size(
            place(0.03, 0.03),
            Size::new(size.width * 0.94, size.height * 0.94),
        );
        for part in 0..3_u8 {
            let start = (f32::from(part) / 3.0 + face.turn) * TAU;
            path.arc_to(ring, start, TAU / 5.0, true);
        }
    } else {
        for (x, y) in [(0.03, 0.03), (0.97, 0.03), (0.97, 0.97), (0.03, 0.97)] {
            let inner = |at: f32, by: f32| if at < 0.5 { at + by } else { at - by };
            path.move_to(place(x, inner(y, 0.26)));
            path.line_to(place(x, inner(y, 0.12)));
            path.quadratic_to(place(x, y), place(inner(x, 0.12), y));
            path.line_to(place(inner(x, 0.26), y));
        }
    }
    let look = if face.looking {
        (face.turn * TAU).sin() * 0.05
    } else {
        0.0
    };
    for x in [0.35, 0.65] {
        path.move_to(place(x + look, 0.36));
        path.line_to(place(x + look, 0.46));
    }
    path.move_to(place(0.51 + look, 0.36));
    path.line_to(place(0.51 + look, 0.56));
    path.line_to(place(0.46 + look, 0.56));
    let bend = if face.sad { 0.62 } else { 0.8 };
    path.move_to(place(0.34, 0.7));
    path.quadratic_to(place(0.5, bend), place(0.66, 0.7));
    canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
}

impl From<FaceUnlock> for Widget {
    fn from(value: FaceUnlock) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
