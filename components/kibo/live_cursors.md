# Live cursors

The pointers of other people who work on the same page.

```sh
cargo incular add kibo/live_cursors
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{
    kibo::live_cursors::{LiveCursors, Presence},
    theme::{Theme, hex},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Where they are at `turn`. Yours comes from the network.
fn people(turn: u8) -> Vec<Presence> {
    let place = |x: f32, y: f32| {
        let (sin, cos) = (f32::from(turn) * 0.9).sin_cos();
        Offset::new(cos.mul_add(60.0, x), sin.mul_add(40.0, y))
    };
    vec![
        Presence::new("Ada", hex(0x05_96_69), place(80.0, 70.0)),
        Presence::new("Grace", hex(0xdb_27_77), place(230.0, 120.0)).message("Here?"),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(people(0)), Signal::new(0_u8)),
        |(shown, turn), context| {
            let theme = Theme::of(context);
            let page = Container::new().width(400.0).height(230.0).decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            );
            let (moved, turn) = (shown.clone(), turn.clone());
            every(
                Duration::from_millis(900),
                Signal::new(true),
                move || {
                    turn.update(|turn| *turn = turn.wrapping_add(1));
                    moved.set(people(turn.get_untracked()));
                },
                LiveCursors::new(page, shown.clone()).glide(Duration::from_millis(800)),
            )
        },
    )
}
```

## ui/kibo/live_cursors.rs

```rust
//! The pointers of other people who work on the same page.

use super::super::{
    drawing::{drawing, readable, stroke},
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{sync::Arc, time::Duration};

/// Where one person's pointer is, and what they say.
#[derive(Clone, Debug, PartialEq)]
pub struct Presence {
    name: String,
    color: Color,
    at: Offset,
    message: Option<String>,
}

impl Presence {
    /// `at` is from the upper left corner of the page.
    #[must_use]
    pub fn new(name: impl Into<String>, color: Color, at: Offset) -> Self {
        Self {
            name: name.into(),
            color,
            at,
            message: None,
        }
    }

    /// Something they say, under their name.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let ink = readable(self.color);
        let name = Text::new(self.name.clone())
            .style(Theme::small(ink).font_weight(FontWeight::MEDIUM))
            .into();
        let message = self
            .message
            .clone()
            .map(|message| Text::new(message).style(Theme::small(ink)).into());
        let lines = std::iter::once(name).chain(message);
        let label = Container::new()
            .padding(EdgeInsets::symmetric(8.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(self.color)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Column::new(lines.collect::<Vec<Widget>>())
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start),
            );
        let arrow = drawing(Size::new(18.0, 20.0), self.color, |color, canvas, _| {
            arrow(*color, canvas);
        });
        Stack::new([
            arrow,
            Padding::new(EdgeInsets::only(14.0, 16.0, 0.0, 0.0), label).into(),
        ])
        .into()
    }
}

fn arrow(color: Color, canvas: &mut Canvas) {
    let mut arrow = Path::builder();
    arrow.move_to(Offset::new(1.0, 1.0));
    arrow.line_to(Offset::new(16.5, 7.5));
    arrow.line_to(Offset::new(9.5, 10.5));
    arrow.line_to(Offset::new(6.0, 18.0));
    arrow.close();
    let arrow = Arc::new(arrow.build());
    let fill = Paint::new().color(color);
    canvas.draw_path(arrow.clone(), &fill, FillRule::NonZero);
    canvas.draw_path(arrow, &stroke(Color::WHITE, 1.2), FillRule::NonZero);
}

/// The pointers over a page. They glide from place to place, as the network
/// tells only now and then where they are.
#[derive(Clone)]
pub struct LiveCursors {
    child: Widget,
    people: Signal<Vec<Presence>>,
    glide: Duration,
}

impl LiveCursors {
    /// `people` is yours: change it when you hear from them. Each needs a
    /// name of their own.
    #[must_use]
    pub fn new(child: impl Into<Widget>, people: Signal<Vec<Presence>>) -> Self {
        Self {
            child: child.into(),
            people,
            glide: Duration::from_millis(400),
        }
    }

    /// The time of a glide: about that between two messages.
    #[must_use]
    pub fn glide(mut self, duration: Duration) -> Self {
        self.glide = duration;
        self
    }
}

impl From<LiveCursors> for Widget {
    fn from(value: LiveCursors) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let people = value.people.get().into_iter().map(|person| {
                let shown = person.build(&theme);
                let moving = glide(person.at, person.at, value.glide, move |at| {
                    let moved = Transform::translation(at, shown.clone());
                    Align::new(Alignment::TOP_LEFT, moved).into()
                });
                let moving = IgnorePointer::new(ExcludeSemantics::new(moving));
                Positioned::fill(KeyedSubtree::new(ValueKey::new(person.name), moving)).into()
            });
            let layers = std::iter::once(value.child.clone()).chain(people);
            Stack::new(layers.collect::<Vec<Self>>())
                .clip_behavior(Clip::None)
                .into()
        })
        .into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
