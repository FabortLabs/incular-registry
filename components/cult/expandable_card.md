# Expandable card

A card that shows more when it is pressed.

```sh
cargo incular add cult/expandable_card
```

- Works with incular 0.1.6
- Also adds: icon, motion, pressable, theme

## Usage

```rust
use crate::ui::{cult::expandable_card::ExpandableCard, theme::{Theme, hex}};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new().decoration(BoxDecoration::new().gradient(LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 160.0),
        GradientStops::even(&[hex(0x0f_76_6e), hex(0xa3_e6_35)]),
    )));
    let card = ExpandableCard::new(
        "Hill cabin",
        "Four beds, no neighbours",
        Signal::new(false),
        || {
            Builder::new(|context| {
                let style = Theme::text(Theme::of(context).muted_foreground);
                let text = "Wood for the stove is under the stairs. The path from the road \
                            takes ten minutes, or twenty with a suitcase.";
                Text::new(text).style(style).into()
            })
            .into()
        },
    )
    .picture(picture.child(SizedBox::expand()));
    SizedBox::new().width(320.0).child(card).into()
}
```

## ui/cult/expandable_card.rs

```rust
//! A card that shows more when it is pressed.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedSize, Transform},
};
use std::{rc::Rc, time::Duration};

/// As wide as its parent, which must bound it.
#[derive(Clone)]
pub struct ExpandableCard {
    title: String,
    summary: String,
    picture: Option<Widget>,
    open: Signal<bool>,
    more: Rc<dyn Fn() -> Widget>,
}

impl ExpandableCard {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        summary: impl Into<String>,
        open: Signal<bool>,
        more: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            summary: summary.into(),
            picture: None,
            open,
            more: Rc::new(more),
        }
    }

    /// Something at the top, which gets higher as the card opens.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn head(&self, theme: &Theme, state: Interaction, open: bool) -> Widget {
        let texts = Column::new([
            Text::new(self.title.clone()).style(Theme::title(theme.card_foreground)),
            Text::new(self.summary.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        let color = if state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let turn = if open { 0.5 } else { 0.0 };
        let arrow = icon(Glyph::ChevronDown, 16.0, color);
        let arrow = super::super::motion::glide(turn, turn, DURATION, move |turn| {
            Transform::rotation(turn * std::f32::consts::TAU, arrow.clone()).into()
        });
        let row = Row::new([Widget::from(Expanded::new(texts)), arrow])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        Padding::new(EdgeInsets::all(16.0), row).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let open = self.open.get();
        let toggle = self.open.clone();
        let own = self.clone();
        let head = Pressable::new(self.title.clone(), move |theme, state| {
            own.head(theme, state, open)
        })
        .radius(theme.radius)
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            toggle.update(|open| *open = !*open);
        });
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.picture.clone().map(|picture| {
            AnimatedContainer::new(DURATION)
                .height(if open { 160.0 } else { 96.0 })
                .clip_behavior(Clip::HardEdge)
                .child(picture)
                .into()
        }));
        parts.push(head.into());
        if open {
            let more = Padding::new(EdgeInsets::only(16.0, 0.0, 16.0, 16.0), (self.more)());
            parts.push(more.into());
        }
        let content = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let content = AnimatedSize::new(DURATION, content)
            .alignment(Alignment::TOP_CENTER)
            .clip_behavior(Clip::HardEdge);
        let radius = theme.radius * 1.5;
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border_radius(BorderRadius::circular(radius))
                    .box_shadow(Theme::elevation()),
            )
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(ClipRRect::new(radius, content))
            .into()
    }
}

/// How long it takes to open.
const DURATION: Duration = Duration::from_millis(250);

impl From<ExpandableCard> for Widget {
    fn from(value: ExpandableCard) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
