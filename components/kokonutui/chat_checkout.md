# Chat checkout

An order in a chat: how many, what it comes to, and one button to pay.

```sh
cargo incular add kokonutui/chat_checkout
```

- Works with incular 0.1.6
- Also adds: countdown, drawing, icon, kokonutui/amount_pad, motion, pressable, spinner, theme

## Usage

```rust
use crate::ui::{
    countdown::pause, drawing::{drawing, stroke},
    kokonutui::chat_checkout::{ChatCheckout, CheckoutItem, Payment},
    theme::hex,
};
use incular::prelude::*;
use std::time::Duration;

/// A bag of coffee.
fn bag() -> Widget {
    drawing(Size::new(34.0, 42.0), (), |(), canvas, _| {
        let block = |canvas: &mut Canvas, x, y, width, height, color| {
            let area = Rect::from_origin_size(Offset::new(x, y), Size::new(width, height));
            canvas.draw_rect(area, &Paint::new().color(hex(color)));
        };
        block(canvas, 4.0, 8.0, 26.0, 33.0, 0x00c0_9166);
        block(canvas, 4.0, 8.0, 26.0, 2.5, 0x00a8_7a50);
        block(canvas, 3.0, 2.0, 28.0, 6.0, 0x008a_6240);
        block(canvas, 8.0, 19.0, 18.0, 16.0, 0x00f6_efe6);
        block(canvas, 12.0, 30.0, 10.0, 1.2, 0x006f_4e37);
        canvas.draw_circle(
            Offset::new(17.0, 24.5),
            2.8,
            &Paint::new().color(hex(0x006f_4e37)),
        );
        let split = stroke(hex(0x00f6_efe6), 0.8);
        canvas.draw_line(Offset::new(18.0, 22.2), Offset::new(16.0, 26.8), &split);
    })
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(2), Signal::new(Payment::Open(None))),
        |(count, payment), _| {
            let coffee = CheckoutItem::new("Ethiopia Guji", "Whole bean, 250 g", 1900)
                .most(6)
                .picture(bag());
            let order = ChatCheckout::new(
                "Northside Roasters",
                coffee,
                count.clone(),
                payment.clone(),
                |_| {},
            )
            .tax(800)
            .card("Visa •••• 4242")
            .delivery("Arrives in 2 days");
            let mut layers: Vec<Widget> = vec![order.into()];
            if payment.get() == Payment::Running {
                // The bank of a real app, as time that goes by.
                let payment = payment.clone();
                let time = Duration::from_millis(1500);
                let work = pause(time, SizedBox::shrink(), move || {
                    payment.set(Payment::Paid("7F2K".to_owned()));
                });
                layers.push(Positioned::new(work).left(0.0).top(0.0).into());
            }
            SizedBox::new()
                .width(420.0)
                .child(Stack::new(layers))
                .into()
        },
    )
}
```

## ui/kokonutui/chat_checkout.rs

