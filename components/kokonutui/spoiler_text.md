# Spoiler text

Words hidden under a shimmer until they are pressed.

```sh
cargo incular add kokonutui/spoiler_text
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{kokonutui::spoiler_text::SpoilerText, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |shown, context: &BuildContext<'_>| {
            let color = Theme::of(context).foreground;
            Column::new([
                Text::new("The one who took the spoons was")
                    .style(Theme::text(color))
                    .into(),
                Widget::from(
                    SpoilerText::new("the magpie from the first chapter", shown.clone())
                        .style(Theme::title(color)),
                ),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0)
            .into()
        },
    )
}
```

## ui/kokonutui/spoiler_text.rs

```rust
//! Words hidden under a shimmer until they are pressed.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::{Looping, glide},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

/// Assistive technology does not read the words until they are shown.
#[derive(Clone)]
pub struct SpoilerText {
    text: String,
    shown: Signal<bool>,
    style: Option<TextStyle>,
}

impl SpoilerText {
    #[must_use]
    pub fn new(text: impl Into<String>, shown: Signal<bool>) -> Self {
        Self {
            text: text.into(),
            shown,
            style: None,
        }
    }

    /// Defaults to the text of the theme.
    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let shown = self.shown.get();
        let text = Text::new(self.text.clone()).style(
            self.style
                .clone()
                .unwrap_or_else(|| Theme::text(theme.foreground)),
        );
        let (goal, color) = (if shown { 1.0 } else { 0.0 }, theme.foreground);
        let layers = glide(goal, goal, Duration::from_millis(500), move |part: f32| {
            let words = Opacity::new(part, text.clone());
            if part >= 1.0 {
                return words.into();
            }
            let dust = Looping::new(Duration::from_secs(6), move |phase| {
                filling(Dust { phase, part, color }, draw)
            });
            Stack::new([Widget::from(words), Positioned::fill(dust).into()]).into()
        });
        if shown {
            return Semantics::new(ExcludeSemantics::new(layers))
                .label(self.text.clone())
                .live_region(true)
                .into();
        }
        let show = self.shown.clone();
        Pressable::new("Show the hidden text", move |_, _| {
            ExcludeSemantics::new(layers.clone()).into()
        })
        .radius(4.0)
        .on_press(move || {
            show.set(true);
        })
        .into()
    }
}

#[derive(PartialEq)]
struct Dust {
    phase: f32,
    /// How much of the text is shown.
    part: f32,
    color: Color,
}

fn draw(dust: &Dust, canvas: &mut Canvas, size: Size) {
    /// The room that a speck has.
    const CELL: f32 = 4.0;
    const MOST: u16 = 6000;
    let columns = (size.width / CELL).ceil().max(1.0);
    for index in 0..MOST {
        let row = (f32::from(index) / columns).floor();
        if row * CELL >= size.height {
            break;
        }
        let column = row.mul_add(-columns, f32::from(index));
        let [one, two, three] = [0x13, 0x59, 0xa7].map(|salt| scatter(index ^ salt));
        let turn = dust.phase.mul_add((two * 4.0).floor() + 1.0, one) * TAU;
        // They fly off to the sides when the text comes.
        let away = dust.part * (three - 0.5) * 40.0;
        let at = Offset::new(
            turn.cos().mul_add(1.6, (column + one) * CELL) + away,
            turn.sin().mul_add(1.6, (row + two) * CELL),
        );
        let light = turn.sin().mul_add(0.35, 0.55) * (1.0 - dust.part);
        let speck = Rect::from_origin_size(at, Size::new(1.4, 1.4));
        canvas.draw_rect(speck, &Paint::new().color(fade(dust.color, light)));
    }
}

impl From<SpoilerText> for Widget {
    fn from(value: SpoilerText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
