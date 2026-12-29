# Cutout card

A card with a corner cut out, in which a button sits.

```sh
cargo incular add cult/cutout_card
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{
    cult::cutout_card::CutoutCard, icon::{Glyph, icon},
    pressable::Pressable, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let words = Builder::new(|context| {
        let theme = Theme::of(context);
        let words = Column::new([
            Text::new("Night train").style(Theme::title(theme.card_foreground)),
            Text::new("Fall asleep in one city and wake up in another.")
                .style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        Container::new()
            .width(280.0)
            .height(180.0)
            .padding(EdgeInsets::all(20.0))
            .child(Align::new(Alignment::TOP_LEFT, words))
            .into()
    });
    let go = Pressable::new("Open night train", |theme, state| {
        let color = if state.hovered {
            theme.primary
        } else {
            theme.foreground
        };
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(Center::new(icon(
                Glyph::ChevronRight,
                20.0,
                theme.background,
            )))
            .into()
    })
    .radius(24.0)
    .on_press(|| {});
    CutoutCard::new(words, go).into()
}
```

## ui/cult/cutout_card.rs

```rust
//! A card with a corner cut out, in which a button sits.

use super::super::{
    drawing::{behind, stroke},
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::FRAC_PI_2, sync::Arc};

const RADIUS: f32 = 20.0;

/// As large as its child.
#[derive(Clone)]
pub struct CutoutCard {
    child: Widget,
    corner: Widget,
    cut: Size,
}

impl CutoutCard {
    /// `corner` goes into the corner at the bottom right.
    #[must_use]
    pub fn new(child: impl Into<Widget>, corner: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            corner: corner.into(),
            cut: Size::new(56.0, 56.0),
        }
    }

    /// The size of what is cut out. Defaults to 56 by 56.
    #[must_use]
    pub fn cut(mut self, width: f32, height: f32) -> Self {
        self.cut = Size::new(width, height);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// The space between the button and the card around it.
        const GAP: f32 = 8.0;
        let shape = Shape {
            cut: self.cut,
            color: theme.card,
            line: theme.border,
        };
        let corner = SizedBox::new()
            .width(self.cut.width - GAP)
            .height(self.cut.height - GAP)
            .child(self.corner.clone());
        Stack::new([
            behind(self.child.clone(), shape, draw),
            Positioned::new(corner).right(0.0).bottom(0.0).into(),
        ])
        .clip_behavior(Clip::None)
        .into()
    }
}

#[derive(PartialEq)]
struct Shape {
    cut: Size,
    color: Color,
    line: Color,
}

/// The outline of a card of `size` without its corner.
fn outline(size: Size, cut: Size) -> Path {
    let radius = RADIUS.min(size.height / 4.0).min(size.width / 4.0);
    let round = |x: f32, y: f32| {
        Rect::from_origin_size(
            Offset::new(x - radius, y - radius),
            Size::new(2.0 * radius, 2.0 * radius),
        )
    };
    let (left, top) = (size.width - cut.width, size.height - cut.height);
    let mut path = Path::builder();
    path.move_to(Offset::new(0.0, radius));
    path.arc_to(round(radius, radius), 2.0 * FRAC_PI_2, FRAC_PI_2, false);
    path.arc_to(
        round(size.width - radius, radius),
        3.0 * FRAC_PI_2,
        FRAC_PI_2,
        false,
    );
    path.arc_to(
        round(size.width - radius, top - radius),
        0.0,
        FRAC_PI_2,
        false,
    );
    // The corner within turns the other way.
    path.arc_to(
        round(left + radius, top + radius),
        3.0 * FRAC_PI_2,
        -FRAC_PI_2,
        false,
    );
    path.arc_to(
        round(left - radius, size.height - radius),
        0.0,
        FRAC_PI_2,
        false,
    );
    path.arc_to(
        round(radius, size.height - radius),
        FRAC_PI_2,
        FRAC_PI_2,
        false,
    );
    path.close();
    path.build()
}

fn draw(shape: &Shape, canvas: &mut Canvas, size: Size) {
    let path = Arc::new(outline(size, shape.cut));
    canvas.draw_path(
        path.clone(),
        &Paint::new().color(shape.color),
        FillRule::NonZero,
    );
    canvas.draw_path(path, &stroke(shape.line, 1.0), FillRule::NonZero);
}

impl From<CutoutCard> for Widget {
    fn from(value: CutoutCard) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
