# Text along path

Text that runs along a line of any shape.

```sh
cargo incular add fancy/text_along_path
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::fancy::text_along_path::TextAlongPath;
use incular::prelude::*;

const AREA: Size = Size {
    width: 380.0,
    height: 140.0,
};

pub fn preview() -> Widget {
    TextAlongPath::new(
        "Up the hill and down again, and home before the rain",
        hill(),
        AREA,
    )
    .into()
}

fn hill() -> Path {
    let mut path = Path::builder();
    path.move_to(Offset::new(0.0, 130.0));
    path.cubic_to(
        Offset::new(120.0, 130.0),
        Offset::new(100.0, 30.0),
        Offset::new(190.0, 30.0),
    );
    path.cubic_to(
        Offset::new(280.0, 30.0),
        Offset::new(260.0, 130.0),
        Offset::new(380.0, 130.0),
    );
    path.build()
}
```

## Examples

### Moving

```rust
use crate::ui::fancy::text_along_path::TextAlongPath;
use incular::prelude::*;
use std::time::Duration;

const AREA: Size = Size {
    width: 380.0,
    height: 140.0,
};

pub fn moving() -> Widget {
    TextAlongPath::new("Over the hill we go", hill(), AREA)
        .size(22.0)
        .moving(Duration::from_secs(10))
        .into()
}

fn hill() -> Path {
    let mut path = Path::builder();
    path.move_to(Offset::new(0.0, 130.0));
    path.cubic_to(
        Offset::new(120.0, 130.0),
        Offset::new(100.0, 30.0),
        Offset::new(190.0, 30.0),
    );
    path.cubic_to(
        Offset::new(280.0, 30.0),
        Offset::new(260.0, 130.0),
        Offset::new(380.0, 130.0),
    );
    path.build()
}
```

## ui/fancy/text_along_path.rs

```rust
//! Text that runs along a line of any shape.

use super::super::{
    letters::{letters, places, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

#[derive(Clone)]
pub struct TextAlongPath {
    text: String,
    path: Path,
    area: Size,
    size: f32,
    period: Option<Duration>,
}

impl TextAlongPath {
    /// `path` lies in an `area` that the text takes. What is longer than the
    /// path is left out.
    #[must_use]
    pub fn new(text: impl Into<String>, path: Path, area: Size) -> Self {
        Self {
            text: text.into(),
            path,
            area,
            size: 18.0,
            period: None,
        }
    }

    /// Defaults to 18.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Moves the text along the path, once in each `period`. It leaves at the
    /// end and comes back at the start.
    #[must_use]
    pub const fn moving(mut self, period: Duration) -> Self {
        self.period = Some(period);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.3;
        let style = Theme::label(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let Some(way) = self.path.compute_metrics(false).next() else {
            return SizedBox::shrink().into();
        };
        let (length, area) = (way.length(), self.area);
        let moves = self.period.is_some();
        let draw = move |phase: f32| -> Widget {
            let drawn = letters.iter().enumerate().filter_map(|(index, letter)| {
                let width = places[index + 1] - places[index];
                let along = f32::midpoint(places[index], places[index + 1]);
                let along = if moves {
                    phase.mul_add(length, along).rem_euclid(length)
                } else {
                    along
                };
                let at = way.tangent_for_offset(along).filter(|_| along <= length)?;
                let letter = Text::new(letter.clone())
                    .style(style.clone())
                    .max_lines(Some(1));
                let turn = at.vector.y.atan2(at.vector.x);
                // It stands on the path.
                let letter = Transform::rotation(turn, letter).alignment(Alignment::BOTTOM_CENTER);
                Some(
                    Positioned::new(letter)
                        .left(at.position.x - width / 2.0)
                        .top(at.position.y - height),
                )
            });
            SizedBox::new()
                .width(area.width)
                .height(area.height)
                .child(Stack::new(drawn).clip_behavior(Clip::None))
                .into()
        };
        let drawn = match self.period {
            Some(period) => Looping::new(period, draw).into(),
            None => draw(0.0),
        };
        spoken(self.text.clone(), drawn)
    }
}

impl From<TextAlongPath> for Widget {
    fn from(value: TextAlongPath) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
