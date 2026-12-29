# Organic card

A card with a tongue below it, where the arrow has its own room.

```sh
cargo incular add cult/organic_card
```

- Works with incular 0.1.6
- Also adds: drawing, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::cult::organic_card::OrganicCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    card().into()
}

fn card() -> OrganicCard {
    let text = "How a small team mapped every path on the island in one summer.";
    OrganicCard::new("Story", "Walking the whole coast", text, || {})
}
```

## Examples

### Picture

```rust
use crate::ui::{
    cult::{organic_card::OrganicCard, section_band::{BandShape, SectionBand}},
    theme::hex,
};
use incular::prelude::*;

pub fn picture() -> Widget {
    let hills = SectionBand::new(BandShape::Waves(2))
        .height(80.0)
        .color(hex(0x7c_5e_3c));
    let picture = Container::new()
        .color(hex(0xf7_d9_a8))
        .child(Align::new(Alignment::BOTTOM_CENTER, hills));
    card().picture(picture).into()
}

fn card() -> OrganicCard {
    let text = "How a small team mapped every path on the island in one summer.";
    OrganicCard::new("Story", "Walking the whole coast", text, || {})
}
```

## ui/cult/organic_card.rs

```rust
//! A card with a tongue below it, where the arrow has its own room.

use super::super::{
    drawing::filling,
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc, time::Duration};

/// Fills its width. The tongue draws back under the pointer.
#[derive(Clone)]
pub struct OrganicCard {
    eyebrow: String,
    title: String,
    text: String,
    more: String,
    picture: Option<Widget>,
    on_press: Rc<dyn Fn()>,
}

impl OrganicCard {
    #[must_use]
    pub fn new(
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        text: impl Into<String>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            eyebrow: eyebrow.into(),
            title: title.into(),
            text: text.into(),
            more: "Read more".into(),
            picture: None,
            on_press: Rc::new(on_press),
        }
    }

    /// The words on the tongue.
    #[must_use]
    pub fn more(mut self, more: impl Into<String>) -> Self {
        self.more = more.into();
        self
    }

    /// Fills the width of the card, 150 high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn body(&self, theme: &Theme) -> Widget {
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.picture.clone().map(|picture| {
            let picture = SizedBox::new().height(150.0).child(picture);
            let picture = ClipRRect::new(8.0, picture);
            Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 10.0), picture).into()
        }));
        let eyebrow = Theme::small(theme.muted_foreground).letter_spacing(0.6);
        parts.push(Text::new(self.eyebrow.to_uppercase()).style(eyebrow).into());
        parts.push(
            Text::new(self.title.clone())
                .style(Theme::title(theme.foreground).font_size(20.0))
                .into(),
        );
        parts.push(
            Text::new(self.text.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
        );
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

const BAND: f32 = 64.0;

#[derive(PartialEq)]
struct Tongue {
    color: Color,
    /// Where it ends, as a part of the width.
    end: f32,
}

fn draw(tongue: &Tongue, canvas: &mut Canvas, size: Size) {
    const ROUND: f32 = 14.0;
    const STEP: f32 = 12.0;
    let color = Paint::new().color(tongue.color);
    // From the right edge of the step to the foot of the slope.
    let foot = (size.width * tongue.end).max(ROUND * 2.0);
    let top = foot + 26.0;
    let mut path = Path::builder();
    path.move_to(Offset::ZERO)
        .line_to(Offset::new(size.width, 0.0))
        .quadratic_to(
            Offset::new(size.width, STEP),
            Offset::new(size.width - ROUND, STEP),
        )
        .line_to(Offset::new(top + ROUND, STEP))
        .quadratic_to(Offset::new(top, STEP), Offset::new(top - 6.0, STEP + ROUND))
        .line_to(Offset::new(foot + 6.0, size.height - ROUND))
        .quadratic_to(
            Offset::new(foot, size.height),
            Offset::new(foot - ROUND, size.height),
        )
        .line_to(Offset::new(ROUND, size.height))
        .quadratic_to(
            Offset::new(0.0, size.height),
            Offset::new(0.0, size.height - ROUND),
        )
        .close();
    canvas.draw_path(Arc::new(path.build()), &color, FillRule::NonZero);
}

impl From<OrganicCard> for Widget {
    fn from(value: OrganicCard) -> Self {
        let (label, on_press) = (value.title.clone(), value.on_press.clone());
        Pressable::new(label, move |theme, state| {
            let color = theme.muted;
            let round = BorderRadius::only(
                Radius::circular(14.0),
                Radius::circular(14.0),
                Radius::ZERO,
                Radius::ZERO,
            );
            let body = Container::new()
                .padding(EdgeInsets::only(16.0, 16.0, 16.0, 4.0))
                .decoration(BoxDecoration::new().color(color).border_radius(round))
                .child(value.body(theme));
            let end = if state.hovered { 0.66 } else { 0.72 };
            let tongue = glide(end, end, Duration::from_millis(300), move |end| {
                filling(Tongue { color, end }, draw)
            });
            let grown = if state.hovered { 1.1 } else { 1.0 };
            let arrow = Container::new()
                .width(32.0)
                .height(32.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.foreground)
                        .border_radius(BorderRadius::circular(16.0)),
                )
                .child(icon(Glyph::ChevronRight, 16.0, theme.background));
            let more = Text::new(value.more.clone()).style(Theme::label(theme.foreground));
            let band = Stack::new([
                Positioned::fill(tongue).into(),
                Positioned::new(more).left(16.0).bottom(18.0).into(),
                Self::from(
                    Positioned::new(Transform::scale(grown, arrow))
                        .right(8.0)
                        .bottom(6.0),
                ),
            ]);
            Column::new([
                Self::from(body),
                SizedBox::new().height(BAND).child(band).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
        })
        .radius(14.0)
        .on_press(move || on_press())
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
