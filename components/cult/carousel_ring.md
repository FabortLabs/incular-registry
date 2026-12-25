# Carousel ring

Cards on a ring that turns when it is dragged.

```sh
cargo incular add cult/carousel_ring
```

- Works with incular 0.1.6
- Also adds: icon, motion, pressable

## Usage

```rust
use crate::ui::cult::carousel_ring::CarouselRing;
use crate::ui::theme::{Theme, hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let cards = [
        ("Coast", 0x02_84_c7, 0x22_d3_ee),
        ("Forest", 0x15_80_3d, 0x0084_cc16),
        ("Desert", 0xc2_41_0c, 0xfa_cc_15),
        ("Dusk", 0x6d_28_d9, 0xf4_72_b6),
        ("Snow", 0x47_55_69, 0xcb_d5_e1),
    ];
    let cards = cards.map(|(name, from, to)| {
        let light = LinearGradient::new(
            Offset::ZERO,
            Offset::new(140.0, 180.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        let text = Text::new(name).style(Theme::title(Color::WHITE));
        let card = Container::new()
            .decoration(
                BoxDecoration::new()
                    .gradient(light)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Center::new(text));
        (name, card)
    });
    CarouselRing::new("Places", cards).into()
}
```

## ui/cult/carousel_ring.rs

```rust
//! Cards on a ring that turns when it is dragged.

use super::super::{
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, IgnorePointer, KeyedSubtree},
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Drag it, or use its buttons. The card in front is the only one that takes
/// presses.
#[derive(Clone)]
pub struct CarouselRing {
    label: String,
    cards: Rc<[(String, Widget)]>,
    card: Size,
}

impl CarouselRing {
    /// Each card has a name, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        cards: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
    ) -> Self {
        let cards = cards.into_iter();
        Self {
            label: label.into(),
            cards: cards
                .map(|(name, card)| (name.into(), card.into()))
                .collect(),
            card: Size::new(140.0, 180.0),
        }
    }

    /// The size of the card in front. Defaults to 140 by 180.
    #[must_use]
    pub fn card(mut self, width: f32, height: f32) -> Self {
        self.card = Size::new(width, height);
        self
    }

    fn count(&self) -> f32 {
        f32::from(u16::try_from(self.cards.len()).unwrap_or(u16::MAX)).max(1.0)
    }

    /// The card in front when the ring has turned by so many cards.
    fn front(&self, turned: f32) -> usize {
        let count = self.count();
        let place = turned.round().rem_euclid(count);
        (0_u16..)
            .zip(&*self.cards)
            .position(|(index, _)| (f32::from(index) - place).abs() < 0.5)
            .unwrap_or_default()
    }

    /// The ring with the card at `turned` in front.
    fn ring(&self, turned: f32) -> Widget {
        /// How far the ring goes to each side, as a share of a card's width.
        const REACH: f32 = 1.05;
        let count = self.count();
        let front = self.front(turned);
        let cards = (0_u16..).zip(&*self.cards).enumerate();
        let mut places: Vec<(f32, Widget)> = cards
            .map(|(place, (index, (name, card)))| {
                let angle = (f32::from(index) - turned) / count * TAU;
                let near = angle.cos();
                let size = 0.2_f32.mul_add(near, 0.8);
                let light = 0.4_f32.mul_add(near, 0.6);
                let side = angle.sin() * self.card.width * REACH;
                let card = SizedBox::new()
                    .width(self.card.width)
                    .height(self.card.height)
                    .child(card.clone());
                let is_front = place == front;
                let card = Semantics::new(IgnorePointer::new(card).ignoring(!is_front))
                    .container(true)
                    .label(name.clone());
                let card = ExcludeSemantics::new(card).excluding(!is_front);
                let card = Transform::scale(size, Opacity::new(light, card));
                let card = Transform::translation(Offset::new(side, 0.0), card);
                (near, KeyedSubtree::new(ValueKey::new(place), card).into())
            })
            .collect();
        // What is in front is drawn last.
        places.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        let width = 2.0_f32.mul_add(REACH * self.card.width, self.card.width);
        SizedBox::new()
            .width(width)
            .height(self.card.height)
            .child(
                Stack::new(places.into_iter().map(|(_, card)| card)).alignment(Alignment::CENTER),
            )
            .into()
    }

    fn build(&self, turned: &Signal<f32>) -> Widget {
        let shown = turned.get();
        let own = self.clone();
        let ring = glide(shown, shown, Duration::from_millis(350), move |at| {
            own.ring(at)
        });
        let (drag, end) = (turned.clone(), turned.clone());
        let width = self.card.width;
        let ring = GestureDetector::new(ring)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_update(move |details| {
                drag.update(|turned| *turned -= details.delta.x / width);
            })
            .on_horizontal_drag_end(move |_| {
                end.update(|turned| *turned = turned.round());
            });
        let button = |name: &str, glyph, by: f32| {
            let turned = turned.clone();
            Pressable::new(name, move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                Padding::new(EdgeInsets::all(8.0), icon(glyph, 16.0, color)).into()
            })
            .on_press(move || {
                turned.update(|turned| *turned = turned.round() + by);
            })
        };
        let buttons = Row::new([
            button("Previous", Glyph::ChevronLeft, -1.0),
            button("Next", Glyph::ChevronRight, 1.0),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        let all = Column::new([Widget::from(ring), buttons.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<CarouselRing> for Widget {
    fn from(value: CarouselRing) -> Self {
        Self::with_mounted_value(|| Signal::new(0.0), move |turned, _| value.build(turned))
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
