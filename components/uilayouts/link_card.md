# Link card

A card whose picture makes room for a link when it is pointed at.

```sh
cargo incular add uilayouts/link_card
```

- Works with incular 0.1.6
- Also adds: drawing, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::link_card::LinkCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(260.0, 200.0),
        GradientStops::even(&[hex(0xe0_f2_fe), hex(0x7d_d3_fc)]),
    );
    let card = LinkCard::new(
        "Start a company",
        "Found it, issue shares and take payments.",
        "See how it works",
        Container::new().background(light),
        || {},
    );
    SizedBox::new().width(320.0).child(card).into()
}
```

## ui/uilayouts/link_card.rs

```rust
//! A card whose picture makes room for a link when it is pointed at.

use super::super::{
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// The whole card is the link. It is as wide as its parent.
#[derive(Clone)]
pub struct LinkCard {
    title: String,
    text: String,
    link: String,
    picture: Widget,
    color: Color,
    on_press: Rc<dyn Fn()>,
}

impl LinkCard {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        link: impl Into<String>,
        picture: impl Into<Widget>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            link: link.into(),
            picture: picture.into(),
            color: hex(0x25_63_eb),
            on_press: Rc::new(on_press),
        }
    }

    /// Of the light behind the picture.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// `up` is how far it is into being pointed at.
    fn draw(&self, theme: &Theme, up: f32) -> Widget {
        const HIGH: f32 = 220.0;
        const LINK: f32 = 28.0;
        let light = LinearGradient::new(
            Offset::ZERO,
            Offset::new(260.0, HIGH),
            GradientStops::even(&[self.color, super::super::drawing::fade(self.color, 0.0)]),
        );
        let light = Opacity::new(up, Container::new().background(light));
        let picture = ClipRRect::new(theme.radius, self.picture.clone());
        let picture = Positioned::new(picture)
            .left(up.mul_add(-6.0, 56.0))
            .right(0.0)
            .top(up.mul_add(-10.0, 36.0))
            .height(HIGH - 24.0);
        let stage = Stack::new([Positioned::fill(light), picture]).clip_behavior(Clip::HardEdge);
        let stage = Container::new()
            .width(f32::INFINITY)
            .height(up.mul_add(-LINK, HIGH))
            .color(theme.muted)
            .child(stage);
        let color = theme.popover_foreground;
        let link = Row::new([
            Text::new(self.link.clone())
                .style(Theme::label(color))
                .into(),
            icon(Glyph::ChevronRight, 14.0, color),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0);
        let link = SizedBox::new()
            .height(up * LINK)
            .child(Opacity::new(up, Align::new(Alignment::BOTTOM_LEFT, link)));
        let words = Column::new([
            Text::new(self.title.clone())
                .style(Theme::title(theme.card_foreground))
                .into(),
            Text::new(self.text.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
            Widget::from(link),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let parts = Column::new([
            Widget::from(ClipRRect::new(theme.radius, stage)),
            Padding::new(EdgeInsets::all(12.0), words).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .padding(EdgeInsets::all(8.0))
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

impl From<LinkCard> for Widget {
    fn from(value: LinkCard) -> Self {
        let (label, press) = (value.title.clone(), value.on_press.clone());
        let hint = format!("{} {}", value.text, value.link);
        Pressable::new(label, move |theme, state| {
            let up = if state.hovered || state.focus_visible {
                1.0
            } else {
                0.0
            };
            let (own, theme) = (value.clone(), *theme);
            glide(up, up, Duration::from_millis(250), move |up| {
                own.draw(&theme, up)
            })
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.link(true).description(hint.clone()))
        .on_press(move || press())
        .into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
