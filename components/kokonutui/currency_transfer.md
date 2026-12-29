# Currency transfer

Money sent in one currency and received in another, with how far it is.

```sh
cargo incular add kokonutui/currency_transfer
```

- Works with incular 0.1.6
- Also adds: card, kokonutui/amount_pad, marks, spinner, theme

## Usage

```rust
use crate::ui::{
    kokonutui::currency_transfer::{Account, CurrencyTransfer},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(1_usize), Signal::new(true)),
        |(done, running), _| {
            let transfer = CurrencyTransfer::new(
                Account::new("Savings", "USD", 50_000),
                Account::new("Ines Prado", "EUR", 42_840),
                "0.8568",
            );
            let steps = ["Paid", "Exchanged", "Sent on", "Arrived"];
            let transfer = transfer.steps(steps, done.get());
            let transfer = SizedBox::new().width(380.0).child(transfer);
            let (next, stop) = (done.clone(), running.clone());
            let tick = move || {
                next.update(|done| *done += 1);
                if next.get_untracked() == steps.len() {
                    stop.set(false);
                }
            };
            every(Duration::from_secs(3), running.clone(), tick, transfer)
        },
    )
}
```

## ui/kokonutui/currency_transfer.rs

```rust
//! Money sent in one currency and received in another, with how far it is.

use super::{
    super::{
        card::Card,
        marks::{Mark, mark},
        spinner::Spinner,
        theme::Theme,
    },
    amount_pad::priced,
};
use incular::prelude::*;

/// An account with the amount that leaves it or comes in, in cents.
#[derive(Clone, Debug)]
pub struct Account {
    name: String,
    currency: String,
    cents: u64,
}

impl Account {
    /// `currency` is a code such as "EUR".
    #[must_use]
    pub fn new(name: impl Into<String>, currency: impl Into<String>, cents: u64) -> Self {
        Self {
            name: name.into(),
            currency: currency.into(),
            cents,
        }
    }
}

/// Give it both amounts and the rate as
/// your bank calculates them.
#[derive(Clone, Debug)]
pub struct CurrencyTransfer {
    from: Account,
    to: Account,
    rate: String,
    steps: Vec<String>,
    done: usize,
}

impl CurrencyTransfer {
    /// `rate` is how much of the second currency one of the first is, as it is
    /// to be written.
    #[must_use]
    pub fn new(from: Account, to: Account, rate: impl Into<String>) -> Self {
        Self {
            from,
            to,
            rate: rate.into(),
            steps: Vec::new(),
            done: 0,
        }
    }

    /// The steps on the way, `done` of which are over.
    #[must_use]
    pub fn steps(
        mut self,
        steps: impl IntoIterator<Item = impl Into<String>>,
        done: usize,
    ) -> Self {
        self.steps = steps.into_iter().map(Into::into).collect();
        self.done = done;
        self
    }

    fn account(verb: &str, account: &Account, theme: &Theme) -> Widget {
        let words = Column::new([
            Text::new(verb).style(Theme::small(theme.muted_foreground)),
            Text::new(account.name.clone())
                .style(Theme::label(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let amount = Text::new(priced(account.cents)).style(Theme::title(theme.card_foreground));
        let code = Container::new()
            .padding(EdgeInsets::symmetric(6.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(4.0)),
            )
            .child(Text::new(account.currency.clone()).style(Theme::small(theme.muted_foreground)));
        let row = [
            Expanded::new(words).into(),
            Widget::from(amount),
            code.into(),
        ];
        Row::new(row).spacing(10.0).into()
    }

    fn step(&self, index: usize, theme: &Theme) -> Widget {
        let sign: Widget = match index.cmp(&self.done) {
            std::cmp::Ordering::Less => mark(Mark::Done, 16.0, theme.primary),
            std::cmp::Ordering::Equal => Spinner::new("Under way").size(16.0).into(),
            std::cmp::Ordering::Greater => {
                let ring = BoxDecoration::new()
                    .border(Border::new(1.5, theme.input))
                    .border_radius(BorderRadius::circular(7.0));
                let ring = Container::new().width(14.0).height(14.0).decoration(ring);
                Padding::new(EdgeInsets::all(1.0), ring).into()
            }
        };
        let color = if index > self.done {
            theme.muted_foreground
        } else {
            theme.card_foreground
        };
        let step = Text::new(self.steps[index].clone()).style(Theme::text(color));
        Row::new([sign, Expanded::new(step).into()])
            .spacing(10.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rate = format!(
            "1 {} = {} {}",
            self.from.currency, self.rate, self.to.currency
        );
        let line = || Expanded::new(Container::new().height(1.0).color(theme.border));
        let rate = Text::new(rate).style(Theme::small(theme.muted_foreground));
        let rate = Row::new([
            Widget::from(line()),
            mark(Mark::ArrowDown, 14.0, theme.muted_foreground),
            rate.into(),
            line().into(),
        ])
        .spacing(8.0);
        let mut content = vec![
            Self::account("You send", &self.from, theme),
            rate.into(),
            Self::account("They get", &self.to, theme),
        ];
        if !self.steps.is_empty() {
            let steps = (0..self.steps.len()).map(|index| self.step(index, theme));
            let steps = Column::new(steps)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0);
            let said = self.steps.get(self.done).map_or_else(
                || "All steps are done".to_owned(),
                |step| format!("Now: {step}"),
            );
            let steps = Semantics::new(steps)
                .role(SemanticRole::Group)
                .label("Progress")
                .value(said)
                .live_region(true);
            let steps = Container::new()
                .padding(EdgeInsets::all(14.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(steps);
            content.push(steps.into());
        }
        let content = Column::new(content)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        Card::new().child(content).into()
    }
}

impl From<CurrencyTransfer> for Widget {
    fn from(value: CurrencyTransfer) -> Self {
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