```rust
//! An order in a chat: how many, what it comes to, and one button to pay.

use super::{
    super::{
        countdown::pause,
        drawing::{drawing, stroke},
        icon::{Glyph, icon},
        motion::glide,
        pressable::Pressable,
        spinner::Spinner,
        theme::{Theme, hex, mix},
    },
    amount_pad::priced,
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, AnimatedSwitcher, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// What is ordered.
#[derive(Clone)]
pub struct CheckoutItem {
    name: String,
    about: String,
    price: u64,
    most: u64,
    picture: Option<Widget>,
}

impl CheckoutItem {
    /// `price` is for one, in the smallest unit, such as cents.
    #[must_use]
    pub fn new(name: impl Into<String>, about: impl Into<String>, price: u64) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            price,
            most: 9,
            picture: None,
        }
    }

    /// The most that can be ordered at once. Defaults to 9.
    #[must_use]
    pub const fn most(mut self, most: u64) -> Self {
        self.most = most;
        self
    }

    /// Shown 34 wide and 42 high, and up to three times for as many.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }
}

/// How far the payment is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Payment {
    /// Nothing is paid yet; with why the last try failed.
    Open(Option<String>),
    Running,
    /// With the number of the order.
    Paid(String),
}

/// How many and the payment are signals you own: take the money in `on_pay`
/// and set the payment as it goes on.
#[derive(Clone)]
pub struct ChatCheckout {
    shop: String,
    item: CheckoutItem,
    count: Signal<u64>,
    payment: Signal<Payment>,
    tax: u64,
    currency: String,
    card: String,
    delivery: String,
    on_pay: Rc<dyn Fn(u64)>,
}

impl ChatCheckout {
    /// `on_pay` is given the total, in the unit of the price.
    #[must_use]
    pub fn new(
        shop: impl Into<String>,
        item: CheckoutItem,
        count: Signal<u64>,
        payment: Signal<Payment>,
        on_pay: impl Fn(u64) + 'static,
    ) -> Self {
        Self {
            shop: shop.into(),
            item,
            count,
            payment,
            tax: 0,
            currency: "$".to_owned(),
            card: String::new(),
            delivery: String::new(),
            on_pay: Rc::new(on_pay),
        }
    }

    /// In hundredths of a percent: 800 is 8 %.
    #[must_use]
    pub const fn tax(mut self, tax: u64) -> Self {
        self.tax = tax;
        self
    }

    /// What is in front of the amounts. Defaults to "$".
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = currency.into();
        self
    }

    /// What is paid with, such as "Visa •••• 4242".
    #[must_use]
    pub fn card(mut self, card: impl Into<String>) -> Self {
        self.card = card.into();
        self
    }

    /// Such as "Arrives in 2 days".
    #[must_use]
    pub fn delivery(mut self, delivery: impl Into<String>) -> Self {
        self.delivery = delivery.into();
        self
    }

    fn money(&self, amount: u64) -> String {
        format!("{}{}", self.currency, priced(amount))
    }

    fn stepper(&self, count: u64, open: bool, theme: &Theme) -> Widget {
        let step = |label: &str, glyph, to: Option<u64>| {
            let (own, payment) = (self.count.clone(), self.payment.clone());
            let button = Pressable::new(label, move |theme, state| {
                let fill = if state.hovered {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                };
                Container::new()
                    .width(28.0)
                    .height(28.0)
                    .alignment(Alignment::CENTER)
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(14.0)),
                    )
                    .child(icon(glyph, 14.0, theme.foreground))
                    .into()
            })
            .radius(14.0)
            .enabled(open && to.is_some());
            let button = match to {
                None => button,
                Some(to) => button.on_press(move || {
                    own.set(to);
                    payment.set(Payment::Open(None));
                }),
            };
            let there = if open && to.is_some() { 1.0 } else { 0.3 };
            Opacity::new(there, button)
        };
        let less = (count > 1).then(|| count - 1);
        let more = (count < self.item.most).then_some(count + 1);
        let number = changing(&count.to_string(), Theme::label(theme.foreground));
        let number = SizedBox::new().width(20.0).child(Center::new(number));
        let row = Row::new([
            step("One less", Glyph::Minus, less).into(),
            Widget::from(number),
            step("One more", Glyph::Plus, more).into(),
        ])
        .main_axis_size(MainAxisSize::Min);
        Container::new()
            .padding(EdgeInsets::all(2.0))
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(17.0)),
            )
            .child(row)
            .into()
    }

    fn sums(&self, count: u64, theme: &Theme) -> (Widget, u64) {
        let subtotal = self.item.price.saturating_mul(count);
        let tax = subtotal.saturating_mul(self.tax).saturating_add(5_000) / 10_000;
        let total = subtotal.saturating_add(tax);
        let muted = Theme::small(theme.muted_foreground);
        let line = |name: &str, amount: u64| -> Widget {
            let amount = changing(&self.money(amount), Theme::small(theme.foreground));
            Row::new([Text::new(name).style(muted.clone()).into(), amount])
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .into()
        };
        let mut lines = vec![line("Subtotal", subtotal)];
        if tax > 0 {
            lines.push(line("Tax", tax));
        }
        let strong = Theme::label(theme.foreground).font_weight(FontWeight::W600);
        let large = strong.clone().font_size(17.0);
        let sum = Row::new([
            Text::new("Total").style(strong).into(),
            changing(&self.money(total), large),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let rule = || Container::new().height(1.0).color(theme.border).into();
        let lines = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        let all = Column::new([rule(), Widget::from(lines), rule(), Widget::from(sum)])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        (all.into(), total)
    }

    fn order(&self, folded: &Signal<bool>, theme: &Theme) -> Widget {
        let (count, payment) = (self.count.get(), self.payment.get());
        let open = matches!(payment, Payment::Open(_));
        let quiet = Theme::small(theme.muted_foreground);
        let line = |text: String, style: TextStyle| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let names = Column::new([
            line(self.item.name.clone(), Theme::label(theme.foreground)),
            line(
                format!("{} · {}", self.money(self.item.price), self.item.about),
                quiet.clone(),
            ),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let mut item: Vec<Widget> = Vec::new();
        item.extend(self.item.picture.as_ref().map(|one| pile(one, count)));
        item.push(Expanded::new(names).into());
        item.push(self.stepper(count, open, theme));
        let (sums, total) = self.sums(count, theme);
        let paper = Column::new([Row::new(item).spacing(12.0).into(), sums])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0);
        let shop = Text::new(self.shop.clone()).style(
            quiet
                .clone()
                .color(theme.foreground)
                .font_weight(FontWeight::MEDIUM),
        );
        let shop = Padding::new(EdgeInsets::symmetric(12.0, 8.0), shop);
        let with = Column::new([
            line(self.card.clone(), quiet.clone().color(theme.foreground)),
            line(self.delivery.clone(), quiet),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let pay = self.button(&payment, total, folded);
        let foot = Row::new([Widget::from(Expanded::new(with)), pay]).spacing(12.0);
        let foot = Padding::new(EdgeInsets::only(12.0, 8.0, 4.0, 4.0), foot);
        let mut parts = vec![shop.into(), sheet(paper, theme), Widget::from(foot)];
        if let Payment::Open(Some(why)) = payment {
            let why = Text::new(why).style(Theme::small(theme.destructive_text()));
            let why = Semantics::new(why)
                .role(SemanticRole::Alert)
                .live_region(true);
            parts.push(Padding::new(EdgeInsets::only(12.0, 0.0, 12.0, 8.0), why).into());
        }
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    /// Folds into a ring while the money is taken, and then shows a tick.
    fn button(&self, payment: &Payment, total: u64, folded: &Signal<bool>) -> Widget {
        const SIZE: f32 = 40.0;
        let state = match payment {
            Payment::Open(_) => 0,
            Payment::Running => 1,
            Payment::Paid(_) => 2,
        };
        let label = match state {
            0 => format!("Pay {}", self.money(total)),
            1 => "Paying".to_owned(),
            _ => "Paid".to_owned(),
        };
        let (own, shown) = (self.clone(), label.clone());
        let folded = folded.clone();
        Pressable::new(label, move |theme, pressed| {
            let fill = match state {
                2 => GREEN,
                _ if pressed.hovered && state == 0 => mix(theme.primary, theme.background, 12),
                _ => theme.primary,
            };
            let content: Widget = match state {
                0 => Padding::new(
                    EdgeInsets::symmetric(16.0, 0.0),
                    Text::new(shown.clone()).style(Theme::label(theme.primary_foreground)),
                )
                .into(),
                1 => {
                    let ring = Spinner::new("Paying").color(theme.primary_foreground);
                    square_of(SIZE, ring)
                }
                _ => square_of(SIZE, tick(hex(0x00ff_ffff))),
            };
            let content = Center::new(content).width_factor(1.0);
            let content = AnimatedSize::new(Duration::from_millis(250), content);
            Container::new()
                .height(SIZE)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(SIZE / 2.0)),
                )
                .child(content)
                .into()
        })
        .radius(SIZE / 2.0)
        .enabled(state == 0)
        .on_press(move || {
            folded.set(false);
            own.payment.set(Payment::Running);
            (own.on_pay)(total);
        })
        .into()
    }

    fn receipt(&self, number: &str, theme: &Theme) -> Widget {
        let (_, total) = self.sums(self.count.get(), theme);
        let disc = Container::new()
            .width(32.0)
            .height(32.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.card, GREEN, 15))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(icon(Glyph::Check, 16.0, GREEN));
        let line = |text: String, style| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let quiet = Theme::small(theme.muted_foreground);
        let paid = format!("Paid {} to {}", self.money(total), self.shop);
        let texts = Column::new([
            line(paid, Theme::label(theme.foreground)),
            line(self.delivery.clone(), quiet.clone()),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let texts = Semantics::new(texts)
            .role(SemanticRole::Status)
            .live_region(true)
            .container(true);
        let number = Container::new()
            .padding(EdgeInsets::symmetric(6.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(Text::new(format!("#{number}")).style(Theme::mono(quiet)));
        let row = Row::new([
            Widget::from(disc),
            Expanded::new(texts).into(),
            number.into(),
        ]);
        sheet(row.spacing(12.0), theme)
    }

    fn build(&self, folded: &Signal<bool>, theme: &Theme) -> Widget {
        let payment = self.payment.get();
        let content = match payment {
            Payment::Paid(number) if folded.get() => self.receipt(&number, theme),
            Payment::Paid(_) => {
                // The tick is seen for a moment.
                let own = folded.clone();
                let order = self.order(folded, theme);
                pause(Duration::from_millis(900), order, move || {
                    own.set(true);
                })
            }
            Payment::Open(_) | Payment::Running => self.order(folded, theme),
        };
        let content =
            AnimatedSize::new(Duration::from_millis(300), content).alignment(Alignment::TOP_CENTER);
        let frame = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.background, theme.foreground, 5))
                    .border_radius(BorderRadius::circular(RADIUS + 4.0)),
            )
            .padding(EdgeInsets::all(4.0))
            .child(content);
        Semantics::new(frame)
            .role(SemanticRole::Group)
            .label(format!("Order at {}", self.shop))
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

const RADIUS: f32 = 18.0;
const GREEN: Color = hex(0x0005_9669);

fn sheet(child: impl Into<Widget>, theme: &Theme) -> Widget {
    Container::new()
        .padding(EdgeInsets::all(14.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(RADIUS)),
        )
        .child(child)
        .into()
}

fn square_of(size: f32, child: impl Into<Widget>) -> Widget {
    SizedBox::new()
        .width(size)
        .height(size)
        .child(Center::new(child))
        .into()
}

/// One text goes out as the next comes in.
fn changing(text: &str, style: TextStyle) -> Widget {
    let shown = Text::new(text).style(style);
    let shown = KeyedSubtree::new(ValueKey::new(text.to_owned()), shown);
    AnimatedSwitcher::new(Duration::from_millis(180), Some(shown.into())).into()
}

/// As many as there are, up to three, each a little behind the next.
fn pile(picture: &Widget, count: u64) -> Widget {
    let behind = u8::try_from(count.clamp(1, 3) - 1).unwrap_or(2);
    let mut layers: Vec<Widget> = (1..=2_u8)
        .rev()
        .map(|depth| {
            let picture = Opacity::new(0.75, picture.clone());
            let there = if depth <= behind { 1.0 } else { 0.0 };
            glide(
                there,
                there,
                Duration::from_millis(220),
                move |there: f32| {
                    let away = f32::from(depth) * there;
                    let picture = Transform::translation(
                        Offset::new(away * 7.0, -away),
                        Opacity::new(there, picture.clone()),
                    );
                    Align::new(Alignment::BOTTOM_LEFT, picture).into()
                },
            )
        })
        .collect();
    layers.push(Align::new(Alignment::BOTTOM_LEFT, picture.clone()).into());
    let pile = SizedBox::new()
        .width(48.0)
        .height(44.0)
        .child(Stack::new(layers));
    ExcludeSemantics::new(pile).into()
}

fn tick(color: Color) -> Widget {
    glide(0.0, 1.0, Duration::from_millis(350), move |part: f32| {
        drawing(
            Size::new(20.0, 20.0),
            (part, color),
            |(part, color), canvas, _| {
                let line = stroke(*color, 2.2);
                let first = (part * 3.0).min(1.0);
                let corner = Offset::new(3.2f32.mul_add(first, 5.0), 3.2f32.mul_add(first, 10.5));
                canvas.draw_line(Offset::new(5.0, 10.5), corner, &line);
                let second = part.mul_add(1.5, -0.5).max(0.0);
                if second > 0.0 {
                    let tip =
                        Offset::new(6.8f32.mul_add(second, 8.2), 6.9f32.mul_add(-second, 13.7));
                    canvas.draw_line(Offset::new(8.2, 13.7), tip, &line);
                }
            },
        )
    })
}

impl From<ChatCheckout> for Widget {
    fn from(value: ChatCheckout) -> Self {
        // What was paid before is only looked at.
        let paid = matches!(value.payment.get_untracked(), Payment::Paid(_));
        Self::with_mounted_value(
            move || Signal::new(paid),
            move |folded, context| value.build(folded, &Theme::of(context)),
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
