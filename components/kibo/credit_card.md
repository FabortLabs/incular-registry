# Credit card

A payment card that turns over when pressed.

```sh
cargo incular add kibo/credit_card
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::kibo::credit_card::{CreditCard, Details};
use incular::prelude::*;

pub fn preview() -> Widget {
    CreditCard::new(Details {
        issuer: "Example Bank".into(),
        number: "•••• •••• •••• 4242".into(),
        holder: "Ada Lovelace".into(),
        expiry: "12/30".into(),
        code: "123".into(),
    })
    .into()
}
```

## ui/kibo/credit_card.rs

```rust
//! A payment card that turns over when pressed.

use super::super::{
    drawing::{drawing, stroke},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{painting::GradientStops, painting::LinearGradient, prelude::*};
use std::time::Duration;

/// What a [`CreditCard`] shows. Pass only digits the person may see.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Details {
    /// The bank or the name of the product.
    pub issuer: String,
    /// Such as `•••• •••• •••• 4242`.
    pub number: String,
    pub holder: String,
    pub expiry: String,
    /// The security code, on the back.
    pub code: String,
}

#[derive(Clone, Debug)]
pub struct CreditCard {
    details: Details,
    colors: [Color; 2],
}

const SIZE: Size = Size {
    width: 340.0,
    height: 214.0,
};

impl CreditCard {
    #[must_use]
    pub fn new(details: Details) -> Self {
        Self {
            details,
            colors: [hex(0x31_2e_81), hex(0x0f_17_2a)],
        }
    }

    /// The colours of the card, from corner to corner. The text is white.
    #[must_use]
    pub fn colors(mut self, from: Color, to: Color) -> Self {
        self.colors = [from, to];
        self
    }

    fn face(&self, content: Widget) -> Widget {
        let stops = GradientStops::from_colors(&self.colors, None);
        let mut decoration = BoxDecoration::new()
            .color(self.colors[0])
            .border_radius(BorderRadius::circular(14.0))
            .box_shadow(Theme::elevation());
        if let Ok(stops) = stops {
            let end = Offset::new(SIZE.width, SIZE.height);
            decoration = decoration.gradient(LinearGradient::new(Offset::ZERO, end, stops));
        }
        Container::new()
            .width(SIZE.width)
            .height(SIZE.height)
            .decoration(decoration)
            .child(content)
            .into()
    }

    fn front(&self) -> Widget {
        let Details {
            issuer,
            number,
            holder,
            expiry,
            ..
        } = &self.details;
        let caption = |label: &str, value: &str| {
            Column::new([
                Text::new(label).style(Theme::small(MUTED).font_size(10.0)),
                Text::new(value).style(Theme::label(Color::WHITE)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
        };
        let content = Column::new([
            Text::new(issuer.clone())
                .style(Theme::title(Color::WHITE))
                .into(),
            drawing(Size::new(40.0, 30.0), (), |(), canvas, size| {
                chip(canvas, size);
            }),
            Text::new(number.clone())
                .style(
                    Theme::title(Color::WHITE)
                        .font_size(20.0)
                        .letter_spacing(1.5),
                )
                .max_lines(Some(1))
                .into(),
            Widget::from(
                Row::new([
                    Expanded::new(caption("Card holder", holder)).into(),
                    Widget::from(caption("Expires", expiry)),
                ])
                .spacing(16.0),
            ),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        self.face(Padding::new(EdgeInsets::all(20.0), content).into())
    }

    fn back(&self) -> Widget {
        let code = Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .alignment(Alignment::CENTER_RIGHT)
            .decoration(
                BoxDecoration::new()
                    .color(Color::WHITE)
                    .border_radius(BorderRadius::circular(4.0)),
            )
            .child(Text::new(self.details.code.clone()).style(Theme::label(Color::BLACK).italic()));
        let content = Column::new([
            Widget::from(Container::new().height(44.0).color(Color::BLACK)),
            Padding::new(EdgeInsets::symmetric(20.0, 20.0), code).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        self.face(Padding::new(EdgeInsets::only(0.0, 24.0, 0.0, 0.0), content).into())
    }

    fn build(&self, turned: &Signal<bool>) -> Widget {
        let Details {
            issuer,
            number,
            holder,
            expiry,
            code,
        } = &self.details;
        let back = turned.get();
        let label = if back {
            format!("{issuer} card, back, security code {code}")
        } else {
            format!("{issuer} card {number}, {holder}, expires {expiry}")
        };
        let faces = [self.front(), self.back()];
        let turn = turned.clone();
        Pressable::new(label, move |_, _| {
            let faces = faces.clone();
            let target = f32::from(u8::from(back));
            glide(target, target, Duration::from_millis(400), move |turn| {
                // Narrow at the middle of the turn, where the sides change.
                let width = turn.mul_add(-2.0, 1.0).abs().max(0.01);
                let [front, back] = &faces;
                let face = if turn < 0.5 { front } else { back };
                Transform::scale_non_uniform(width, 1.0, face.clone())
                    .alignment(Alignment::CENTER)
                    .into()
            })
        })
        .radius(14.0)
        .on_press(move || {
            turn.set(!turn.get_untracked());
        })
        .into()
    }
}

/// White that is easier on the eye, and still clear on a dark card.
const MUTED: Color = hex(0xcb_d5_e1);

fn chip(canvas: &mut Canvas, size: Size) {
    let gold = Paint::new().color(hex(0xe5_c0_7b));
    canvas.draw_rrect(
        RRect::uniform(Rect::from_origin_size(Offset::ZERO, size), 6.0),
        &gold,
    );
    let line = stroke(hex(0x8a_6d_3b), 1.0);
    let (third, middle) = (size.width / 3.0, size.height / 2.0);
    for x in [third, third * 2.0] {
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &line);
    }
    for x in [0.0, third * 2.0] {
        canvas.draw_line(
            Offset::new(x, middle),
            Offset::new(x + third, middle),
            &line,
        );
    }
}

impl From<CreditCard> for Widget {
    fn from(value: CreditCard) -> Self {
        Self::with_mounted_value(|| Signal::new(false), move |turned, _| value.build(turned))
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
