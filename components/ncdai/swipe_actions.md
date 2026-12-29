# Swipe actions

A row that slides aside to show what can be done with it.

```sh
cargo incular add ncdai/swipe_actions
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme

## Usage

```rust
use crate::ui::{
    icon::{Glyph, icon},
    item::Item, ncdai::swipe_actions::{SwipeAction, SwipeActions},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let row = |title: &str, text: &str| {
        let actions = [
            SwipeAction::new("Star", |color| icon(Glyph::Star, 16.0, color), || {}),
            SwipeAction::new("Delete", |color| icon(Glyph::Close, 16.0, color), || {})
                .destructive(),
        ];
        SwipeActions::new(76.0, Item::new(title).description(text), actions)
    };
    let rows = [
        row("Dinner on Friday?", "Drag this row to the left."),
        row("Your train tickets", "Two seats by the window.").open(),
    ];
    SizedBox::new()
        .width(360.0)
        .child(Column::new(rows).main_axis_size(MainAxisSize::Min))
        .into()
}
```

## ui/ncdai/swipe_actions.rs

```rust
//! A row that slides aside to show what can be done with it.

use super::super::{
    letters::position,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior, TweenAnimationBuilder},
};
use std::{rc::Rc, time::Duration};

/// How wide each action is.
const WIDTH: f32 = 80.0;

/// One thing to do with the row.
#[derive(Clone)]
pub struct SwipeAction {
    label: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    destructive: bool,
    on_press: Rc<dyn Fn()>,
}

impl SwipeAction {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            destructive: false,
            on_press: Rc::new(on_press),
        }
    }

    /// For actions that delete.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    fn button(&self, close: impl Fn() + 'static) -> Widget {
        let (drawn, on_press) = (self.clone(), self.on_press.clone());
        Pressable::new(self.label.clone(), move |theme, state| {
            let (fill, ink) = if drawn.destructive {
                (theme.destructive, theme.destructive_foreground)
            } else {
                (theme.secondary, theme.secondary_foreground)
            };
            let fill = if state.hovered {
                mix(fill, ink, 10)
            } else {
                fill
            };
            let label = Text::new(drawn.label.clone())
                .style(Theme::small(ink).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1));
            let content = Column::new([(drawn.icon)(ink), label.into()])
                .main_axis_alignment(MainAxisAlignment::Center)
                .spacing(4.0);
            Container::new().color(fill).child(content).into()
        })
        .radius(0.0)
        .on_press(move || {
            close();
            on_press();
        })
        .into()
    }
}

/// Drag the row towards its start to see the actions at its end. With the
/// keyboard, they show as soon as one of them has the focus.
#[derive(Clone)]
pub struct SwipeActions {
    child: Widget,
    height: f32,
    actions: Vec<SwipeAction>,
    open: bool,
}

#[derive(Clone)]
struct Local {
    open: Signal<bool>,
    /// How far the row is pulled while the pointer holds it.
    held: Signal<Option<f32>>,
}

impl SwipeActions {
    /// `child` is the row, `height` high and as wide as its parent.
    #[must_use]
    pub fn new(
        height: f32,
        child: impl Into<Widget>,
        actions: impl IntoIterator<Item = SwipeAction>,
    ) -> Self {
        Self {
            child: child.into(),
            height,
            actions: actions.into_iter().collect(),
            open: false,
        }
    }

    /// Shows the actions at first, as a hint that they are there.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let mirrored = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let forward = if mirrored { 1.0 } else { -1.0 };
        let room = position(self.actions.len()) * WIDTH;
        let (open, held) = (local.open.get(), local.held.get());
        let rest = if open { room } else { 0.0 };
        let target = held.unwrap_or(rest);

        let buttons = self.actions.iter().map(|action| {
            let open = local.open.clone();
            let button = action.button(move || {
                open.set(false);
            });
            SizedBox::new().width(WIDTH).child(button)
        });
        let buttons = Row::new(buttons)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let shown = local.open.clone();
        let escape = local.open.clone();
        let buttons = Focus::new(buttons)
            .can_request_focus(false)
            .include_semantics(false)
            .on_focus_change(move |inside| {
                shown.set(inside);
            })
            .on_key_event(move |_, event| {
                let closes = event.state.is_down() && event.code == Code::Escape;
                if closes && escape.set(false) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        let row = Container::new()
            .height(self.height)
            .color(theme.background)
            .child(self.child.clone());
        let row = Self::gestures(local, row, forward, room);
        let time = Duration::from_millis(if held.is_some() { 0 } else { 250 });
        let sliding = TweenAnimationBuilder::new(target, time, move |_, pulled, _| {
            Transform::translation(Offset::new(pulled * forward, 0.0), row.clone())
        })
        .curve(Curve::EaseOut);
        let stack = Stack::new([
            Widget::from(
                PositionedDirectional::new(buttons)
                    .end(0.0)
                    .top(0.0)
                    .bottom(0.0),
            ),
            Positioned::fill(sliding).into(),
        ]);
        ClipRect::new(SizedBox::new().height(self.height).child(stack)).into()
    }

    fn gestures(local: &Local, row: Container, forward: f32, room: f32) -> Widget {
        let (start, slide) = (local.clone(), local.clone());
        let (end, cancel) = (local.clone(), local.clone());
        GestureDetector::new(row)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_start(move |_| {
                let from = if start.open.get_untracked() {
                    room
                } else {
                    0.0
                };
                start.held.set(Some(from));
            })
            .on_horizontal_drag_update(move |details| {
                let from = slide.held.get_untracked().unwrap_or(0.0);
                let pulled = details.delta.x.mul_add(forward, from);
                slide.held.set(Some(pulled.clamp(0.0, room)));
            })
            .on_horizontal_drag_end(move |_| {
                let pulled = end.held.get_untracked().unwrap_or(0.0);
                end.open.set(pulled > room / 2.0);
                end.held.set(None);
            })
            .on_horizontal_drag_cancel(move || {
                cancel.held.set(None);
            })
            .into()
    }
}

impl From<SwipeActions> for Widget {
    fn from(value: SwipeActions) -> Self {
        let open = value.open;
        Self::with_mounted_value(
            move || Local {
                open: Signal::new(open),
                held: Signal::new(None),
            },
            move |local, context| value.build(local, context),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
