# Metadata list

Names and their values, such as the facts about an order.

```sh
cargo incular add astryx/metadata_list
```

- Works with incular 0.1.6
- Also adds: button, theme

## Usage

```rust
use crate::ui::{astryx::metadata_list::MetadataList, badge::{Badge, BadgeVariant}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let order = MetadataList::new("Order")
        .item(
            "Status",
            Badge::new("Shipped").variant(BadgeVariant::Secondary),
        )
        .text("Order", "4821")
        .text("Placed", "3 March 2026")
        .text("Carrier", "Royal Mail")
        .text("Weight", "1.2 kg")
        .limit(4);
    SizedBox::new().width(320.0).child(order).into()
}
```

## ui/astryx/metadata_list.rs

```rust
//! Names and their values, such as the facts about an order.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    theme::Theme,
};
use incular::prelude::*;

/// One column of facts, unless it is given more.
#[derive(Clone)]
pub struct MetadataList {
    label: String,
    items: Vec<(String, Fact)>,
    columns: usize,
    limit: Option<usize>,
}

#[derive(Clone)]
enum Fact {
    Text(String),
    Widget(Widget),
}

impl MetadataList {
    const NAME: f32 = 112.0;

    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
            columns: 1,
            limit: None,
        }
    }

    #[must_use]
    pub fn text(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.items.push((name.into(), Fact::Text(value.into())));
        self
    }

    /// A value of your own, such as a badge.
    #[must_use]
    pub fn item(mut self, name: impl Into<String>, value: impl Into<Widget>) -> Self {
        self.items.push((name.into(), Fact::Widget(value.into())));
        self
    }

    /// Puts the names above the values, in this many columns.
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Shows this many at first, with a button for the others.
    #[must_use]
    pub const fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    fn fact(&self, theme: &Theme, name: &str, fact: &Fact) -> Widget {
        let name = Text::new(name).style(Theme::text(theme.muted_foreground));
        let value = match fact {
            Fact::Text(text) => Text::new(text.clone())
                .style(Theme::text(theme.foreground))
                .into(),
            Fact::Widget(widget) => widget.clone(),
        };
        let value = Align::new(AlignmentDirectional::CENTER_START, value).height_factor(1.0);
        let fact: Widget = if self.columns == 1 {
            Row::new([
                Widget::from(SizedBox::new().width(Self::NAME).child(name)),
                Expanded::new(value).into(),
            ])
            .spacing(16.0)
            .into()
        } else {
            Column::new([Widget::from(name), value.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(2.0)
                .into()
        };
        Semantics::new(fact)
            .role(SemanticRole::ListItem)
            .container(true)
            .into()
    }

    fn build(&self, all: &Signal<bool>, theme: &Theme) -> Widget {
        let folds = self.limit.is_some_and(|limit| limit < self.items.len());
        let shown = match self.limit {
            Some(limit) if folds && !all.get() => limit,
            _ => self.items.len(),
        };
        let rows = self.items[..shown].chunks(self.columns).map(|items| {
            let mut row: Vec<Widget> = items
                .iter()
                .map(|(name, fact)| Expanded::new(self.fact(theme, name, fact)).into())
                .collect();
            // Facts of the last row stay under those above them.
            row.resize_with(self.columns, || Expanded::new(SizedBox::shrink()).into());
            Row::new(row)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(16.0)
        });
        let list = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let mut parts = vec![Widget::from(
            Semantics::new(list)
                .role(SemanticRole::List)
                .label(self.label.clone())
                .container(true)
                .explicit_child_nodes(true),
        )];
        if folds {
            let (open, toggle) = (all.get(), all.clone());
            let more = Button::new(if open { "Show less" } else { "Show more" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .into_pressable()
                .semantics(move |semantics| semantics.expanded(open))
                .on_press(move || {
                    toggle.set(!open);
                });
            parts.push(more.into());
        }
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    }
}

impl From<MetadataList> for Widget {
    fn from(value: MetadataList) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |all, context| value.build(all, &Theme::of(context)),
        )
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
