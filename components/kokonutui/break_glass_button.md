# Break glass button

A button behind glass, for what is only pressed in an emergency.

```sh
cargo incular add kokonutui/break_glass_button
```

- Works with incular 0.1.6
- Also adds: button, drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::break_glass_button::BreakGlassButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    let button = BreakGlassButton::new(
        "Stop all deployments",
        "Everything that is on its way out is held back.",
        "Stop them",
        || {},
    );
    SizedBox::new().width(360.0).child(button).into()
}
```

## ui/kokonutui/break_glass_button.rs

```rust
//! A button behind glass, for what is only pressed in an emergency.

use super::super::{
    button::{Button, ButtonVariant},
    drawing::{fade, filling, scatter, stroke},
    letters::run,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, rc::Rc, sync::Arc, time::Duration};

/// The glass takes a few blows, then falls down.
#[derive(Clone)]
pub struct BreakGlassButton {
    title: String,
    text: String,
    label: String,
    blows: u8,
    on_press: Rc<dyn Fn()>,
}

const HEIGHT: f32 = 130.0;

impl BreakGlassButton {
    /// `label` is on the button that is behind the glass.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        label: impl Into<String>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            label: label.into(),
            blows: 3,
            on_press: Rc::new(on_press),
        }
    }

    /// How many blows break the glass. Defaults to 3.
    #[must_use]
    pub const fn blows(mut self, blows: u8) -> Self {
        self.blows = blows;
        self
    }

    fn build(&self, hit: &Signal<u8>, theme: &Theme) -> Widget {
        let blows = hit.get();
        let broken = blows >= self.blows;
        let words = Column::new([
            Text::new(self.title.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(self.text.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        let (press, renew) = (self.on_press.clone(), hit.clone());
        let button = Button::new(self.label.clone())
            .variant(ButtonVariant::Destructive)
            .on_press(move || {
                press();
                // A new pane is put in.
                renew.set(0);
            });
        let inside = Column::new([Widget::from(words), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(14.0);
        let inside = Container::new()
            .height(HEIGHT)
            .padding(EdgeInsets::all(16.0))
            .alignment(Alignment::CENTER_LEFT)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(ExcludeSemantics::new(inside).excluding(!broken));
        let glass: Widget = if broken {
            let fall = run(1.0, Duration::from_millis(900), |part| {
                filling(Shards(part), draw_shards)
            });
            IgnorePointer::new(fall).into()
        } else {
            let hit = hit.clone();
            let left = self.blows - blows;
            let label = format!("Break the glass, {left} more");
            Pressable::new(label, move |_, state| {
                filling(
                    Glass {
                        blows,
                        hovered: state.hovered,
                    },
                    draw_glass,
                )
            })
            .radius(theme.radius * 1.5)
            .on_press(move || hit.update(|hit| *hit += 1))
            .into()
        };
        let radius = BorderRadius::circular(theme.radius * 1.5);
        let glass = if broken {
            glass
        } else {
            ClipRRect::new(radius, glass).into()
        };
        Stack::new([Widget::from(inside), Positioned::fill(glass).into()]).into()
    }
}

#[derive(PartialEq)]
struct Glass {
    blows: u8,
    hovered: bool,
}

fn draw_glass(glass: &Glass, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let light = if glass.hovered { 0.42 } else { 0.34 };
    canvas.draw_rect(all, &Paint::new().color(fade(hex(0x00ba_e6fd), light)));
    // Two bands of light across it.
    for (at, wide) in [(0.18, 0.1), (0.34, 0.035)] {
        let x = |share: f32, down: f32| share.mul_add(size.width, -down * size.height * 0.5);
        let mut band = Path::builder();
        let corners = [
            Offset::new(x(at, 0.0), 0.0),
            Offset::new(x(at + wide, 0.0), 0.0),
            Offset::new(x(at + wide, 1.0), size.height),
            Offset::new(x(at, 1.0), size.height),
        ];
        band.add_polygon(&corners, true);
        let light = Paint::new().color(Color::rgba(255, 255, 255, 80));
        canvas.draw_path(Arc::new(band.build()), &light, FillRule::NonZero);
    }
    let crack = stroke(Color::rgba(255, 255, 255, 235), 1.2);
    let shade = stroke(Color::rgba(30, 60, 90, 90), 1.0);
    for blow in 0..u16::from(glass.blows) {
        let random = |salt: u16| scatter(blow * 97 + salt);
        let from = Offset::new(
            random(1).mul_add(0.5, 0.25) * size.width,
            random(2).mul_add(0.5, 0.25) * size.height,
        );
        for ray in 0..9_u16 {
            let random = |salt: u16| scatter(blow * 97 + ray * 13 + salt);
            let turn = random(3).mul_add(0.7, f32::from(ray)) / 9.0 * TAU;
            let reach = random(4).mul_add(0.8, 0.35) * size.height;
            let mut last = from;
            for part in 1..=4_u8 {
                let away = f32::from(part) / 4.0 * reach;
                let bent = (random(5 + u16::from(part)) - 0.5).mul_add(0.5, turn);
                let next = Offset::new(
                    bent.cos().mul_add(away, from.x),
                    bent.sin().mul_add(away, from.y),
                );
                let down = |at: Offset| Offset::new(at.x + 1.0, at.y + 1.0);
                canvas.draw_line(down(last), down(next), &shade);
                canvas.draw_line(last, next, &crack);
                last = next;
            }
        }
    }
}

/// How far the shards have fallen, from 0 to 1.
#[derive(PartialEq)]
struct Shards(f32);

fn draw_shards(&Shards(part): &Shards, canvas: &mut Canvas, size: Size) {
    const ACROSS: u16 = 11;
    const DOWN: u16 = 5;
    if part >= 1.0 {
        return;
    }
    let (wide, high) = (
        size.width / f32::from(ACROSS),
        size.height / f32::from(DOWN),
    );
    let paint = Paint::new().color(fade(hex(0x00ba_e6fd), 0.7 * (1.0 - part)));
    for shard in 0..ACROSS * DOWN {
        let random = |salt: u16| scatter(shard * 31 + salt);
        let (column, row) = (f32::from(shard % ACROSS), f32::from(shard / ACROSS));
        let middle = Offset::new(
            (random(2) - 0.5).mul_add(part * 120.0, (column + 0.5) * wide),
            (part * part).mul_add(random(3).mul_add(160.0, 160.0), (row + 0.5) * high),
        );
        let turn = (random(4) - 0.5) * part * 6.0;
        let corners = [0.1, 0.36, 0.68].map(|at: f32| {
            let angle = at.mul_add(TAU, turn + random(5));
            Offset::new(
                angle.cos().mul_add(wide * 0.6, middle.x),
                angle.sin().mul_add(high * 0.6, middle.y),
            )
        });
        let mut path = Path::builder();
        path.add_polygon(&corners, true);
        canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
    }
}

impl From<BreakGlassButton> for Widget {
    fn from(value: BreakGlassButton) -> Self {
        Self::with_mounted_value(
            || Signal::new(0),
            move |hit, context| value.build(hit, &Theme::of(context)),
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
