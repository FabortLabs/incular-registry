# Paper toss

Crumples a file up and throws it into the bin.

```sh
cargo incular add smoothui/paper_toss
```

- Works with incular 0.1.6
- Also adds: button, drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::smoothui::paper_toss::PaperToss;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |gone, _| PaperToss::new("draft-3.txt", gone.clone()).into(),
    )
}
```

## ui/smoothui/paper_toss.rs

```rust
//! Crumples a file up and throws it into the bin.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{fade, filling, scatter, stroke},
    letters::run,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    config::Clip,
    core::Lerp,
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

/// Flick the page up, drop it on the bin, or press it.
#[derive(Clone)]
pub struct PaperToss {
    file: String,
    gone: Signal<bool>,
}

const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 250.0;
const PAGE: f32 = 84.0;
const REST: Offset = Offset::new(WIDTH / 2.0, HEIGHT - 58.0);
const BIN: Offset = Offset::new(WIDTH / 2.0, 52.0);

impl PaperToss {
    /// `gone` says whether the file is in the bin.
    #[must_use]
    pub fn new(file: impl Into<String>, gone: Signal<bool>) -> Self {
        Self {
            file: file.into(),
            gone,
        }
    }

    fn page(&self, at: &Signal<Offset>) -> Widget {
        let (press, start) = (self.gone.clone(), at.clone());
        let page = Pressable::new(format!("Throw {} away", self.file), |theme, _| {
            let paper = Paper {
                crumpled: 0.0,
                line: theme.input,
            };
            SizedBox::new()
                .width(PAGE)
                .height(PAGE)
                .child(filling(paper, draw_paper))
                .into()
        });
        let page = page.on_press(move || {
            start.set(Offset::ZERO);
            press.set(true);
        });
        let (moved, end, back, gone) = (at.clone(), at.clone(), at.clone(), self.gone.clone());
        let speed = Rc::new(Cell::new(0.0_f32));
        let last = speed.clone();
        let page = GestureDetector::new(page)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                speed.set(speed.get().mul_add(0.6, event.delta.y * 0.4));
                moved.update(|at| *at = *at + event.delta);
            })
            .on_pan_end(move |_| {
                let near = end.get_untracked() + REST - BIN;
                if last.replace(0.0) < -4.0 || near.x.hypot(near.y) < 60.0 {
                    gone.set(true);
                } else {
                    end.set(Offset::ZERO);
                }
            })
            .on_pan_cancel(move || {
                back.set(Offset::ZERO);
            });
        let at = REST + at.get();
        Positioned::new(page)
            .left(at.x - PAGE / 2.0)
            .top(at.y - PAGE / 2.0)
            .into()
    }

    /// The page on its way, from where it was let go.
    fn flying(from: Offset, theme: &Theme) -> Widget {
        let line = theme.input;
        run(1.0, Duration::from_millis(850), move |phase| {
            let crumpled = (phase / 0.35).min(1.0);
            let fly = ((phase - 0.25) / 0.75).clamp(0.0, 1.0);
            let start = REST + from;
            let x = (BIN.x - start.x).mul_add(fly, start.x);
            // Up in an arc over the bin, and down into it.
            let arc = (fly * std::f32::consts::PI).sin() * -70.0;
            let y = (BIN.y - start.y).mul_add(fly, start.y) + arc;
            let scale = crumpled.mul_add(-0.45, 1.0) * fly.mul_add(-0.35, 1.0);
            let paper = SizedBox::new()
                .width(PAGE)
                .height(PAGE)
                .child(filling(Paper { crumpled, line }, draw_paper));
            let paper = Transform::rotation(fly * 5.0, Transform::scale(scale, paper));
            let light = if phase >= 1.0 { 0.0 } else { 1.0 };
            Stack::new([Positioned::new(Opacity::new(light, paper))
                .left(x - PAGE / 2.0)
                .top(y - PAGE / 2.0)])
            .clip_behavior(Clip::None)
            .into()
        })
    }

    fn build(&self, at: &Signal<Offset>, theme: &Theme) -> Widget {
        let gone = self.gone.get();
        let bin = |front: bool| {
            let bin = Bin {
                front,
                color: theme.muted_foreground,
                fill: theme.muted,
            };
            let bin = SizedBox::new()
                .width(72.0)
                .height(76.0)
                .child(filling(bin, draw_bin));
            Positioned::new(IgnorePointer::new(bin))
                .left(BIN.x - 36.0)
                .top(BIN.y - 30.0)
        };
        let page = if gone {
            let flying = Self::flying(at.get_untracked(), theme);
            Positioned::fill(IgnorePointer::new(flying)).into()
        } else {
            self.page(at)
        };
        let said = if gone {
            format!("{} is in the bin", self.file)
        } else {
            self.file.clone()
        };
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let said: Widget = if gone {
            Semantics::new(said).live_region(true).into()
        } else {
            ExcludeSemantics::new(said).into()
        };
        let mut foot = vec![said];
        if gone {
            let (back, start) = (self.gone.clone(), at.clone());
            let undo = Button::new("Undo")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || {
                    start.set(Offset::ZERO);
                    back.set(false);
                });
            foot.push(undo.into());
        }
        let foot = Row::new(foot)
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(12.0);
        let foot = SizedBox::new().width(WIDTH).height(32.0).child(foot);
        // The paper falls between the back of the bin and its front.
        let layers = [Widget::from(bin(false)), page, bin(true).into()];
        let stage = SizedBox::new()
            .width(WIDTH)
            .height(HEIGHT)
            .child(Stack::new(layers).clip_behavior(Clip::None));
        Column::new([stage, foot])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }
}

