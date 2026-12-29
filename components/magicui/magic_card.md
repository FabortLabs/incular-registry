# Magic card

A card whose border and surface light up around the pointer.

```sh
cargo incular add magicui/magic_card
```

- Works with incular 0.1.6
- Also adds: drawing, pointer, theme

## Usage

```rust
use crate::ui::{magicui::magic_card::MagicCard, theme::Theme};
use incular::prelude::*;

fn text(title: &str, text: &str) -> Widget {
    let (title, text) = (title.to_owned(), text.to_owned());
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Column::new([
            Text::new(title.clone()).style(Theme::title(theme.foreground)),
            Text::new(text.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let card = MagicCard::new(text("Magic", "Move the pointer over this card."));
    SizedBox::new().width(320.0).child(card).into()
}
```

## Examples

### Colours

```rust
use crate::ui::{magicui::magic_card::MagicCard, theme::{Theme, hex}};
use incular::prelude::*;

fn text(title: &str, text: &str) -> Widget {
    let (title, text) = (title.to_owned(), text.to_owned());
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Column::new([
            Text::new(title.clone()).style(Theme::title(theme.foreground)),
            Text::new(text.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    })
    .into()
}

pub fn colors() -> Widget {
    let card = MagicCard::new(text("Seaside", "The light can have other colours."))
        .colors(hex(0x22_d3_ee), hex(0x25_63_eb))
        .radius(140.0)
        .padding(32.0);
    SizedBox::new().width(320.0).child(card).into()
}
```

## ui/magicui/magic_card.rs

```rust
//! A card whose border and surface light up around the pointer.

use super::super::{
    drawing::{behind, bounds, fade},
    pointer::following,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};

#[derive(Clone)]
pub struct MagicCard {
    child: Widget,
    radius: f32,
    colors: [Color; 2],
    padding: f32,
}

impl MagicCard {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            radius: 200.0,
            colors: [hex(0x9e_7a_ff), hex(0xfe_8b_bb)],
            padding: 24.0,
        }
    }

    /// How far the light reaches.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The colours of the lit border, from the pointer outwards.
    #[must_use]
    pub fn colors(mut self, near: Color, far: Color) -> Self {
        self.colors = [near, far];
        self
    }

    /// The space around the child.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
}

#[derive(PartialEq)]
struct Surface {
    pointer: Option<Offset>,
    reach: f32,
    colors: [Color; 2],
    card: Color,
    border: Color,
    corner: f32,
}

fn draw(surface: &Surface, canvas: &mut Canvas, size: Size) {
    let shape = |inset: f32| RRect::uniform(bounds(size, inset), surface.corner - inset);
    canvas.draw_rrect(shape(0.0), &Paint::new().color(surface.border));
    let [near, far] = surface.colors;
    let light = |stops: &[Color], at: Offset| {
        Paint::new().brush(RadialGradient::new(
            at,
            surface.reach,
            GradientStops::even(stops),
        ))
    };
    if let Some(at) = surface.pointer {
        canvas.draw_rrect(shape(0.0), &light(&[near, far, fade(far, 0.0)], at));
    }
    canvas.draw_rrect(shape(1.0), &Paint::new().color(surface.card));
    if let Some(at) = surface.pointer {
        let glow = [fade(near, 0.14), fade(near, 0.0)];
        canvas.draw_rrect(shape(1.0), &light(&glow, at));
    }
}

impl From<MagicCard> for Widget {
    fn from(value: MagicCard) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let content: Self =
                Padding::new(EdgeInsets::all(value.padding), value.child.clone()).into();
            let (reach, colors) = (value.radius, value.colors);
            following(move |pointer| {
                let surface = Surface {
                    pointer,
                    reach,
                    colors,
                    card: theme.card,
                    border: theme.border,
                    corner: theme.radius + 4.0,
                };
                behind(content.clone(), surface, draw)
            })
        })
        .into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
