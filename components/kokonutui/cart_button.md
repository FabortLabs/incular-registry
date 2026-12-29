# Cart button

Adds to the cart, and turns into a stepper once something is in it.

```sh
cargo incular add kokonutui/cart_button
```

- Works with incular 0.1.6
- Also adds: button, icon, theme

## Usage

```rust
use crate::ui::kokonutui::cart_button::CartButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(0)
}

fn example(quantity: u32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(quantity),
        |quantity, _| {
            CartButton::new("Lemon tart", quantity.clone())
                .most(6)
                .into()
        },
    )
}
```

## Examples

### In the cart

```rust
use crate::ui::kokonutui::cart_button::CartButton;
use incular::prelude::*;

pub fn in_the_cart() -> Widget {
    example(2)
}

fn example(quantity: u32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(quantity),
        |quantity, _| {
            CartButton::new("Lemon tart", quantity.clone())
                .most(6)
                .into()
        },
    )
}
```

## ui/kokonutui/cart_button.rs

```rust
//! Adds to the cart, and turns into a stepper once something is in it.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, KeyedSubtree, ValueKey},
};
use std::time::Duration;

#[derive(Clone)]
pub struct CartButton {
    name: String,
    quantity: Signal<u32>,
    most: u32,
}

impl CartButton {
    /// `name` is what is bought.
    #[must_use]
    pub fn new(name: impl Into<String>, quantity: Signal<u32>) -> Self {
        Self {
            name: name.into(),
            quantity,
            most: 99,
        }
    }

    /// Defaults to 99.
    #[must_use]
    pub const fn most(mut self, most: u32) -> Self {
        self.most = most;
        self
    }

    fn step(&self, label: String, glyph: Glyph, to: Option<u32>) -> Widget {
        let quantity = self.quantity.clone();
        Button::icon(label, move |color| icon(glyph, 14.0, color))
            .variant(ButtonVariant::Ghost)
            .enabled(to.is_some())
            .on_press(move || {
                if let Some(to) = to {
                    quantity.set(to);
                }
            })
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let count = self.quantity.get();
        let quick = Duration::from_millis(250);
        let inside: Widget = if count == 0 {
            let quantity = self.quantity.clone();
            Button::new("Add to cart")
                .on_press(move || {
                    quantity.set(1);
                })
                .into()
        } else {
            let less = format!("Less {}", self.name);
            let more = format!("More {}", self.name);
            let number = Text::new(count.to_string()).style(Theme::label(theme.foreground));
            let number = Semantics::new(number).live_region(true);
            let number = SizedBox::new()
                .width(28.0)
                .child(Center::new(number).height_factor(1.0));
            let steps = Row::new([
                self.step(less, Glyph::Minus, count.checked_sub(1)),
                number.into(),
                self.step(more, Glyph::Plus, (count < self.most).then_some(count + 1)),
            ])
            .main_axis_size(MainAxisSize::Min);
            Container::new()
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(1.0, theme.input))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(steps)
                .into()
        };
        let inside = KeyedSubtree::new(ValueKey::new(count == 0), inside);
        AnimatedSize::new(quick, inside).into()
    }
}

impl From<CartButton> for Widget {
    fn from(value: CartButton) -> Self {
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
