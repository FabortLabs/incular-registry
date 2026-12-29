# Shopping cart

What someone is about to buy, with amounts to change and the sum.

```sh
cargo incular add shopping_cart
```

- Works with incular 0.1.6
- Also adds: button, empty, icon, marks, pressable, theme

## Usage

```rust
use crate::ui::{
    shopping_cart::{CartLine, ShoppingCart},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = |color| Container::new().color(hex(color));
    show([
        CartLine::new(1, "Wool sweater", 6_400)
            .detail("Navy, medium")
            .picture(picture(0x1e_3a_8a)),
        CartLine::new(2, "Deck shoes", 4_250)
            .detail("Sand, 42")
            .amount(2)
            .picture(picture(0xd6_b8_85)),
    ])
}

fn show(lines: impl IntoIterator<Item = CartLine>) -> Widget {
    let lines = Signal::new(lines.into_iter().collect());
    let cart = ShoppingCart::new(lines, || {}).delivery(690, Some(20_000));
    SizedBox::new().width(380.0).child(cart).into()
}
```

## Examples

### Empty

```rust
use crate::ui::shopping_cart::{CartLine, ShoppingCart};
use incular::prelude::*;

pub fn empty() -> Widget {
    show([])
}

fn show(lines: impl IntoIterator<Item = CartLine>) -> Widget {
    let lines = Signal::new(lines.into_iter().collect());
    let cart = ShoppingCart::new(lines, || {}).delivery(690, Some(20_000));
    SizedBox::new().width(380.0).child(cart).into()
}
```

## ui/shopping_cart.rs

