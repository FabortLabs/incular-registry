# Order summary

What is being bought, and what it costs.

```sh
cargo incular add toolui/order_summary
```

- Works with incular 0.1.6
- Also adds: separator, theme, toolui/panel

## Usage

```rust
use crate::ui::{theme::hex, toolui::order_summary::{OrderItem, OrderSummary}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = |color| Container::new().color(color);
    let items = [
        OrderItem::new("Desk lamp", "€48.00")
            .detail("Green, 1 piece")
            .picture(picture(hex(0x3c_82_6a))),
        OrderItem::new("Notebook", "€18.00")
            .detail("Lined, 3 pieces")
            .picture(picture(hex(0xc8_78_46))),
    ];
    let summary = OrderSummary::new("Your order", items, "€70.90")
        .costs([("Subtotal", "€66.00"), ("Shipping", "€4.90")]);
    SizedBox::new().width(400.0).child(summary).into()
}
```

## ui/toolui/order_summary.rs

```rust
//! What is being bought, and what it costs.

use super::{
    super::{separator::Separator, theme::Theme},
    panel::{fact, heading, panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct OrderItem {
    name: String,
    price: String,
    detail: Option<String>,
    picture: Option<Widget>,
}

impl OrderItem {
    /// `price` is shown as given, such as `€12.00`.
    #[must_use]
    pub fn new(name: impl Into<String>, price: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            price: price.into(),
            detail: None,
            picture: None,
        }
    }

    /// The size, the quantity and the like.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Shown 48 wide and high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const PICTURE: f32 = 48.0;
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.picture.clone().map(|picture| {
            SizedBox::new()
                .width(PICTURE)
                .height(PICTURE)
                .child(ClipRRect::new(theme.radius, picture))
                .into()
        }));
        let mut lines: Vec<Widget> = vec![
            Text::new(self.name.clone())
                .style(Theme::label(theme.card_foreground))
                .into(),
        ];
        lines.extend(self.detail.clone().map(|detail| {
            Text::new(detail)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        parts.push(Expanded::new(stack(lines, 0.0)).into());
        parts.push(
            Text::new(self.price.clone())
                .style(Theme::text(theme.card_foreground))
                .into(),
        );
        Row::new(parts).spacing(12.0).into()
    }
}

#[derive(Clone)]
pub struct OrderSummary {
    title: String,
    items: Rc<[OrderItem]>,
    costs: Rc<[(String, String)]>,
    total: String,
}

impl OrderSummary {
    /// `total` is shown as given: this does not add up prices.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        items: impl IntoIterator<Item = OrderItem>,
        total: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
            costs: Rc::default(),
            total: total.into(),
        }
    }

    /// Lines above the total, such as shipping and tax.
    #[must_use]
    pub fn costs(
        mut self,
        costs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        self.costs = costs
            .into_iter()
            .map(|(name, price)| (name.into(), price.into()))
            .collect();
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let strong = |text: &str| Text::new(text).style(Theme::title(theme.card_foreground));
        let total = Row::new([
            Widget::from(Expanded::new(strong("Total"))),
            strong(&self.total).into(),
        ]);
        let mut costs: Vec<Widget> = self
            .costs
            .iter()
            .map(|(name, price)| fact(theme, name, price))
            .collect();
        costs.push(total.into());
        let parts = [
            heading(theme, &self.title, None),
            stack(self.items.iter().map(|item| item.build(theme)), 12.0),
            Separator::horizontal().into(),
            stack(costs, 8.0),
        ];
        panel(theme, &self.title, stack(parts, 16.0))
    }
}

impl From<OrderSummary> for Widget {
    fn from(value: OrderSummary) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
