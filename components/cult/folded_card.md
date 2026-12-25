# Folded card

A card with a corner folded over, which unfolds a little under the pointer.

```sh
cargo incular add cult/folded_card
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/hovering, motion, theme

## Usage

```rust
use crate::ui::{cult::folded_card::FoldedCard, theme::{Theme, hex}};
use incular::prelude::*;

fn words(color: Option<Color>) -> Widget {
    let text = Builder::new(move |context| {
        let theme = Theme::of(context);
        let color = color.unwrap_or(theme.card_foreground);
        Column::new([
            Text::new("Buy bread").style(Theme::title(color)),
            Text::new("And ask about the oven.").style(Theme::text(color)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    });
    Container::new()
        .width(220.0)
        .height(140.0)
        .padding(EdgeInsets::all(20.0))
        .child(Align::new(Alignment::BOTTOM_LEFT, text))
        .into()
}

pub fn preview() -> Widget {
    FoldedCard::new(words(None)).into()
}

/// Colour
pub fn color() -> Widget {
    FoldedCard::new(words(Some(hex(0x42_20_06))))
        .color(hex(0xfe_f0_8a))
        .fold(44.0)
        .into()
}
```

## Examples

### Colour

```rust
use crate::ui::{cult::folded_card::FoldedCard, theme::{Theme, hex}};
use incular::prelude::*;

fn words(color: Option<Color>) -> Widget {
    let text = Builder::new(move |context| {
        let theme = Theme::of(context);
        let color = color.unwrap_or(theme.card_foreground);
        Column::new([
            Text::new("Buy bread").style(Theme::title(color)),
            Text::new("And ask about the oven.").style(Theme::text(color)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    });
    Container::new()
        .width(220.0)
        .height(140.0)
        .padding(EdgeInsets::all(20.0))
        .child(Align::new(Alignment::BOTTOM_LEFT, text))
        .into()
}

pub fn color() -> Widget {
    FoldedCard::new(words(Some(hex(0x42_20_06))))
        .color(hex(0xfe_f0_8a))
        .fold(44.0)
        .into()
}
```

## ui/cult/folded_card.rs

```rust
//! A card with a corner folded over, which unfolds a little under the pointer.

use super::super::{
    drawing::{behind, fade, readable, stroke},
    fancy::hovering::hovering,
    motion::glide,
    theme::Theme,
};
use incular::prelude::*;
use std::{sync::Arc, time::Duration};

/// As large as its child.
#[derive(Clone)]
pub struct FoldedCard {
    child: Widget,
    fold: f32,
    color: Option<Color>,
}

impl FoldedCard {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            fold: 32.0,
            color: None,
        }
    }

    /// The size of the fold. Defaults to 32.
    #[must_use]
    pub fn fold(mut self, fold: f32) -> Self {
        self.fold = fold;
        self
    }

    /// The colour of the paper. The default is that of cards. Choose one on
    /// which the text of the theme can be read.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Paper {
    fold: f32,
    color: Color,
    line: Color,
}

fn draw(paper: &Paper, canvas: &mut Canvas, size: Size) {
    let fold = paper.fold.min(size.width).min(size.height);
    let (from, to) = (
        Offset::new(size.width - fold, 0.0),
        Offset::new(size.width, fold),
    );
    let shape = |points: [Offset; 5]| {
        let mut path = Path::builder();
        path.add_polygon(&points, true);
        Arc::new(path.build())
    };
    let sheet = shape([
        Offset::ZERO,
        from,
        to,
        Offset::new(size.width, size.height),
        Offset::new(0.0, size.height),
    ]);
    canvas.draw_path(
        sheet.clone(),
        &Paint::new().color(paper.color),
        FillRule::NonZero,
    );
    canvas.draw_path(sheet, &stroke(paper.line, 1.0), FillRule::NonZero);
    // The back of the paper, and the shadow that it casts.
    let tip = Offset::new(size.width - fold, fold);
    let under = Offset::new(size.width - fold - 3.0, fold + 4.0);
    let shadow = shape([from, to, to, under, under]);
    canvas.draw_path(
        shadow,
        &Paint::new().color(fade(Color::BLACK, 0.12)),
        FillRule::NonZero,
    );
    let back = shape([from, to, to, tip, tip]);
    let dim = paper.color.lerp_unclamped(paper.line, 0.6);
    canvas.draw_path(back.clone(), &Paint::new().color(dim), FillRule::NonZero);
    canvas.draw_path(back, &stroke(paper.line, 1.0), FillRule::NonZero);
}

impl From<FoldedCard> for Widget {
    fn from(value: FoldedCard) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let (own, color) = (value.clone(), value.color.unwrap_or(theme.card));
            let line = color.lerp_unclamped(readable(color), 0.18);
            hovering(move |changes| {
                let away = changes.is_multiple_of(2);
                let fold = if away { own.fold } else { own.fold * 0.6 };
                let child = own.child.clone();
                glide(fold, fold, Duration::from_millis(200), move |fold| {
                    behind(child.clone(), Paper { fold, color, line }, draw)
                })
            })
        })
        .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
