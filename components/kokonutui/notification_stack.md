# Notification stack

Messages in a pile that spreads out under the pointer.

```sh
cargo incular add kokonutui/notification_stack
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, motion, theme

## Usage

```rust
use crate::ui::{
    icons::lucide, kokonutui::notification_stack::{Notification, NotificationStack},
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let all = [
                (
                    "Parcel at the door",
                    "Left with the neighbour",
                    "now",
                    lucide::SHOPPING_CART,
                ),
                (
                    "Rehearsal moved",
                    "Thursday at seven",
                    "9 min",
                    lucide::CALENDAR,
                ),
                (
                    "Three new readers",
                    "They like the maps",
                    "1 h",
                    lucide::USERS,
                ),
                ("Backup done", "Nothing to do", "3 h", lucide::ARCHIVE),
            ];
            let all = (0..).zip(all).map(|(id, (title, text, time, icon))| {
                Notification::new(id, title, text, time, move |color| {
                    vector(icon, 18.0, color)
                })
            });
            Signal::new(all.collect())
        },
        |all, _| NotificationStack::new(all.clone()).into(),
    )
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/calendar icons/lucide/shopping-cart icons/lucide/users`

## ui/kokonutui/notification_stack.rs

```rust
//! Messages in a pile that spreads out under the pointer.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedPositioned, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Notification {
    id: u32,
    title: String,
    text: String,
    time: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
}

impl Notification {
    /// `id` tells it from the others.
    #[must_use]
    pub fn new(
        id: u32,
        title: impl Into<String>,
        text: impl Into<String>,
        time: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            text: text.into(),
            time: time.into(),
            icon: Rc::new(icon),
        }
    }
}

/// The newest is first. The pile takes the room that it needs when it is
/// spread out, with up to `most` messages.
#[derive(Clone)]
pub struct NotificationStack {
    notifications: Signal<Vec<Notification>>,
    most: usize,
}

const WIDTH: f32 = 340.0;
const HEIGHT: f32 = 68.0;
const GAP: f32 = 8.0;

impl NotificationStack {
    #[must_use]
    pub const fn new(notifications: Signal<Vec<Notification>>) -> Self {
        Self {
            notifications,
            most: 4,
        }
    }

    /// How many are shown. Defaults to 4.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    fn card(&self, one: &Notification, theme: &Theme) -> Widget {
        let words = Column::new([
            Text::new(one.title.clone())
                .style(Theme::label(theme.popover_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
            Text::new(one.text.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let picture = Container::new()
            .width(36.0)
            .height(36.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(9.0)),
            )
            .child((one.icon)(theme.foreground));
        let (all, id) = (self.notifications.clone(), one.id);
        let label = format!("Dismiss {}", one.title);
        let close = Button::icon(label, |color| icon(Glyph::Close, 14.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || all.update(|all| all.retain(|other| other.id != id)));
        let time = Text::new(one.time.clone()).style(Theme::small(theme.muted_foreground));
        let line = Row::new([
            Widget::from(picture),
            Expanded::new(words).into(),
            time.into(),
            close.into(),
        ])
        .spacing(10.0);
        Container::new()
            .width(WIDTH)
            .height(HEIGHT)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .decoration(
                theme
                    .popover_decoration()
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(line)
            .into()
    }

    fn build(&self, [hovered, focused]: &[Signal<bool>; 2], theme: &Theme) -> Widget {
        let all = self.notifications.get();
        let spread = hovered.get() | focused.get();
        let shown = all.iter().take(self.most).enumerate();
        let cards = shown.map(|(index, one)| {
            let deep = position(index);
            // In the pile, the ones behind are a little lower and smaller.
            let (top, size, light) = if spread {
                (deep * (HEIGHT + GAP), 1.0, 1.0)
            } else {
                let light = if index < 3 { 1.0 } else { 0.0 };
                (deep * 10.0, deep.mul_add(-0.05, 1.0), light)
            };
            let card = self.card(one, theme);
            let hidden = !spread && index > 0;
            let card = Widget::from(ExcludeSemantics::new(card).excluding(hidden));
            let quick = Duration::from_millis(300);
            let card = glide(size, size, quick, move |size| {
                Transform::scale(size, Opacity::new(light, card.clone()))
                    .alignment(Alignment::BOTTOM_CENTER)
                    .into()
            });
            // Moved by its place, so that it is pressed where it is seen.
            let card = AnimatedPositioned::new(quick, card).left(0.0).top(top);
            KeyedSubtree::new(ValueKey::new(one.id), card)
        });
        // The first one is painted last.
        let mut cards: Vec<KeyedSubtree> = cards.collect();
        cards.reverse();
        let count = position(all.len().min(self.most).max(1));
        let height = if spread {
            count.mul_add(HEIGHT + GAP, -GAP)
        } else {
            (count - 1.0).min(2.0).mul_add(10.0, HEIGHT)
        };
        let pile = SizedBox::new()
            .width(WIDTH)
            .height(height)
            .child(Stack::new(cards).clip_behavior(Clip::None));
        let (enter, leave, focus) = (hovered.clone(), hovered.clone(), focused.clone());
        let pile = MouseRegion::new(pile)
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                leave.set(false);
            });
        let pile = Focus::new(pile)
            .can_request_focus(false)
            .include_semantics(false)
            .on_focus_change(move |here| {
                focus.set(here);
            });
        let room = position(self.most).mul_add(HEIGHT + GAP, -GAP);
        let pile = Align::new(Alignment::TOP_CENTER, pile).width_factor(1.0);
        let pile = SizedBox::new().height(room).child(pile);
        Semantics::new(pile)
            .role(SemanticRole::Group)
            .label("Notifications")
            .value(format!("{}", all.len()))
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<NotificationStack> for Widget {
    fn from(value: NotificationStack) -> Self {
        Self::with_mounted_value(
            || [Signal::new(false), Signal::new(false)],
            move |here, context| value.build(here, &Theme::of(context)),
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