#[derive(PartialEq)]
struct Paper {
    /// From 0 to 1.
    crumpled: f32,
    line: Color,
}

fn draw_paper(paper: &Paper, canvas: &mut Canvas, size: Size) {
    const POINTS: u16 = 24;
    let place = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
    // Points around a page, each of which goes to a place on a rough ball.
    let edge: Vec<Offset> = (0..POINTS)
        .map(|point| {
            let side = f32::from(point % 6) / 6.0;
            let (x, y) = match point / 6 {
                0 => (side, 0.0),
                1 => (1.0, side),
                2 => (1.0 - side, 1.0),
                _ => (0.0, 1.0 - side),
            };
            let flat = place(x.mul_add(0.72, 0.14), y.mul_add(0.9, 0.05));
            let angle = (y - 0.5).atan2(x - 0.5);
            let far = scatter(point * 13 + 5).mul_add(0.09, 0.36);
            let ball = place(angle.cos().mul_add(far, 0.5), angle.sin().mul_add(far, 0.5));
            Lerp::lerp(&flat, &ball, paper.crumpled)
        })
        .collect();
    let mut path = Path::builder();
    path.add_polygon(&edge, true);
    let path = Arc::new(path.build());
    canvas.draw_path(
        path.clone(),
        &Paint::new().color(hex(0x00fa_fafa)),
        FillRule::NonZero,
    );
    canvas.draw_path(path, &stroke(paper.line, 1.2), FillRule::NonZero);
    let written = 1.0 - paper.crumpled;
    for (row, wide) in [(0.25, 0.5), (0.38, 0.42), (0.51, 0.5), (0.64, 0.3)] {
        let ink = stroke(fade(hex(0x00a1_a1aa), written), 2.0);
        canvas.draw_line(place(0.24, row), place(0.24 + wide, row), &ink);
    }
    for fold in 0..7_u16 {
        let ends = [fold * 5 % POINTS, (fold * 5 + 9) % POINTS];
        let [from, to] = ends.map(|end| edge[usize::from(end)]);
        let bend = place(
            scatter(fold * 3 + 1).mul_add(0.3, 0.35),
            scatter(fold * 3 + 2).mul_add(0.3, 0.35),
        );
        let crease = stroke(fade(hex(0x0071_717a), paper.crumpled * 0.35), 1.0);
        canvas.draw_line(from, bend, &crease);
        canvas.draw_line(bend, to, &crease);
    }
}

#[derive(PartialEq)]
struct Bin {
    front: bool,
    color: Color,
    fill: Color,
}

fn draw_bin(bin: &Bin, canvas: &mut Canvas, size: Size) {
    let place = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
    let line = stroke(bin.color, 2.0);
    let rim = |canvas: &mut Canvas, start: f32| {
        let mut path = Path::builder();
        let rim = Rect::from_origin_size(place(0.04, 0.06), Size::new(size.width * 0.92, 14.0));
        path.arc_to(rim, start, std::f32::consts::PI, true);
        canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
    };
    if !bin.front {
        rim(canvas, std::f32::consts::PI);
        return;
    }
    let mut path = Path::builder();
    path.move_to(place(0.04, 0.15));
    path.quadratic_to(place(0.5, 0.33), place(0.96, 0.15));
    path.line_to(place(0.84, 0.97));
    path.line_to(place(0.16, 0.97));
    path.close();
    let body = Arc::new(path.build());
    canvas.draw_path(body, &Paint::new().color(bin.fill), FillRule::NonZero);
    for (top, low) in [
        (0.04, 0.16),
        (0.27, 0.33),
        (0.5, 0.5),
        (0.73, 0.67),
        (0.96, 0.84),
    ] {
        let sag = 0.09_f32.mul_add((top - 0.5_f32).abs().mul_add(-2.0, 1.0), 0.15);
        canvas.draw_line(place(top, sag), place(low, 0.97), &line);
    }
    canvas.draw_line(place(0.16, 0.97), place(0.84, 0.97), &line);
    rim(canvas, 0.0);
}

impl From<PaperToss> for Widget {
    fn from(value: PaperToss) -> Self {
        Self::with_mounted_value(
            || Signal::new(Offset::ZERO),
            move |at, context| value.build(at, &Theme::of(context)),
        )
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
