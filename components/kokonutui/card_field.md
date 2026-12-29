# Card field

Asks for a payment card, and checks it while it is typed.

```sh
cargo incular add kokonutui/card_field
```

- Works with incular 0.1.6
- Also adds: button, field, input_mask, theme

## Usage

```rust
use crate::ui::kokonutui::card_field::CardField;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(340.0)
        .child(CardField::new("Pay $24.00", |_| {}))
        .into()
}
```

## ui/kokonutui/card_field.rs

```rust
//! Asks for a payment card, and checks it while it is typed.

use super::super::{
    button::Button,
    field::Field,
    input_mask::{input_mask, unmask},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

const NUMBER: &str = "#### #### #### ####";
const EXPIRY: &str = "##/##";
const CODE: &str = "####";

/// A card whose number passed the check. Send it straight to whoever takes
/// the payment, and keep none of it.
#[derive(Clone, Eq, PartialEq)]
pub struct CardDetails {
    /// Only digits.
    pub number: String,
    /// From 1 to 12.
    pub month: u8,
    /// The last two digits of the year.
    pub year: u8,
    pub code: String,
}

/// Does not show the card, so that it does not end up in a log.
impl std::fmt::Debug for CardDetails {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("CardDetails")
    }
}

/// Whether the last digit of a card number fits the others, by the method of
/// Luhn, which finds most typing mistakes.
#[must_use]
pub fn checks(number: &str) -> bool {
    let digits: Option<Vec<u32>> = number.chars().map(|digit| digit.to_digit(10)).collect();
    digits.is_some_and(|digits| {
        let sum: u32 = digits
            .iter()
            .rev()
            .enumerate()
            .map(|(index, digit)| match index % 2 {
                0 => *digit,
                _ => digit * 2 / 10 + digit * 2 % 10,
            })
            .sum();
        digits.len() >= 12 && sum.is_multiple_of(10)
    })
}

/// Whose card it is, by how its number starts.
#[must_use]
pub fn brand(number: &str) -> Option<&'static str> {
    let start = |length: usize| {
        number
            .get(..length)
            .and_then(|start| start.parse::<u16>().ok())
    };
    match (start(1)?, start(2), start(4)) {
        (4, ..) => Some("Visa"),
        (_, Some(51..=55), _) | (.., Some(2221..=2720)) => Some("Mastercard"),
        (_, Some(34 | 37), _) => Some("Amex"),
        (_, Some(65), _) | (.., Some(6011)) => Some("Discover"),
        _ => None,
    }
}

type OnPay = Rc<dyn Fn(CardDetails)>;

#[derive(Clone)]
pub struct CardField {
    label: String,
    on_pay: OnPay,
}

struct Local {
    number: TextEditingController,
    expiry: TextEditingController,
    code: TextEditingController,
    /// Changes when something was typed, to check it again.
    typed: Signal<u32>,
    tried: Signal<bool>,
}

impl CardField {
    /// `label` is on the button: "Pay $24.00".
    #[must_use]
    pub fn new(label: impl Into<String>, on_pay: impl Fn(CardDetails) + 'static) -> Self {
        Self {
            label: label.into(),
            on_pay: Rc::new(on_pay),
        }
    }

    fn details(local: &Local) -> CardDetails {
        let expiry = unmask(EXPIRY, &local.expiry.text());
        let part = |from: usize, to: usize| {
            let part = expiry.get(from..to).and_then(|part| part.parse().ok());
            part.unwrap_or(0)
        };
        CardDetails {
            number: unmask(NUMBER, &local.number.text()),
            month: part(0, 2),
            year: part(2, 4),
            code: unmask(CODE, &local.code.text()),
        }
    }

    /// What is wrong with the number, the expiry and the code.
    fn problems(card: &CardDetails) -> [Option<&'static str>; 3] {
        let amex = brand(&card.number) == Some("Amex");
        let code = if amex { 4 } else { 3 };
        [
            (!checks(&card.number)).then_some("Check the number"),
            (!(1..=12).contains(&card.month) || card.year == 0).then_some("Month and year"),
            (card.code.len() != code).then_some("Check the code"),
        ]
    }

    fn build(&self, local: &Rc<Local>) -> Widget {
        local.typed.get();
        let tried = local.tried.get();
        let card = Self::details(local);
        let problems = Self::problems(&card);
        let field = |index: usize, label: &str, [hint, mask]: [&'static str; 2]| {
            let text = [&local.number, &local.expiry, &local.code][index].clone();
            let typed = local.typed.clone();
            let brand = brand(&card.number).filter(|_| index == 0);
            let field = Field::new(label, move |state| {
                let typed = typed.clone();
                let input = state
                    .input(text.clone())
                    .placeholder(hint)
                    .on_change(move |_| typed.update(|typed| *typed = typed.wrapping_add(1)));
                let input = input_mask(mask, input);
                let Some(brand) = brand else {
                    return input.into();
                };
                let brand = Builder::new(move |context| {
                    let color = Theme::of(context).muted_foreground;
                    Text::new(brand).style(Theme::small(color)).into()
                });
                input.trailing(brand).into()
            });
            field.error(problems[index].filter(|_| tried).map(str::to_owned))
        };
        let number = field(0, "Card number", ["1234 1234 1234 1234", NUMBER]);
        let expiry = field(1, "Expiry", ["MM/YY", EXPIRY]);
        let code = field(2, "Security code", ["123", CODE]);
        let (own, pay) = (local.clone(), self.on_pay.clone());
        let button = Button::new(self.label.clone()).on_press(move || {
            let card = Self::details(&own);
            let good = Self::problems(&card).iter().all(Option::is_none);
            own.tried.set(!good);
            if good {
                pay(card);
            }
        });
        let pair = Row::new([Expanded::new(expiry), Expanded::new(code)])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        Column::new([Widget::from(number), pair.into(), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0)
            .into()
    }
}

impl From<CardField> for Widget {
    fn from(value: CardField) -> Self {
        let local = || {
            Rc::new(Local {
                number: TextEditingController::new(),
                expiry: TextEditingController::new(),
                code: TextEditingController::new(),
                typed: Signal::new(0),
                tried: Signal::new(false),
            })
        };
        Self::with_mounted_value(local, move |local, _| value.build(local))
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
