# Shipping

How much is missing for free shipping.

```sh
cargo incular add wigggle/shipping
```

- Works with incular 0.1.6
- Also adds: button, motion, theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::shipping::Shipping;
use incular::prelude::*;

pub fn preview() -> Widget {
    Shipping::new(32.0, 50.0, |amount| format!("€{amount:.0}"))
        .action("Keep shopping", || {})
        .into()
}
```

## Examples

### Reached

```rust
use crate::ui::wigggle::shipping::Shipping;
use incular::prelude::*;

pub fn reached() -> Widget {
    Shipping::new(58.0, 50.0, |amount| format!("€{amount:.0}"))
        .action("Check out", || {})
        .into()
}
```

## ui/wigggle/shipping.rs

```rust
//! How much is missing for free shipping.

use super::{
    super::{button::Button, motion::glide, theme::Theme},
    tile::{Shape, digits, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

type Write = Rc<dyn Fn(f32) -> String>;

/// `total` and `aim` are amounts of money.
#[derive(Clone)]
pub struct Shipping {
    total: f32,
    aim: f32,
    write: Write,
    action: Option<(String, Rc<dyn Fn()>)>,
}

impl Shipping {
    /// `write` makes the text of an amount, such as `€12`.
    #[must_use]
    pub fn new(total: f32, aim: f32, write: impl Fn(f32) -> String + 'static) -> Self {
        Self {
            total,
            aim,
            write: Rc::new(write),
            action: None,
        }
    }

    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const HIGH: f32 = 10.0;
        let share = (self.total / self.aim.max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);
        let left = (self.aim - self.total).max(0.0);
        let there = left == 0.0;
        let (title, note) = if there {
            ("Free shipping".to_owned(), "It is on us.".to_owned())
        } else {
            let left = (self.write)(left);
            (format!("{left} to go"), "until shipping is free".to_owned())
        };
        let color = theme.primary;
        let round = BorderRadius::circular(HIGH / 2.0);
        let fill = glide(share, share, Duration::from_millis(400), move |share| {
            let fill =
                Container::new().decoration(BoxDecoration::new().color(color).border_radius(round));
            FractionallySizedBox::new(fill)
                .width_factor(share)
                .height_factor(1.0)
                .alignment(Alignment::CENTER_LEFT)
                .into()
        });
        let bar = Container::new()
            .height(HIGH)
            .decoration(BoxDecoration::new().color(theme.muted).border_radius(round))
            .child(fill);
        let amounts = format!("{} of {}", (self.write)(self.total), (self.write)(self.aim));
        let bar = Semantics::new(ExcludeSemantics::new(bar))
            .role(SemanticRole::ProgressBar)
            .label("Free shipping")
            .value(amounts.clone());
        let mut parts = vec![
            Text::new(title)
                .style(digits(theme.card_foreground, 24.0))
                .into(),
            Text::new(note)
                .style(Theme::text(theme.muted_foreground))
                .into(),
            Widget::from(Spacer::new()),
            bar.into(),
            SizedBox::new().height(8.0).into(),
        ];
        let amounts = Text::new(amounts).style(Theme::small(theme.muted_foreground));
        let mut low = vec![Widget::from(Expanded::new(amounts))];
        low.extend(
            self.action
                .clone()
                .map(|(label, on_press)| Button::new(label).on_press(move || on_press()).into()),
        );
        parts.push(Row::new(low).into());
        let content = Column::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }
}

impl From<Shipping> for Widget {
    fn from(value: Shipping) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
