# Progress bar

A sunken progress bar, filled smoothly or in tiles.

```sh
cargo incular add react95/progress_bar
```

- Works with incular 0.1.6
- Also adds: react95/classic, theme

## Usage

```rust
use crate::ui::react95::progress_bar::ProgressBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    ProgressBar::new("Copying", 0.45).into()
}
```

## Examples

### Tiles

```rust
use crate::ui::react95::progress_bar::ProgressBar;
use incular::prelude::*;

pub fn tiles() -> Widget {
    ProgressBar::new("Installing", 0.7).tiles().into()
}
```

## ui/react95/progress_bar.rs

```rust
//! A sunken progress bar, filled smoothly or in tiles.

use super::{
    super::theme::Theme,
    classic::{BEVEL, Classic, Edge, bevel},
};
use incular::{config::StackFit, prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug)]
pub struct ProgressBar {
    label: String,
    fraction: f32,
    tiles: bool,
}

impl ProgressBar {
    /// `fraction` is clamped to 0 to 1; NaN counts as 0. `label` names the
    /// task for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, fraction: f32) -> Self {
        Self {
            label: label.into(),
            fraction: if fraction.is_nan() {
                0.0
            } else {
                fraction.clamp(0.0, 1.0)
            },
            tiles: false,
        }
    }

    /// Fills up tile by tile, without the number.
    #[must_use]
    pub fn tiles(mut self) -> Self {
        self.tiles = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 32.0;
        let classic = Classic::of(theme);
        let (fraction, tiled) = (self.fraction, self.tiles);
        let percent = f64::from((fraction * 100.0).round());
        let text = format!("{percent}%");
        let spoken = text.clone();
        let inside = LayoutBuilder::new(move |_, constraints| {
            let width = constraints.max_width();
            if tiled {
                tiles(&classic, fraction, width)
            } else {
                filled(&classic, fraction, width, &text)
            }
        });
        let bar = bevel(
            &classic,
            Edge::Field,
            classic.canvas,
            SizedBox::new()
                .height(2.0f32.mul_add(-BEVEL, HEIGHT))
                .child(inside),
        );
        Semantics::new(ExcludeSemantics::new(bar))
            .role(SemanticRole::ProgressBar)
            .label(self.label.clone())
            .value(spoken)
            .numeric_range(0.0, 100.0)
            .numeric_value(percent)
            .into()
    }
}

/// The number is there twice, so that it changes colour where the bar is.
fn filled(classic: &Classic, fraction: f32, width: f32, text: &str) -> Widget {
    let number =
        |color: Color| Center::new(Text::new(text).style(Theme::text(color)).max_lines(Some(1)));
    let bar = Stack::new([
        Widget::from(Container::new().color(classic.title)),
        Positioned::new(number(classic.title_text))
            .left(0.0)
            .top(0.0)
            .bottom(0.0)
            .width(width)
            .into(),
    ])
    .fit(StackFit::Expand);
    Stack::new([
        Widget::from(number(classic.text)),
        Positioned::new(bar)
            .left(0.0)
            .top(0.0)
            .bottom(0.0)
            .width(width * fraction)
            .into(),
    ])
    .fit(StackFit::Expand)
    .into()
}

fn tiles(classic: &Classic, fraction: f32, width: f32) -> Widget {
    const TILE: f32 = 15.0;
    const GAP: f32 = 2.0;
    let filled = (width * fraction / (TILE + GAP)).round();
    let tiles = (0..u16::MAX)
        .take_while(|index| f32::from(*index) < filled)
        .map(|_| Container::new().width(TILE).color(classic.title));
    let row = Row::new(tiles)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(GAP);
    Padding::new(EdgeInsets::all(GAP), row).into()
}

impl From<ProgressBar> for Widget {
    fn from(value: ProgressBar) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
