//! A wheel of buttons around the one that plays.

use super::{
    super::{
        drawing::{center, filling, stroke},
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::{f32::consts::FRAC_PI_4, rc::Rc};

/// What a part of the wheel asks for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Control {
    Louder,
    Quieter,
    Previous,
    Next,
}

/// Controls what your app plays: this plays nothing itself.
#[derive(Clone)]
pub struct ControlWheel {
    playing: Signal<bool>,
    on_press: Rc<dyn Fn(Control)>,
}

/// Across the wheel, and across its middle.
const SIZE: f32 = 144.0;
const MIDDLE: f32 = 56.0;

impl ControlWheel {
    #[must_use]
    pub fn new(playing: Signal<bool>, on_press: impl Fn(Control) + 'static) -> Self {
        Self {
            playing,
            on_press: Rc::new(on_press),
        }
    }

    fn part(&self, control: Control) -> Widget {
        /// The middle of a button is this far from the edge of the wheel.
        const IN: f32 = (SIZE - MIDDLE) / 4.0;
        const BUTTON: f32 = 40.0;
        let half = SIZE / 2.0;
        let (label, glyph, at) = match control {
            Control::Louder => ("Louder", Glyph::Volume, [half, IN]),
            Control::Quieter => ("Quieter", Glyph::VolumeOff, [half, SIZE - IN]),
            Control::Previous => ("Previous", Glyph::Previous, [IN, half]),
            Control::Next => ("Next", Glyph::Next, [SIZE - IN, half]),
        };
        let on_press = self.on_press.clone();
        let button = round(label, glyph, BUTTON).on_press(move || on_press(control));
        Positioned::new(button)
            .left(at[0] - BUTTON / 2.0)
            .top(at[1] - BUTTON / 2.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let playing = self.playing.get();
        let signal = self.playing.clone();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let play = round(label, glyph, MIDDLE - 8.0).on_press(move || {
            signal.set(!playing);
        });
        let colors = [theme.muted, theme.card, theme.border];
        let around = [
            Control::Louder,
            Control::Previous,
            Control::Next,
            Control::Quieter,
        ];
        let layers = std::iter::once(Positioned::fill(filling(colors, draw)).into())
            .chain(around.map(|control| self.part(control)))
            .chain([Positioned::fill(Center::new(play)).into()]);
        let wheel = SizedBox::new()
            .width(SIZE)
            .height(SIZE)
            .child(Stack::new(layers));
        tile(theme, Shape::Square, wheel)
    }
}

fn draw([face, card, line]: &[Color; 3], canvas: &mut Canvas, size: Size) {
    let (middle, half) = (center(size), size.width / 2.0);
    canvas.draw_circle(middle, half, &Paint::new().color(*face));
    for turn in [1.0_f32, 3.0, 5.0, 7.0] {
        let (sin, cos) = (turn * FRAC_PI_4).sin_cos();
        let edge = Offset::new(cos.mul_add(half, middle.x), sin.mul_add(half, middle.y));
        canvas.draw_line(middle, edge, &stroke(*card, 4.0));
    }
    canvas.draw_circle(middle, half - 0.5, &stroke(*line, 1.0));
    canvas.draw_circle(middle, MIDDLE / 2.0, &Paint::new().color(*card));
    canvas.draw_circle(middle, MIDDLE / 2.0, &stroke(*line, 1.0));
}

fn round(label: &str, glyph: Glyph, size: f32) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let color = if state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        SizedBox::new()
            .width(size)
            .height(size)
            .child(Center::new(icon(glyph, 18.0, color)))
            .into()
    })
    .radius(size / 2.0)
}

impl From<ControlWheel> for Widget {
    fn from(value: ControlWheel) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
