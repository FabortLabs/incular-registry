# Pendulum badge

A name badge on a ribbon, which swings when it is pushed.

```sh
cargo incular add smoothui/pendulum_badge
```

- Works with incular 0.1.6
- Also adds: code_block, letters, pressable, theme

## Usage

```rust
use crate::ui::smoothui::pendulum_badge::PendulumBadge;
use incular::prelude::*;

pub fn preview() -> Widget {
    PendulumBadge::new("Noor Haddad", "Speaker", "No. 0147").into()
}
```

## Examples

### Another colour

```rust
use crate::ui::smoothui::pendulum_badge::PendulumBadge;
use incular::prelude::*;

pub fn color() -> Widget {
    PendulumBadge::new("Sam Rivera", "Volunteer", "No. 0032")
        .color(Color::rgba(4, 120, 87, 255))
        .into()
}
```

## ui/smoothui/pendulum_badge.rs

```rust
//! A name badge on a ribbon, which swings when it is pushed.

use super::super::{
    code_block::code_style,
    letters::run,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::time::Duration;

/// Drag it to the side and let go, or press it.
#[derive(Clone, Debug)]
pub struct PendulumBadge {
    name: String,
    detail: String,
    serial: String,
    color: Color,
}

const RIBBON: f32 = 86.0;
const WIDTH: f32 = 190.0;
const HEIGHT: f32 = 230.0;
/// The seconds until it hangs still.
const TIME: f32 = 5.0;

struct Local {
    held: Signal<Option<f32>>,
    /// How often it was let go, and from which angle.
    swings: Signal<(u16, f32)>,
}

impl PendulumBadge {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        detail: impl Into<String>,
        serial: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            serial: serial.into(),
            color: hex(0x0043_38ca),
        }
    }

    /// The colour of the ribbon and the top of the badge.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn card(&self, theme: &Theme) -> Widget {
        let slot = Container::new().width(34.0).height(7.0).decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border_radius(BorderRadius::circular(3.5)),
        );
        let top = Container::new()
            .height(46.0)
            .color(self.color)
            .alignment(Alignment::CENTER)
            .child(slot);
        let name = Text::new(self.name.clone())
            .style(Theme::title(theme.card_foreground).font_size(24.0))
            .align(TextAlign::Center);
        let detail = Text::new(self.detail.clone())
            .style(Theme::text(theme.muted_foreground))
            .align(TextAlign::Center);
        let serial = Text::new(self.serial.clone()).style(code_style(theme.muted_foreground));
        let words = Column::new([
            Widget::from(Expanded::new(Center::new(
                Column::new([name, detail])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(6.0),
            ))),
            serial.into(),
        ]);
        let words = Padding::new(EdgeInsets::all(14.0), words);
        let card = Column::new([Widget::from(top), Expanded::new(words).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let corners = BorderRadius::circular(14.0);
        Container::new()
            .width(WIDTH)
            .height(HEIGHT)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(corners)
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(corners, card))
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let ribbon = Container::new()
            .width(18.0)
            .height(RIBBON)
            .color(self.color);
        let card = self.card(theme);
        let name = format!("Swing the badge of {}", self.name);
        let about = format!("{}, {}", self.detail, self.serial);
        let swing = local.swings.clone();
        let badge = Pressable::new(name, move |_, _| ExcludeSemantics::new(card.clone()).into());
        let badge = badge
            .radius(14.0)
            .semantics(move |semantics| semantics.description(about.clone()))
            .on_press(move || {
                swing.update(|swings| *swings = (swings.0.wrapping_add(1), 0.35));
            });
        let badge =
            Column::new([Widget::from(ribbon), badge.into()]).main_axis_size(MainAxisSize::Min);
        let badge = Widget::from(badge);
        let (count, from) = local.swings.get();
        let hung = move |angle: f32| {
            Widget::from(Transform::rotation(angle, badge.clone()).alignment(Alignment::TOP_CENTER))
        };
        let shown = match local.held.get() {
            Some(angle) => hung(angle),
            None => run(
                f32::from(count),
                Duration::from_secs_f32(TIME),
                move |phase| {
                    let time = (1.0 - (f32::from(count) - phase).clamp(0.0, 1.0)) * TIME;
                    // It comes to rest at the very end.
                    let still = 1.0 - time / TIME;
                    hung(from * (time * 5.2).cos() * (-time * 0.7).exp() * still)
                },
            ),
        };
        let (moved, end, cancel) = (local.held.clone(), local.held.clone(), local.held.clone());
        let let_go = local.swings.clone();
        let shown = GestureDetector::new(shown)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                let at = event.local_position;
                let angle = -(at.x - WIDTH / 2.0).atan2(at.y.max(40.0));
                moved.set(Some(angle.clamp(-0.9, 0.9)));
            })
            .on_pan_end(move |_| {
                if let Some(angle) = end.get_untracked() {
                    let_go.update(|swings| *swings = (swings.0.wrapping_add(1), angle));
                }
                end.set(None);
            })
            .on_pan_cancel(move || {
                cancel.set(None);
            });
        SizedBox::new()
            .width(WIDTH)
            .height(RIBBON + HEIGHT)
            .child(shown)
            .into()
    }
}

impl From<PendulumBadge> for Widget {
    fn from(value: PendulumBadge) -> Self {
        let local = || Local {
            held: Signal::new(None),
            swings: Signal::new((0, 0.0)),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
