# Swap

Two pictures in one place: a press changes the one for the other.

```sh
cargo incular add diceui/swap
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme

## Usage

```rust
use crate::ui::{
    diceui::swap::{Swap, SwapMotion},
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || [(); 4].map(|()| Signal::new(false)),
        |swapped, context| {
            let theme = Theme::of(context);
            let kinds = [
                ("Fade", "Done", SwapMotion::Fade, Glyph::Close, Glyph::Check),
                (
                    "Rotate",
                    "Light",
                    SwapMotion::Rotate,
                    Glyph::Moon,
                    Glyph::Sun,
                ),
                (
                    "Flip",
                    "Playing",
                    SwapMotion::Flip,
                    Glyph::Play,
                    Glyph::Pause,
                ),
                (
                    "Scale",
                    "Sound",
                    SwapMotion::Scale,
                    Glyph::VolumeOff,
                    Glyph::Volume,
                ),
            ];
            let kinds = kinds.into_iter().zip(swapped.clone());
            let kinds = kinds.map(|((name, label, motion, off, on), swapped)| {
                let swap = Swap::new(
                    label,
                    swapped,
                    move |color| icon(off, 20.0, color),
                    move |color| icon(on, 20.0, color),
                )
                .motion(motion);
                let name = Text::new(name).style(Theme::text(theme.muted_foreground));
                Column::new([Widget::from(swap), name.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(10.0)
            });
            Row::new(kinds)
                .main_axis_size(MainAxisSize::Min)
                .spacing(28.0)
                .into()
        },
    )
}
```

## ui/diceui/swap.rs

```rust
//! Two pictures in one place: a press changes the one for the other.

use super::super::{
    motion::{glide, turned},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, Transform},
};
use std::{f32::consts::FRAC_PI_2, rc::Rc, time::Duration};

/// How the one picture goes and the other comes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SwapMotion {
    #[default]
    Fade,
    Rotate,
    /// Turns over, like a card.
    Flip,
    Scale,
}

type Picture = Rc<dyn Fn(Color) -> Widget>;

/// Which one is shown is a signal you own.
#[derive(Clone)]
pub struct Swap {
    label: String,
    swapped: Signal<bool>,
    pictures: [Picture; 2],
    motion: SwapMotion,
    size: f32,
    enabled: bool,
}

impl Swap {
    /// `label` says what is on while it is swapped, such as "Dark mode".
    /// `off` and `on` draw the pictures in a color.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        swapped: Signal<bool>,
        off: impl Fn(Color) -> Widget + 'static,
        on: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            swapped,
            pictures: [Rc::new(off), Rc::new(on)],
            motion: SwapMotion::default(),
            size: 48.0,
            enabled: true,
        }
    }

    #[must_use]
    pub const fn motion(mut self, motion: SwapMotion) -> Self {
        self.motion = motion;
        self
    }

    /// The side of the button. Defaults to 48.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn build(&self) -> Widget {
        let on = self.swapped.get();
        let goal = if on { 1.0 } else { 0.0 };
        let (pictures, motion, size) = (self.pictures.clone(), self.motion, self.size);
        let swapped = self.swapped.clone();
        Pressable::new(self.label.clone(), move |theme: &Theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                theme.muted
            };
            let drawn = pictures.clone().map(|picture| picture(theme.foreground));
            let pictures = glide(goal, goal, Duration::from_millis(300), move |part: f32| {
                let [off, on] = drawn.clone();
                let layers = [posed(off, -part, motion), posed(on, 1.0 - part, motion)];
                Stack::new(layers).alignment(Alignment::CENTER).into()
            });
            let light = if state.enabled { 1.0 } else { 0.5 };
            let face = Container::new()
                .width(size)
                .height(size)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(pictures);
            Opacity::new(light, ExcludeSemantics::new(face)).into()
        })
        .enabled(self.enabled)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            swapped.set(!on);
        })
        .into()
    }
}

/// A picture that is `away` from being shown: 0 is shown, -1 has gone and 1
/// is still to come.
fn posed(picture: Widget, away: f32, motion: SwapMotion) -> Widget {
    let near = 1.0 - away.abs();
    let moved = match motion {
        SwapMotion::Fade => picture,
        SwapMotion::Rotate => Transform::rotation(away * FRAC_PI_2, picture).into(),
        SwapMotion::Scale => Transform::scale(near.mul_add(0.5, 0.5), picture).into(),
        SwapMotion::Flip => {
            // The one is on the back of the other: only a face is seen.
            let seen = away.abs() < 0.5;
            let turned = turned(picture, 0.0, away * FRAC_PI_2 * 2.0);
            return Opacity::new(if seen { 1.0 } else { 0.0 }, turned).into();
        }
    };
    Opacity::new(near.clamp(0.0, 1.0), moved).into()
}

impl From<Swap> for Widget {
    fn from(value: Swap) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
