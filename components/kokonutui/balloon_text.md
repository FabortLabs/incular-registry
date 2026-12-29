# Balloon text

Letters on balloons that sway on their strings, and can be popped.

```sh
cargo incular add kokonutui/balloon_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::balloon_text::BalloonText;
use incular::prelude::*;

pub fn preview() -> Widget {
    BalloonText::new("HELLO").into()
}
```

## ui/kokonutui/balloon_text.rs

```rust
//! Letters on balloons that sway on their strings, and can be popped.

use super::super::{
    drawing::{center, fade, filling, scatter, square, stroke},
    letters::letters,
    motion::{Looping, glide},
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{collections::BTreeSet, sync::Arc, time::Duration};

/// A popped balloon is blown up again when it is pressed once more.
#[derive(Clone, Debug)]
pub struct BalloonText {
    text: String,
    colors: Vec<Color>,
    size: f32,
}

impl BalloonText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            colors: vec![
                hex(0x00ef_4444),
                hex(0x00f5_9e0b),
                hex(0x0022_c55e),
                hex(0x003b_82f6),
                hex(0x00a8_55f7),
            ],
            size: 60.0,
        }
    }

    /// The colours of the balloons, in turn.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// How wide a balloon is. Defaults to 60.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn balloon(&self, index: usize, letter: &str, popped: &Signal<BTreeSet<usize>>) -> Widget {
        let gone = popped.get().contains(&index);
        let color = self.colors.get(index % self.colors.len().max(1));
        let color = color.copied().unwrap_or(Color::BLACK);
        let (size, press) = (self.size, popped.clone());
        let word = letter.to_owned();
        let goal = if gone { 0.0 } else { 1.0 };
        let time = Duration::from_millis(if gone { 120 } else { 900 });
        let label = if gone { "Blow up" } else { "Pop" };
        let balloon = Pressable::new(format!("{label} {letter}"), move |_, _| {
            let word = word.clone();
            glide(0.0, goal, time, move |full: f32| {
                // It grows past its size for a moment when it pops.
                let (scale, light) = if gone {
                    ((1.0 - full).mul_add(0.35, 1.0), full)
                } else {
                    (full.max(0.02), 1.0)
                };
                let word = Text::new(word.clone())
                    .style(Theme::title(Color::WHITE).font_size(size * 0.55));
                let word = Center::new(ExcludeSemantics::new(word));
                let word = Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, size * 0.1), word);
                let balloon = SizedBox::new()
                    .width(size)
                    .height(size * 1.25)
                    .child(Stack::new([
                        Widget::from(Positioned::fill(filling(Tint(color), inflate))),
                        Positioned::fill(word).into(),
                    ]));
                let balloon = Transform::scale(scale, balloon).alignment(Alignment::BOTTOM_CENTER);
                Opacity::new(light.clamp(0.0, 1.0), balloon).into()
            })
        })
        .radius(size / 2.0)
        .on_press(move || {
            press.update(|popped| {
                if !popped.remove(&index) {
                    popped.insert(index);
                }
            });
        });
        balloon.into()
    }

    fn build(&self, popped: &Signal<BTreeSet<usize>>, theme: &Theme) -> Widget {
        let letters = letters(&self.text);
        let line = theme.muted_foreground;
        let size = self.size;
        let height = size * 2.3;
        let balloons = letters.iter().enumerate().map(|(index, letter)| {
            if letter.trim().is_empty() {
                return SizedBox::new().width(size * 0.4).into();
            }
            let balloon = self.balloon(index, letter, popped);
            let seed = u16::try_from(index).unwrap_or(0);
            let own = scatter(seed * 5 + 2);
            let sway = move |phase: f32| {
                let wave = |rounds: f32| (phase.mul_add(rounds, own) * std::f32::consts::TAU).sin();
                let lean = wave(1.0).mul_add(0.07, wave(2.0) * 0.03);
                let tied = Stack::new([
                    Widget::from(Positioned::fill(IgnorePointer::new(filling(
                        Tint(line),
                        string,
                    )))),
                    Align::new(Alignment::TOP_CENTER, balloon.clone()).into(),
                ]);
                let tied = SizedBox::new().width(size).height(height).child(tied);
                Transform::rotation(lean, tied)
                    .alignment(Alignment::BOTTOM_CENTER)
                    .into()
            };
            let place = own * size * 0.25;
            let balloon = Looping::new(Duration::from_secs(6), sway);
            Padding::new(EdgeInsets::only(0.0, place, 0.0, 0.0), balloon).into()
        });
        let balloons: Vec<Widget> = balloons.collect();
        let row = Row::new(balloons)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        Semantics::new(row)
            .role(SemanticRole::Group)
            .label(self.text.clone())
            .into()
    }
}

#[derive(PartialEq)]
struct Tint(Color);

fn inflate(tint: &Tint, canvas: &mut Canvas, size: Size) {
    let (width, tall) = (size.width, size.height * 0.92);
    let middle = width / 2.0;
    let mut path = Path::builder();
    path.move_to(Offset::new(middle, 0.0));
    let half = |path: &mut incular::rendering::PathBuilder, side: f32| {
        let x = |share: f32| (share * side).mul_add(middle, middle);
        if side > 0.0 {
            path.cubic_to(
                Offset::new(x(0.72), 0.0),
                Offset::new(x(1.0), tall * 0.24),
                Offset::new(x(0.96), tall * 0.48),
            );
            path.cubic_to(
                Offset::new(x(0.9), tall * 0.76),
                Offset::new(x(0.35), tall * 0.96),
                Offset::new(middle, tall),
            );
        } else {
            path.cubic_to(
                Offset::new(x(0.35), tall * 0.96),
                Offset::new(x(0.9), tall * 0.76),
                Offset::new(x(0.96), tall * 0.48),
            );
            path.cubic_to(
                Offset::new(x(1.0), tall * 0.24),
                Offset::new(x(0.72), 0.0),
                Offset::new(middle, 0.0),
            );
        }
    };
    half(&mut path, 1.0);
    half(&mut path, -1.0);
    path.close();
    let paint = |color| Paint::new().color(color);
    canvas.draw_path(Arc::new(path.build()), &paint(tint.0), FillRule::NonZero);
    let mut knot = Path::builder();
    let (top, low) = (tall - 1.0, size.height);
    let corner = |x: f32, y: f32| Offset::new(x.mul_add(width, middle), y);
    knot.add_polygon(
        &[corner(0.0, top), corner(0.07, low), corner(-0.07, low)],
        true,
    );
    let dark = paint(mix(tint.0, Color::BLACK, 25));
    canvas.draw_path(Arc::new(knot.build()), &dark, FillRule::NonZero);
    // The light on the foil.
    for (part, light) in [(0.13, 0.12), (0.09, 0.18), (0.05, 0.4)] {
        let spot = Offset::new(width * 0.3, tall * 0.23);
        canvas.draw_oval(
            square(spot, part * width),
            &paint(fade(Color::WHITE, light)),
        );
    }
}

fn string(tint: &Tint, canvas: &mut Canvas, size: Size) {
    let middle = center(size).x;
    let top = size.width * 1.25;
    let long = size.height - top;
    let mut path = Path::builder();
    path.move_to(Offset::new(middle, top));
    path.cubic_to(
        Offset::new(size.width.mul_add(0.12, middle), long.mul_add(0.3, top)),
        Offset::new(size.width.mul_add(-0.12, middle), long.mul_add(0.7, top)),
        Offset::new(middle, size.height),
    );
    canvas.draw_path(
        Arc::new(path.build()),
        &stroke(tint.0, 1.0),
        FillRule::NonZero,
    );
}

impl From<BalloonText> for Widget {
    fn from(value: BalloonText) -> Self {
        Self::with_mounted_value(
            || Signal::new(BTreeSet::new()),
            move |popped, context| value.build(popped, &Theme::of(context)),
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
