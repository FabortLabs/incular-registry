# Loader

Ways to show that an answer is on its way, from dots to a blinking text.

```sh
cargo incular add promptkit/loader
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    Loader::new(LoaderKind::Classic, "Loading")
        .size(28.0)
        .into()
}
```

## Examples

### Pulse

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn pulse() -> Widget {
    Loader::new(LoaderKind::Pulse, "Loading").size(28.0).into()
}
```

### Dots

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn dots() -> Widget {
    Loader::new(LoaderKind::Dots, "Loading").size(28.0).into()
}
```

### Typing

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn typing() -> Widget {
    Loader::new(LoaderKind::Typing, "Loading").size(28.0).into()
}
```

### Wave

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn wave() -> Widget {
    Loader::new(LoaderKind::Wave, "Loading").size(28.0).into()
}
```

### Bars

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn bars() -> Widget {
    Loader::new(LoaderKind::Bars, "Loading").size(28.0).into()
}
```

### Terminal

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn terminal() -> Widget {
    Loader::new(LoaderKind::Terminal, "Loading")
        .size(28.0)
        .into()
}
```

### Text

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn text() -> Widget {
    Loader::new(LoaderKind::Text, "Thinking").into()
}
```

### Text with dots

```rust
use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn text_dots() -> Widget {
    Loader::new(LoaderKind::TextDots, "Searching").into()
}
```

## ui/promptkit/loader.rs

```rust
//! Ways to show that an answer is on its way, from dots to a blinking text.

