# Product card

Something for sale: its picture, price, a heart to keep it and a button to buy it.

```sh
cargo incular add uilayouts/product_card
```

- Works with incular 0.1.6
- Also adds: button, drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::product_card::ProductCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(300.0, 200.0),
        GradientStops::even(&[hex(0xfe_d7_aa), hex(0xf9_73_17)]),
    );
    let card = ProductCard::new(
        "Harbour lamp",
        "€48",
        "Brass, with two metres of cord.",
        Container::new().background(light),
        Signal::new(true),
        || {},
    );
    SizedBox::new().width(300.0).child(card).into()
}
```

## ui/uilayouts/product_card.rs

```rust
//! Something for sale: its picture, price, a heart to keep it and a button to
//! buy it.

use super::super::{
    button::Button,
    drawing::{drawing, stroke},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{rc::Rc, time::Duration};

/// Whether it is kept is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ProductCard {
    name: String,
    price: String,
    text: String,
    picture: Widget,
    kept: Signal<bool>,
    on_buy: Rc<dyn Fn()>,
}

impl ProductCard {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        price: impl Into<String>,
        text: impl Into<String>,
        picture: impl Into<Widget>,
        kept: Signal<bool>,
        on_buy: impl Fn() + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            price: price.into(),
            text: text.into(),
            picture: picture.into(),
            kept,
            on_buy: Rc::new(on_buy),
        }
    }

    fn heart(&self, theme: &Theme) -> Widget {
        let kept = self.kept.get();
        let signal = self.kept.clone();
        let (back, line) = (theme.background, theme.foreground);
        let color = theme.destructive;
        Pressable::new(format!("Keep {}", self.name), move |_, _| {
            let to = if kept { 1.0 } else { 0.0 };
            let heart = glide(to, to, Duration::from_millis(200), move |part| {
                // Larger in the middle of the change.
                let grown = (part * std::f32::consts::PI).sin().mul_add(0.25, 1.0);
                let heart = drawing(Size::new(20.0, 20.0), (part, color, line), heart);
                Transform::scale(grown, heart)
                    .alignment(Alignment::CENTER)
                    .into()
            });
            Container::new()
                .width(36.0)
                .height(36.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(back)
                        .border_radius(BorderRadius::circular(18.0)),
                )
                .child(heart)
                .into()
        })
        .radius(18.0)
        .semantics(move |semantics| semantics.toggled(kept))
        .on_press(move || {
            signal.set(!kept);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let picture = SizedBox::new()
            .width(f32::INFINITY)
            .height(200.0)
            .child(ClipRRect::new(theme.radius * 1.5, self.picture.clone()));
        let picture = Stack::new([
            Widget::from(picture),
            Positioned::new(self.heart(theme))
                .top(10.0)
                .right(10.0)
                .into(),
        ]);
        let title = Theme::title(theme.card_foreground);
        let name = Text::new(self.name.clone())
            .style(title.clone())
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let price = Text::new(self.price.clone()).style(title);
        let head = Row::new([Widget::from(Expanded::new(name)), price.into()]).spacing(12.0);
        let buy = self.on_buy.clone();
        let words = Column::new([
            Widget::from(head),
            Text::new(self.text.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
            SizedBox::new().height(8.0).into(),
            Button::new("Add to cart").on_press(move || buy()).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0);
        let parts = Column::new([
            Widget::from(picture),
            Padding::new(EdgeInsets::all(12.0), words).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts)
            .into()
    }
}

/// A heart, filled as much as the first value says in the second's colour.
fn heart((part, color, line): &(f32, Color, Color), canvas: &mut Canvas, size: Size) {
    let at = |x: f32, y: f32| Offset::new(x / 24.0 * size.width, y / 24.0 * size.height);
    let mut path = PathBuilder::default();
    path.move_to(at(12.0, 20.5))
        .cubic_to(at(4.0, 14.5), at(2.0, 11.0), at(2.0, 8.0))
        .cubic_to(at(2.0, 2.6), at(9.3, 1.6), at(12.0, 6.6))
        .cubic_to(at(14.7, 1.6), at(22.0, 2.6), at(22.0, 8.0))
        .cubic_to(at(22.0, 11.0), at(20.0, 14.5), at(12.0, 20.5))
        .close();
    let path: std::sync::Arc<_> = path.build().into();
    let fill = super::super::drawing::fade(*color, *part);
    canvas.draw_path(path.clone(), &Paint::new().color(fill), FillRule::NonZero);
    let edge = super::super::theme::mix(*color, *line, if *part > 0.5 { 0 } else { 100 });
    canvas.draw_path(path, &stroke(edge, 1.6), FillRule::NonZero);
}

impl From<ProductCard> for Widget {
    fn from(value: ProductCard) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
