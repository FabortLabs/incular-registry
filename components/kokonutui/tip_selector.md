# Tip selector

How much to give on top of a bill, as a share or by hand.

```sh
cargo incular add kokonutui/tip_selector
```

- Works with incular 0.1.6
- Also adds: button, input, kokonutui/amount_pad, theme, toggle_group

## Usage

```rust
use crate::ui::kokonutui::tip_selector::{Tip, TipSelector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(Tip::Percent(15))),
        |tip, _| {
            SizedBox::new()
                .width(300.0)
                .child(TipSelector::new(4250, tip.clone(), |_| {}))
                .into()
        },
    )
}
```

## ui/kokonutui/tip_selector.rs

```rust
//! How much to give on top of a bill, as a share or by hand.

use super::{
    super::{
        button::Button,
        input::Input,
        theme::Theme,
        toggle_group::{ToggleGroup, ToggleItem},
    },
    amount_pad::{cents, priced},
};
use incular::{animation::add_post_frame_callback, prelude::*};
use std::rc::Rc;

/// What the tip is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tip {
    Percent(u8),
    /// An amount in the smallest unit, such as cents.
    Amount(u64),
}

impl Tip {
    /// The tip on `bill`, rounded to the nearest cent.
    #[must_use]
    pub fn on(self, bill: u64) -> u64 {
        match self {
            Self::Percent(percent) => (bill.saturating_mul(u64::from(percent)) + 50) / 100,
            Self::Amount(amount) => amount,
        }
    }
}

#[derive(Clone)]
pub struct TipSelector {
    bill: u64,
    tip: Signal<Option<Tip>>,
    percents: Rc<[u8]>,
    currency: String,
    on_pay: Rc<dyn Fn(u64)>,
}

struct Local {
    text: TextEditingController,
}

impl TipSelector {
    /// `bill` is in the smallest unit, such as cents. `on_pay` is given that
    /// and the tip together.
    #[must_use]
    pub fn new(bill: u64, tip: Signal<Option<Tip>>, on_pay: impl Fn(u64) + 'static) -> Self {
        Self {
            bill,
            tip,
            percents: Rc::new([10, 15, 20]),
            currency: "$".into(),
            on_pay: Rc::new(on_pay),
        }
    }

    /// The shares to choose from. Defaults to 10, 15 and 20.
    #[must_use]
    pub fn percents(mut self, percents: impl IntoIterator<Item = u8>) -> Self {
        self.percents = percents.into_iter().collect();
        self
    }

    /// Goes before amounts. Defaults to "$".
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = currency.into();
        self
    }

    fn line(&self, name: &str, amount: u64, style: &TextStyle) -> Widget {
        let amount = format!("{}{}", self.currency, priced(amount));
        Row::new([
            Text::new(name).style(style.clone()),
            Text::new(amount).style(style.clone()),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let tip = self.tip.get();
        let extra = tip.map_or(0, |tip| tip.on(self.bill));
        let total = self.bill + extra;
        let shares = self
            .percents
            .iter()
            .map(|percent| ToggleItem::new(Tip::Percent(*percent), format!("{percent}%")));
        let shares = ToggleGroup::single("Tip", self.tip.clone(), shares);
        let own = self.tip.clone();
        let other = Input::new("Another amount", local.text.clone())
            .placeholder("Another amount")
            .leading(Text::new(self.currency.clone()).style(Theme::text(theme.muted_foreground)))
            .on_change(move |text| {
                own.set(cents(&text).filter(|cents| *cents > 0).map(Tip::Amount));
            });
        let faint = Theme::text(theme.muted_foreground);
        let sums = Column::new([
            self.line("Bill", self.bill, &faint),
            self.line("Tip", extra, &faint),
            self.line("Total", total, &Theme::title(theme.foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0);
        let sums = Semantics::new(sums).live_region(true);
        let pay = self.on_pay.clone();
        let label = format!("Pay {}{}", self.currency, priced(total));
        let button = Button::new(label).on_press(move || pay(total));
        Column::new([
            shares.into(),
            other.into(),
            Widget::from(sums),
            button.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0)
        .into()
    }
}

impl From<TipSelector> for Widget {
    fn from(value: TipSelector) -> Self {
        let local = || Local {
            text: TextEditingController::new(),
        };
        Self::with_mounted_value(local, move |local, context| {
            // What was typed goes when a share is chosen.
            if let Some(Tip::Percent(_)) = value.tip.get() {
                let text = local.text.clone();
                add_post_frame_callback(move |_| {
                    if !text.text().is_empty() {
                        text.clear();
                    }
                });
            }
            value.build(local, &Theme::of(context))
        })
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
