# Item carousel

Cards in a row to scroll through, each with something to do.

```sh
cargo incular add toolui/item_carousel
```

- Works with incular 0.1.6
- Also adds: button, icon, scroll_area, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::item_carousel::{CarouselItem, ItemCarousel};
use incular::prelude::*;

pub fn preview() -> Widget {
    let item = |name: &str, detail: &str, color: Color| {
        CarouselItem::new(name, detail, Container::new().color(color))
    };
    ItemCarousel::new(
        "Lamps under €100",
        "Add to cart",
        [
            item("Low Moon", "€48, brass", Color::rgba(253, 224, 71, 255)),
            item("Reed", "€72, oak", Color::rgba(134, 239, 172, 255)),
            item("Pebble", "€35, stone", Color::rgba(165, 180, 252, 255)),
            item("Harbour", "€89, steel", Color::rgba(125, 211, 252, 255)),
            item("Ember", "€64, copper", Color::rgba(253, 186, 116, 255)),
        ],
        |_| {},
    )
    .into()
}
```

## ui/toolui/item_carousel.rs

```rust
//! Cards in a row to scroll through, each with something to do.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        scroll_area::ScrollArea,
        theme::Theme,
    },
    panel::{heading, stack},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A thing with its picture, such as a product.
#[derive(Clone)]
pub struct CarouselItem {
    name: String,
    detail: String,
    picture: Widget,
}

impl CarouselItem {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        detail: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            picture: picture.into(),
        }
    }
}

/// `on_choose` is told whose button was pressed.
#[derive(Clone)]
pub struct ItemCarousel {
    title: String,
    action: String,
    items: Rc<[CarouselItem]>,
    on_choose: Rc<dyn Fn(usize)>,
}

const WIDE: f32 = 180.0;
const GAP: f32 = 12.0;

impl ItemCarousel {
    /// `action` is on the button of each card.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        action: impl Into<String>,
        items: impl IntoIterator<Item = CarouselItem>,
        on_choose: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            action: action.into(),
            items: items.into_iter().collect(),
            on_choose: Rc::new(on_choose),
        }
    }

    fn card(&self, index: usize, theme: &Theme) -> Widget {
        let (item, choose) = (&self.items[index], self.on_choose.clone());
        let one = |text: &String, style: TextStyle| {
            Text::new(text.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let button = Button::new(self.action.clone())
            .variant(ButtonVariant::Secondary)
            .on_press(move || choose(index));
        // The name of the thing tells the buttons apart.
        let button = Semantics::new(button).description(item.name.clone());
        let texts = stack(
            [
                one(&item.name, Theme::label(theme.card_foreground)),
                one(&item.detail, Theme::small(theme.muted_foreground)),
                SizedBox::new().height(10.0).into(),
                button.into(),
            ],
            0.0,
        );
        let picture = SizedBox::new().height(110.0).child(item.picture.clone());
        let all = stack(
            [
                picture.into(),
                Padding::new(EdgeInsets::all(12.0), texts).into(),
            ],
            0.0,
        );
        let round = BorderRadius::circular(theme.radius * 1.5);
        Container::new()
            .width(WIDE)
            .padding(EdgeInsets::all(1.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(round),
            )
            .child(ClipRRect::new(round, all))
            .into()
    }

    fn build(&self, scroll: &ScrollController, theme: &Theme) -> Widget {
        let cards = (0..self.items.len()).map(|index| self.card(index, theme));
        let cards = Row::new(cards)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(GAP);
        // Below the cards, there is room for the scrollbar.
        let cards = Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 12.0), cards);
        let cards = ScrollArea::new(cards)
            .horizontal()
            .controller(scroll.clone());
        let (own, scroll, theme) = (self.clone(), scroll.clone(), *theme);
        let head = Builder::new(move |_| {
            let (at, most) = (scroll.offset(), scroll.max_offset());
            let step = |label: &str, glyph: Glyph, more: bool, forward: bool| {
                let scroll = scroll.clone();
                Button::icon(label, move |color| icon(glyph, 16.0, color))
                    .variant(ButtonVariant::Outline)
                    .enabled(more)
                    .on_press(move || {
                        // To the start of a card, never past the ends.
                        let card = scroll.offset() / (WIDE + GAP);
                        let card = if forward {
                            (card + 0.01).floor() + 1.0
                        } else {
                            (card - 0.01).ceil() - 1.0
                        };
                        let to = (card * (WIDE + GAP)).clamp(0.0, scroll.max_offset());
                        scroll.animate_to(to, Duration::from_millis(300), Curve::EaseInOut);
                    })
            };
            Row::new([
                Widget::from(Expanded::new(heading(&theme, &own.title, None))),
                step("Back", Glyph::ChevronLeft, at > 1.0, false).into(),
                step("Further", Glyph::ChevronRight, most - at > 1.0, true).into(),
            ])
            .spacing(8.0)
            .into()
        });
        stack([head.into(), cards.into()], 12.0)
    }
}

impl From<ItemCarousel> for Widget {
    fn from(value: ItemCarousel) -> Self {
        if value.items.is_empty() {
            return SizedBox::shrink().into();
        }
        Self::with_mounted_value(ScrollController::new, move |scroll, context| {
            value.build(scroll, &Theme::of(context))
        })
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
