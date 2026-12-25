# Tear button

A ticket whose stub is torn off to confirm.

```sh
cargo incular add kokonutui/tear_button
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::tear_button::TearButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |torn, _| {
            TearButton::new("Delete workspace", torn.clone(), || {})
                .done("Workspace deleted")
                .into()
        },
    )
}
```

## ui/kokonutui/tear_button.rs

```rust
//! A ticket whose stub is torn off to confirm.

use super::super::{
    drawing::{dashes, fade, filling, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

/// Pull the stub to tear it off, or press it. A stub that was not torn
/// through swings back.
#[derive(Clone)]
pub struct TearButton {
    label: String,
    description: String,
    stub: String,
    done: String,
    torn: Signal<bool>,
    on_tear: Rc<dyn Fn()>,
}

const BODY: f32 = 228.0;
const HEIGHT: f32 = 68.0;
const STUB: f32 = 72.0;
/// The angle at which the last fibre gives.
const ANGLE: f32 = 0.6;
const HOLES: f32 = 7.0;
const FIBRES: [f32; 10] = [1.6, 0.4, 2.4, 0.9, 1.8, 0.2, 2.6, 1.1, 0.5, 2.0];

impl TearButton {
    /// Set `torn` to false for a new stub.
    #[must_use]
    pub fn new(label: impl Into<String>, torn: Signal<bool>, on_tear: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            description: "Tear off the stub to confirm".to_owned(),
            stub: "Tear".to_owned(),
            done: "Done".to_owned(),
            torn,
            on_tear: Rc::new(on_tear),
        }
    }

    /// What is under the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// What the ticket says instead of its label once it is torn. Defaults to
    /// "Done".
    #[must_use]
    pub fn done(mut self, done: impl Into<String>) -> Self {
        self.done = done.into();
        self
    }

    fn tear(&self) {
        self.torn.set(true);
        (self.on_tear)();
    }

    fn body(&self, theme: &Theme, torn: f32) -> Widget {
        let gone = self.torn.get();
        let label = if gone { &self.done } else { &self.label };
        let paper = Paper {
            torn: if gone { 1.0 } else { torn },
            stub: false,
            color: theme.primary,
            holes: theme.primary_foreground,
        };
        let words = [
            Text::new(label.clone()).style(Theme::label(theme.primary_foreground)),
            Text::new(if gone {
                String::new()
            } else {
                self.description.clone()
            })
            .style(Theme::small(fade(theme.primary_foreground, 0.75))),
        ];
        let count = if gone { 1 } else { 2 };
        let words = Column::new(words.into_iter().take(count))
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let layers = [
            Widget::from(Positioned::fill(filling(paper, draw))),
            Positioned::fill(Padding::new(EdgeInsets::symmetric(18.0, 0.0), words)).into(),
        ];
        SizedBox::new()
            .width(BODY)
            .height(HEIGHT)
            .child(Stack::new(layers))
            .into()
    }

    /// The stub at an angle, held by what is not torn yet.
    fn stub(&self, held: &Signal<Option<f32>>) -> Widget {
        let pull = held.get().unwrap_or_default();
        let quick = if held.get().is_some() { 0 } else { 260 };
        let name = format!("{}: {}", self.label, self.description);
        let (word, press) = (self.stub.clone(), self.clone());
        let stub = Pressable::new(name, move |theme, _| {
            let (word, color) = (word.clone(), theme.primary);
            let ink = theme.primary_foreground;
            glide(0.0, pull, Duration::from_millis(quick), move |pull: f32| {
                let torn = given(pull);
                let word = Text::new(word.clone()).style(Theme::small(fade(ink, 0.8)));
                let paper = Paper {
                    torn,
                    stub: true,
                    color,
                    holes: ink,
                };
                let word = Center::new(ExcludeSemantics::new(word));
                let paper = SizedBox::new()
                    .width(STUB)
                    .height(HEIGHT)
                    .child(Stack::new([
                        Widget::from(Positioned::fill(filling(paper, draw))),
                        Positioned::fill(word).into(),
                    ]));
                Transform::rotation(torn * ANGLE, paper)
                    .alignment(Alignment::BOTTOM_LEFT)
                    .into()
            })
        })
        .radius(8.0)
        .on_press(move || {
            press.tear();
        });
        let (start, moved, end) = (Rc::new(Cell::new(None)), held.clone(), held.clone());
        let (from, cancel, tear) = (start.clone(), held.clone(), self.clone());
        GestureDetector::new(stub)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_start(move |event| start.set(Some(event.global_position)))
            .on_pan_update(move |event| {
                if let Some(from) = from.get() {
                    let by = event.global_position - from;
                    let pull = by.x.mul_add(0.8, by.y * 0.5) / 60.0;
                    moved.set(Some(pull.clamp(0.0, 1.0)));
                }
            })
            .on_pan_end(move |_| {
                let pull = end.get_untracked();
                end.set(None);
                if pull.is_some_and(|pull| pull >= 0.95) {
                    tear.tear();
                }
            })
            .on_pan_cancel(move || {
                cancel.set(None);
            })
            .into()
    }

    /// The stub after it was torn off.
    fn falling(&self, theme: &Theme) -> Widget {
        let (color, ink, word) = (theme.primary, theme.primary_foreground, self.stub.clone());
        glide(0.0, 1.0, Duration::from_millis(700), move |phase: f32| {
            let paper = Paper {
                torn: 1.0,
                stub: true,
                color,
                holes: ink,
            };
            let word = Text::new(word.clone()).style(Theme::small(fade(ink, 0.8)));
            let paper = SizedBox::new()
                .width(STUB)
                .height(HEIGHT)
                .child(Stack::new([
                    Widget::from(Positioned::fill(filling(paper, draw))),
                    Positioned::fill(Center::new(word)).into(),
                ]));
            let paper = Transform::rotation(phase.mul_add(0.7, ANGLE), paper)
                .alignment(Alignment::BOTTOM_LEFT);
            let at = Offset::new(phase * 60.0, phase * phase * 180.0);
            let paper = Transform::translation(at, paper);
            let paper = IgnorePointer::new(ExcludeSemantics::new(paper));
            Opacity::new(1.0 - phase, paper).into()
        })
    }

    fn build(&self, held: &Signal<Option<f32>>, theme: &Theme) -> Widget {
        let gone = self.torn.get();
        let body = self.body(theme, given(held.get().unwrap_or_default()));
        let body = if gone {
            Widget::from(Semantics::new(body).live_region(true))
        } else {
            ExcludeSemantics::new(body).into()
        };
        let stub = if gone {
            KeyedSubtree::new(ValueKey::new("falling"), self.falling(theme))
        } else {
            KeyedSubtree::new(ValueKey::new("held"), self.stub(held))
        };
        let layers = [body, Positioned::new(stub).left(BODY).top(0.0).into()];
        SizedBox::new()
            .width(BODY + STUB)
            .height(HEIGHT)
            .child(Stack::new(layers).clip_behavior(Clip::None))
            .into()
    }
}

/// How far the paper is torn for a pull: it holds at each hole of the
/// perforation, and then slips on to the next.
fn given(pull: f32) -> f32 {
    let holes = pull.clamp(0.0, 1.0) * HOLES;
    let part = holes.fract();
    let slip = if part < 0.55 {
        part * 0.5
    } else {
        ((part - 0.55) / 0.45).mul_add(0.725, 0.275)
    };
    (holes.floor() + slip) / HOLES
}

#[derive(PartialEq)]
struct Paper {
    /// How much of the edge, from the top, is torn.
    torn: f32,
    stub: bool,
    color: Color,
    holes: Color,
}

fn draw(paper: &Paper, canvas: &mut Canvas, size: Size) {
    const ROUND: f32 = 10.0;
    const NOTCH: f32 = 6.0;
    let mut path = Path::builder();
    // The stub is the ticket seen from the other side.
    let place = |x: f32, y: f32| Offset::new(if paper.stub { size.width - x } else { x }, y);
    path.move_to(place(ROUND, 0.0));
    path.line_to(place(size.width - NOTCH, 0.0));
    path.quadratic_to(place(size.width - NOTCH, NOTCH), place(size.width, NOTCH));
    let holes = 2.0_f32.mul_add(-NOTCH, size.height);
    let rough = (0..FIBRES.len() * 2).map(|index| (position(index) + 1.0) / 20.0);
    for (at, fibre) in rough.zip(FIBRES.iter().cycle()) {
        if at <= paper.torn {
            path.line_to(place(size.width - fibre, at.mul_add(holes, NOTCH)));
        }
    }
    path.line_to(place(size.width, paper.torn.mul_add(holes, NOTCH)));
    path.line_to(place(size.width, size.height - NOTCH));
    path.quadratic_to(
        place(size.width - NOTCH, size.height - NOTCH),
        place(size.width - NOTCH, size.height),
    );
    path.line_to(place(ROUND, size.height));
    path.quadratic_to(place(0.0, size.height), place(0.0, size.height - ROUND));
    path.line_to(place(0.0, ROUND));
    path.quadratic_to(place(0.0, 0.0), place(ROUND, 0.0));
    path.close();
    let fill = Paint::new().color(paper.color);
    canvas.draw_path(Arc::new(path.build()), &fill, FillRule::NonZero);
    // The holes that are left, on one side of the edge only.
    if !paper.stub {
        let x = size.width - 1.0;
        let from = Offset::new(x, paper.torn.mul_add(holes, NOTCH) + 4.0);
        let to = Offset::new(x, size.height - NOTCH - 4.0);
        if to.y > from.y {
            let hole = stroke(fade(paper.holes, 0.45), 1.5);
            for [from, to] in dashes(&[from, to], 3.0, 5.0) {
                canvas.draw_line(from, to, &hole);
            }
        }
    }
}

impl From<TearButton> for Widget {
    fn from(value: TearButton) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |held, context| value.build(held, &Theme::of(context)),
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