use super::super::{
    drawing::{center, drawing, fade, stroke},
    motion::{Looping, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

/// For a turning ring use the spinner, and for text with a light that passes
/// over it Motion Primitives' text shimmer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoaderKind {
    /// Spokes that light up in turn.
    Classic,
    /// A ring that swells.
    Pulse,
    /// Dots that swell in turn.
    Dots,
    /// Dots that hop in turn.
    Typing,
    /// Five thin bars.
    Wave,
    /// Three thick bars.
    Bars,
    /// A prompt with a blinking cursor.
    Terminal,
    /// The label, fading in and out.
    Text,
    /// The label, with dots that appear after it.
    TextDots,
}

#[derive(Clone, Debug)]
pub struct Loader {
    kind: LoaderKind,
    label: String,
    size: f32,
}

impl Loader {
    /// `label` says what is loading. Only the kinds made of text show it.
    #[must_use]
    pub fn new(kind: LoaderKind, label: impl Into<String>) -> Self {
        Self {
            kind,
            label: label.into(),
            size: 20.0,
        }
    }

    /// The height of a drawing. Text keeps the size of body text.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    const fn period(&self) -> Duration {
        Duration::from_millis(match self.kind {
            LoaderKind::Classic | LoaderKind::Wave | LoaderKind::Typing => 1000,
            LoaderKind::Pulse | LoaderKind::Text | LoaderKind::TextDots => 1500,
            LoaderKind::Dots => 1400,
            LoaderKind::Bars => 1200,
            LoaderKind::Terminal => 1100,
        })
    }

    fn frame(&self, theme: &Theme, phase: f32) -> Widget {
        let color = theme.foreground;
        let size = self.size;
        let draw = |width: f32| {
            let state = (self.kind, color, phase);
            drawing(Size::new(width, size), state, paint)
        };
        let text = |text: String, color| Text::new(text).style(Theme::label(color));
        match self.kind {
            LoaderKind::Dots => draw(size * 1.6),
            LoaderKind::Typing => draw(size * 1.4),
            LoaderKind::Wave => draw(size * 1.3),
            LoaderKind::Classic | LoaderKind::Pulse | LoaderKind::Bars => draw(size),
            LoaderKind::Terminal => {
                let prompt = text(">".into(), color).style(Theme::mono(Theme::label(color)));
                let seen = if phase < 0.5 { 0.0 } else { 1.0 };
                let cursor = Container::new()
                    .width(8.0)
                    .height(16.0)
                    .color(fade(color, seen));
                Row::new([Widget::from(prompt), cursor.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(6.0)
                    .into()
            }
            LoaderKind::Text => {
                let seen = swell(phase).mul_add(0.6, 0.4);
                Opacity::new(seen, text(self.label.clone(), color)).into()
            }
            LoaderKind::TextDots => {
                let (more, _) = step(phase, 3);
                // The dots keep their place while they are not seen.
                let dots = (0..3).map(|index| {
                    let seen = if index <= more { 1.0 } else { 0.0 };
                    text(".".into(), fade(color, seen)).into()
                });
                let label = std::iter::once(text(self.label.clone(), color).into());
                Row::new(label.chain(dots).collect::<Vec<Widget>>())
                    .main_axis_size(MainAxisSize::Min)
                    .into()
            }
        }
    }
}

fn paint((kind, color, phase): &(LoaderKind, Color, f32), canvas: &mut Canvas, size: Size) {
    let paint = match kind {
        LoaderKind::Classic => spokes,
        LoaderKind::Pulse => ring,
        LoaderKind::Dots => swelling,
        LoaderKind::Typing => hopping,
        LoaderKind::Wave => bars::<5>,
        LoaderKind::Bars => bars::<3>,
        LoaderKind::Terminal | LoaderKind::Text | LoaderKind::TextDots => return,
    };
    paint(*color, *phase, canvas, size);
}

/// From 0 up to 1 and back as `phase` runs through a round.
fn swell(phase: f32) -> f32 {
    (phase.rem_euclid(1.0) * TAU).cos().mul_add(-0.5, 0.5)
}

fn spokes(color: Color, phase: f32, canvas: &mut Canvas, size: Size) {
    const SPOKES: u8 = 12;
    let (middle, radius) = (center(size), size.height / 2.0);
    for index in 0..SPOKES {
        let share = f32::from(index) / f32::from(SPOKES);
        let (sin, cos) = share.mul_add(TAU, -TAU / 4.0).sin_cos();
        let at = |part: f32| {
            let reach = radius * part;
            Offset::new(cos.mul_add(reach, middle.x), sin.mul_add(reach, middle.y))
        };
        let seen = 1.0 - (phase - share).rem_euclid(1.0);
        let paint = stroke(fade(color, seen.mul_add(0.85, 0.15)), radius * 0.16);
        canvas.draw_line(at(0.5), at(0.9), &paint);
    }
}

fn ring(color: Color, phase: f32, canvas: &mut Canvas, size: Size) {
    let part = swell(phase);
    let radius = size.height / 2.0 * part.mul_add(0.25, 0.65);
    let paint = stroke(fade(color, part.mul_add(-0.5, 1.0)), size.height * 0.1);
    canvas.draw_circle(center(size), radius, &paint);
}

fn swelling(color: Color, phase: f32, canvas: &mut Canvas, size: Size) {
    let radius = size.height * 0.2;
    for index in 0..3_u8 {
        let part = swell(f32::from(index).mul_add(-0.15, phase));
        let x = size.width * (f32::from(index) + 0.5) / 3.0;
        let paint = Paint::new().color(fade(color, part.mul_add(0.5, 0.5)));
        let middle = Offset::new(x, size.height / 2.0);
        canvas.draw_circle(middle, radius * part.mul_add(0.5, 0.6), &paint);
    }
}

fn hopping(color: Color, phase: f32, canvas: &mut Canvas, size: Size) {
    let radius = size.height * 0.12;
    for index in 0..3_u8 {
        let part = swell(f32::from(index).mul_add(-0.2, phase));
        let x = size.width * (f32::from(index) + 0.5) / 3.0;
        let y = size.height * part.mul_add(-0.3, 0.65);
        let paint = Paint::new().color(fade(color, part.mul_add(0.5, 0.5)));
        canvas.draw_circle(Offset::new(x, y), radius, &paint);
    }
}

fn bars<const COUNT: u8>(color: Color, phase: f32, canvas: &mut Canvas, size: Size) {
    let place = size.width / f32::from(COUNT);
    let width = place * 0.55;
    for index in 0..COUNT {
        let share = f32::from(index) / f32::from(COUNT);
        let part = swell(share.mul_add(-0.6, phase));
        let height = size.height * part.mul_add(0.65, 0.35);
        let corner = Offset::new(
            f32::from(index).mul_add(place, (place - width) / 2.0),
            (size.height - height) / 2.0,
        );
        let bar = Rect::from_origin_size(corner, Size::new(width, height));
        let paint = Paint::new().color(fade(color, part.mul_add(0.5, 0.5)));
        canvas.draw_rrect(RRect::uniform(bar, width / 2.0), &paint);
    }
}

impl From<Loader> for Widget {
    fn from(value: Loader) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let drawn = value.clone();
            let moving = Looping::new(value.period(), move |phase| drawn.frame(&theme, phase));
            Semantics::new(ExcludeSemantics::new(moving.still(0.6)))
                .role(SemanticRole::Status)
                .label(value.label.clone())
                .busy(true)
                .into()
        })
        .into()
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
