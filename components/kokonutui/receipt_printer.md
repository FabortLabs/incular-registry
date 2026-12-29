# Receipt printer

A till that prints a receipt, which can be torn off.

```sh
cargo incular add kokonutui/receipt_printer
```

- Works with incular 0.1.6
- Also adds: button, drawing, kokonutui/amount_pad, letters, motion, theme

## Usage

```rust
use crate::ui::kokonutui::receipt_printer::{Bought, ReceiptPrinter};
use incular::prelude::*;

pub fn preview() -> Widget {
    ReceiptPrinter::new(
        "Corner Café",
        "Table 4, 9:12",
        [
            Bought::new("Flat white", 2, 450),
            Bought::new("Almond croissant", 1, 380),
            Bought::new("Oat milk", 2, 60),
        ],
    )
    .tax(112)
    .into()
}
```

## ui/kokonutui/receipt_printer.rs

```rust
//! A till that prints a receipt, which can be torn off.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        drawing::{filling, stroke},
        letters::position,
        motion::glide,
        theme::{Theme, hex},
    },
    amount_pad::priced,
};
use incular::{
    config::Clip,
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// A line of the receipt.
#[derive(Clone, Debug)]
pub struct Bought {
    name: String,
    count: u64,
    price: u64,
}

impl Bought {
    /// `price` is for one, in the smallest unit, such as cents.
    #[must_use]
    pub fn new(name: impl Into<String>, count: u64, price: u64) -> Self {
        Self {
            name: name.into(),
            count,
            price,
        }
    }
}

#[derive(Clone)]
pub struct ReceiptPrinter {
    shop: String,
    note: String,
    bought: Rc<[Bought]>,
    tax: u64,
    currency: String,
}

/// What the printer does.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Paper {
    None,
    Printed,
    Torn,
}

const WIDTH: f32 = 260.0;

impl ReceiptPrinter {
    /// `note` goes below the name of the shop, such as the date.
    #[must_use]
    pub fn new(
        shop: impl Into<String>,
        note: impl Into<String>,
        bought: impl IntoIterator<Item = Bought>,
    ) -> Self {
        Self {
            shop: shop.into(),
            note: note.into(),
            bought: bought.into_iter().collect(),
            tax: 0,
            currency: "$".into(),
        }
    }

    /// The tax, in the smallest unit.
    #[must_use]
    pub const fn tax(mut self, tax: u64) -> Self {
        self.tax = tax;
        self
    }

    /// Goes before amounts. Defaults to "$".
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = currency.into();
        self
    }

    fn money(&self, amount: u64) -> String {
        format!("{}{}", self.currency, priced(amount))
    }

    /// The names and the amounts on the receipt.
    fn lines(&self) -> Vec<(String, String)> {
        let line = |bought: &Bought| {
            let name = format!("{} × {}", bought.count, bought.name);
            (name, self.money(bought.price * bought.count))
        };
        let sum: u64 = self.bought.iter().map(|one| one.price * one.count).sum();
        let mut lines: Vec<_> = self.bought.iter().map(line).collect();
        if self.tax > 0 {
            lines.push(("Tax".into(), self.money(self.tax)));
        }
        lines.push(("Total".into(), self.money(sum + self.tax)));
        lines
    }

    /// How long the paper is.
    fn length(&self) -> f32 {
        position(self.lines().len()).mul_add(22.0, 104.0)
    }

    /// The paper, which is the same in the dark.
    fn paper(&self) -> Widget {
        let (ink, faint) = (hex(0x0018_181b), hex(0x0052_525b));
        let lines = self.lines();
        let last = lines.len().saturating_sub(1);
        let lines = lines
            .into_iter()
            .enumerate()
            .map(|(index, (name, amount))| {
                let style = if index == last {
                    Theme::label(ink)
                } else {
                    Theme::text(ink)
                };
                let name = Text::new(name)
                    .style(style.clone())
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis);
                let amount = Text::new(amount).style(style);
                let line = Row::new([Widget::from(Expanded::new(name)), amount.into()]);
                Widget::from(SizedBox::new().height(22.0).child(line))
            });
        let head: [Widget; 3] = [
            Text::new(self.shop.clone()).style(Theme::title(ink)).into(),
            Text::new(self.note.clone())
                .style(Theme::small(faint))
                .into(),
            SizedBox::new().height(10.0).into(),
        ];
        let words = Column::new(head.into_iter().chain(lines)).main_axis_size(MainAxisSize::Min);
        let sheet = filling(hex(0x00ff_ffff), |color, canvas, size| {
            let mut path = Path::builder();
            path.move_to(Offset::ZERO);
            path.line_to(Offset::new(size.width, 0.0));
            path.line_to(Offset::new(size.width, size.height));
            // The edge where it was cut from the last one.
            for tooth in 1_u8..=26 {
                let up = if tooth.is_multiple_of(2) { 0.0 } else { 6.0 };
                let x = size.width * (1.0 - f32::from(tooth) / 26.0);
                path.line_to(Offset::new(x, size.height - up));
            }
            path.close();
            let path = Arc::new(path.build());
            canvas.draw_path(path.clone(), &Paint::new().color(*color), FillRule::NonZero);
            let edge = stroke(hex(0x00d4_d4d8), 1.0);
            canvas.draw_path(path, &edge, FillRule::NonZero);
        });
        SizedBox::new()
            .width(WIDTH - 40.0)
            .height(self.length())
            .child(Stack::new([
                Positioned::fill(sheet),
                Positioned::fill(Padding::new(EdgeInsets::all(18.0), words)),
            ]))
            .into()
    }

    fn build(&self, state: &Signal<Paper>, theme: &Theme) -> Widget {
        let now = state.get();
        let length = self.length();
        let paper = self.paper();
        let sheet: Widget = match now {
            Paper::None => SizedBox::shrink().into(),
            // In little steps, as such printers go.
            Paper::Printed => glide(0.0, 1.0, Duration::from_millis(1800), move |out: f32| {
                let out = (out * 24.0).ceil() / 24.0;
                Transform::translation(Offset::new(0.0, (out - 1.0) * length), paper.clone()).into()
            }),
            Paper::Torn => glide(0.0, 1.0, Duration::from_millis(500), move |gone: f32| {
                let fallen = Transform::rotation(gone * 0.25, paper.clone());
                let fallen = Transform::translation(Offset::new(0.0, gone * 90.0), fallen);
                Opacity::new(1.0 - gone, fallen).into()
            }),
        };
        let sheet = KeyedSubtree::new(ValueKey::new(now), sheet);
        let read = self
            .lines()
            .into_iter()
            .map(|(name, amount)| format!("{name}: {amount}"));
        let read = read.collect::<Vec<_>>().join(", ");
        let sheet: Widget = if now == Paper::Printed {
            Semantics::new(ExcludeSemantics::new(sheet))
                .role(SemanticRole::Group)
                .label(format!("Receipt of {}", self.shop))
                .value(read)
                .container(true)
                .live_region(true)
                .into()
        } else {
            ExcludeSemantics::new(sheet).into()
        };
        let sheet = Container::new()
            .width(WIDTH - 40.0)
            .height(length + 8.0)
            .clip_behavior(Clip::HardEdge)
            .alignment(Alignment::TOP_CENTER)
            .child(sheet);
        let slot = Container::new().width(WIDTH - 24.0).height(6.0).decoration(
            BoxDecoration::new()
                .color(Color::BLACK)
                .border_radius(BorderRadius::circular(3.0)),
        );
        let press = state.clone();
        let label = if now == Paper::Printed {
            "Tear off"
        } else {
            "Print"
        };
        let button = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Small)
            .on_press(move || {
                let next = if now == Paper::Printed {
                    Paper::Torn
                } else {
                    Paper::Printed
                };
                press.set(next);
            });
        let till = Column::new([Widget::from(button), slot.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        let till = Container::new()
            .width(WIDTH)
            .padding(EdgeInsets::only(12.0, 14.0, 12.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.input)
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(till);
        Column::new([Widget::from(till), sheet.into()])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }
}

impl From<ReceiptPrinter> for Widget {
    fn from(value: ReceiptPrinter) -> Self {
        Self::with_mounted_value(
            || Signal::new(Paper::None),
            move |state, context| value.build(state, &Theme::of(context)),
        )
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