```rust
//! What someone is about to buy, with amounts to change and the sum.

use super::{
    button::Button,
    empty::Empty,
    icon::{Glyph, icon},
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// Money in the smallest unit, such as cents.
pub type Cents = u32;

#[derive(Clone)]
pub struct CartLine {
    /// Differs from that of all others.
    pub id: u64,
    pub name: String,
    /// Such as the size and the colour.
    pub detail: String,
    /// Of one.
    pub price: Cents,
    pub amount: u32,
    pub picture: Option<Widget>,
}

impl CartLine {
    /// One of it.
    #[must_use]
    pub fn new(id: u64, name: impl Into<String>, price: Cents) -> Self {
        Self {
            id,
            name: name.into(),
            detail: String::new(),
            price,
            amount: 1,
            picture: None,
        }
    }

    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    #[must_use]
    pub const fn amount(mut self, amount: u32) -> Self {
        self.amount = amount;
        self
    }

    /// Fills a square.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }
}

/// What all of `lines` cost, without the delivery.
#[must_use]
pub fn sum(lines: &[CartLine]) -> Cents {
    let costs = lines.iter().map(|line| line.price * line.amount);
    costs.sum()
}

/// The lines are a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ShoppingCart {
    lines: Signal<Vec<CartLine>>,
    delivery: Cents,
    free_from: Option<Cents>,
    money: Rc<dyn Fn(Cents) -> String>,
    on_pay: Rc<dyn Fn()>,
}

impl ShoppingCart {
    #[must_use]
    pub fn new(lines: Signal<Vec<CartLine>>, on_pay: impl Fn() + 'static) -> Self {
        Self {
            lines,
            delivery: 0,
            free_from: None,
            money: Rc::new(|cents| format!("${}.{:02}", cents / 100, cents % 100)),
            on_pay: Rc::new(on_pay),
        }
    }

    /// What the delivery costs, and the sum from which it is free, if any.
    #[must_use]
    pub const fn delivery(mut self, cost: Cents, free_from: Option<Cents>) -> Self {
        self.delivery = cost;
        self.free_from = free_from;
        self
    }

    /// Writes money. Defaults to dollars and cents.
    #[must_use]
    pub fn money(mut self, money: impl Fn(Cents) -> String + 'static) -> Self {
        self.money = Rc::new(money);
        self
    }

    fn change(&self, id: u64, change: impl Fn(&mut CartLine) + 'static) -> impl Fn() + 'static {
        let lines = self.lines.clone();
        move || {
            lines.update(|lines| {
                if let Some(line) = lines.iter_mut().find(|line| line.id == id) {
                    change(line);
                }
                lines.retain(|line| line.amount > 0);
            });
        }
    }

    fn amount(&self, theme: &Theme, line: &CartLine) -> Widget {
        let less = small(format!("One {} less", line.name), Glyph::Minus)
            .enabled(line.amount > 1)
            .on_press(self.change(line.id, |line| line.amount = line.amount.saturating_sub(1)));
        let more = small(format!("One {} more", line.name), Glyph::Plus)
            .on_press(self.change(line.id, |line| line.amount = line.amount.saturating_add(1)));
        let number = Text::new(line.amount.to_string()).style(Theme::label(theme.card_foreground));
        let number = Semantics::new(number).live_region(true);
        let number = SizedBox::new().width(24.0).child(Center::new(number));
        let row = Row::new([Widget::from(less), number.into(), more.into()])
            .main_axis_size(MainAxisSize::Min);
        Container::new()
            .height(32.0)
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row)
            .into()
    }

    fn line(&self, theme: &Theme, line: &CartLine) -> Widget {
        let picture = line.picture.clone().unwrap_or_else(|| {
            let sign = mark(Mark::Info, 20.0, theme.muted_foreground);
            Container::new()
                .color(theme.muted)
                .child(Center::new(sign))
                .into()
        });
        let picture = SizedBox::new()
            .width(64.0)
            .height(64.0)
            .child(ClipRRect::new(theme.radius, picture));
        let text = |text: &str, style| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let cost = (self.money)(line.price * line.amount);
        let top = Row::new([
            Widget::from(Expanded::new(text(
                &line.name,
                Theme::label(theme.card_foreground),
            ))),
            Text::new(cost)
                .style(Theme::label(theme.card_foreground))
                .into(),
        ])
        .spacing(8.0);
        let remove = Pressable::new(format!("Remove {}", line.name), |theme, state| {
            let color = if state.hovered {
                theme.destructive
            } else {
                theme.muted_foreground
            };
            Container::new()
                .width(32.0)
                .height(32.0)
                .child(Center::new(mark(Mark::Trash, 16.0, color)))
                .into()
        })
        .on_press(self.change(line.id, |line| line.amount = 0));
        let foot = Row::new([self.amount(theme, line), remove.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let texts = Column::new([
            Widget::from(top),
            text(&line.detail, Theme::small(theme.muted_foreground)).into(),
            SizedBox::new().height(6.0).into(),
            foot.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let row = Row::new([
            Widget::from(ExcludeSemantics::new(picture)),
            Expanded::new(texts).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(14.0);
        KeyedSubtree::new(ValueKey::new(line.id), row).into()
    }

    fn costs(&self, theme: &Theme, lines: &[CartLine]) -> Widget {
        let goods = sum(lines);
        let free = self.free_from.filter(|_| self.delivery > 0);
        let missing = free.map(|free| free.saturating_sub(goods));
        let delivery = if missing == Some(0) { 0 } else { self.delivery };
        let row = |name: &str, value: String, style: TextStyle| {
            Row::new([
                Text::new(name).style(style.clone()),
                Text::new(value).style(style),
            ])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .into()
        };
        let quiet = Theme::text(theme.muted_foreground);
        let strong = Theme::label(theme.card_foreground).font_weight(FontWeight::SEMI_BOLD);
        let shown = if delivery == 0 {
            "Free".into()
        } else {
            (self.money)(delivery)
        };
        let mut rows: Vec<Widget> = vec![
            row("Goods", (self.money)(goods), quiet.clone()),
            row("Delivery", shown, quiet.clone()),
        ];
        if let Some(missing) = missing.filter(|missing| *missing > 0) {
            let hint = format!("Free delivery for {} more", (self.money)(missing));
            rows.push(Text::new(hint).style(quiet.font_size(12.0)).into());
        }
        rows.push(row("Total", (self.money)(goods + delivery), strong));
        let pay = self.on_pay.clone();
        rows.push(SizedBox::new().height(4.0).into());
        rows.push(Button::new("Go to payment").on_press(move || pay()).into());
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let lines = self.lines.get();
        let title = Text::new("Your cart").style(Theme::title(theme.card_foreground));
        let title = Semantics::new(title).header(true);
        let count: u32 = lines.iter().map(|line| line.amount).sum();
        let count = match count {
            1 => "1 thing".to_string(),
            count => format!("{count} things"),
        };
        let count = Text::new(count).style(Theme::text(theme.muted_foreground));
        let head = Row::new([Widget::from(title), count.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let mut parts: Vec<Widget> = vec![head.into()];
        if lines.is_empty() {
            let hint = Empty::new("Nothing in here yet").description("What you add shows here.");
            parts.push(hint.into());
        } else {
            let line = || Container::new().height(1.0).color(theme.border).into();
            for one in &lines {
                parts.push(line());
                parts.push(self.line(theme, one));
            }
            parts.push(line());
            parts.push(self.costs(theme, &lines));
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        Container::new()
            .padding(EdgeInsets::all(20.0))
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

fn small(label: String, sign: Glyph) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let color = if state.hovered && state.enabled {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let sign = Opacity::new(
            if state.enabled { 1.0 } else { 0.4 },
            icon(sign, 14.0, color),
        );
        Container::new()
            .width(30.0)
            .height(30.0)
            .child(Center::new(sign))
            .into()
    })
}

impl From<ShoppingCart> for Widget {
    fn from(value: ShoppingCart) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
