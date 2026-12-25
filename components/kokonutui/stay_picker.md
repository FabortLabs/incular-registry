# Stay picker

Chooses the nights of a stay, and says what they cost.

```sh
cargo incular add kokonutui/stay_picker
```

- Works with incular 0.1.6
- Also adds: button, calendar, card, date, kokonutui/amount_pad, theme

## Usage

```rust
use crate::ui::{
    calendar::DateRange, date::{Date, Weekday},
    kokonutui::stay_picker::StayPicker,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = |day| Date::new(2026, 6, day).unwrap_or(Date::MIN);
    Widget::with_mounted_value(
        move || {
            Signal::new(Some(DateRange {
                start: day(16),
                end: Some(day(20)),
            }))
        },
        move |stay, _| {
            let price = |night: Date| match night.weekday() {
                Weekday::Friday | Weekday::Saturday => 14_500,
                _ => 11_000,
            };
            let stay = StayPicker::new(day(12), stay.clone(), price, |_, _| {});
            SizedBox::new().width(330.0).child(stay).into()
        },
    )
}
```

## ui/kokonutui/stay_picker.rs

```rust
//! Chooses the nights of a stay, and says what they cost.

use super::{
    super::{
        button::Button,
        calendar::{Calendar, DateRange},
        card::Card,
        date::Date,
        theme::Theme,
    },
    amount_pad::priced,
};
use incular::prelude::*;
use std::rc::Rc;

/// What a night costs, in cents.
type Price = Rc<dyn Fn(Date) -> u64>;
type OnBook = Rc<dyn Fn(Date, Date)>;

#[derive(Clone)]
pub struct StayPicker {
    today: Date,
    stay: Signal<Option<DateRange>>,
    price: Price,
    sign: String,
    on_book: OnBook,
}

/// The nights from the day of arrival to the one before the departure.
pub fn nights(stay: DateRange) -> impl Iterator<Item = Date> {
    let count = stay.end.map_or(0, |end| stay.start.days_until(end));
    (0..count).map(move |night| stay.start.add_days(night))
}

impl StayPicker {
    /// `price` is what the night that starts on a day costs, in cents, and
    /// `on_book` is given the days of arrival and departure.
    #[must_use]
    pub fn new(
        today: Date,
        stay: Signal<Option<DateRange>>,
        price: impl Fn(Date) -> u64 + 'static,
        on_book: impl Fn(Date, Date) + 'static,
    ) -> Self {
        Self {
            today,
            stay,
            price: Rc::new(price),
            sign: "$".to_owned(),
            on_book: Rc::new(on_book),
        }
    }

    /// The sign of the currency. Defaults to "$".
    #[must_use]
    pub fn sign(mut self, sign: impl Into<String>) -> Self {
        self.sign = sign.into();
        self
    }

    fn day(label: &str, day: Option<Date>, theme: &Theme) -> Expanded {
        let (text, color) = day.map_or_else(
            || ("Choose a day".to_owned(), theme.muted_foreground),
            |day| {
                let month: String = day.month_name().chars().take(3).collect();
                let weekday: String = day.weekday().name().chars().take(3).collect();
                (
                    format!("{weekday}, {} {month}", day.day()),
                    theme.foreground,
                )
            },
        );
        let day = Column::new([
            Text::new(label).style(Theme::small(theme.muted_foreground)),
            Text::new(text).style(Theme::label(color)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let day = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(day);
        Expanded::new(day)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let stay = self.stay.get();
        let (start, end) = stay.map_or((None, None), |stay| (Some(stay.start), stay.end));
        let days = Row::new([
            Self::day("Arrive", start, theme),
            Self::day("Leave", end, theme),
        ])
        .spacing(8.0);
        let prices = stay
            .into_iter()
            .flat_map(nights)
            .map(|night| (self.price)(night));
        let (count, total) = prices.fold((0_u32, 0_u64), |(count, total), price| {
            (count + 1, total + price)
        });
        let said = match (start, count) {
            (None, _) => "When do you arrive?".to_owned(),
            (_, 0) => "At least one night".to_owned(),
            (_, 1) => "1 night".to_owned(),
            (_, count) => format!("{count} nights"),
        };
        let said = Text::new(said).style(Theme::text(theme.muted_foreground));
        let said = Semantics::new(said).live_region(true);
        let total = (count > 0).then(|| {
            let total = format!("{}{}", self.sign, priced(total));
            Widget::from(Text::new(total).style(Theme::title(theme.card_foreground)))
        });
        let sum = Row::new(std::iter::once(Expanded::new(said).into()).chain(total));
        let book = self.on_book.clone();
        let button = Button::new("Book").enabled(count > 0).on_press(move || {
            if let (Some(start), Some(end)) = (start, end) {
                book(start, end);
            }
        });
        let calendar = Center::new(Calendar::range(self.stay.clone(), self.today));
        let content = Column::new([
            Widget::from(days),
            calendar.height_factor(1.0).into(),
            sum.into(),
            button.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(14.0);
        Card::new().child(content).into()
    }
}

impl From<StayPicker> for Widget {
    fn from(value: StayPicker) -> Self {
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
