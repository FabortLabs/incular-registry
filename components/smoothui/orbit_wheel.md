# Orbit wheel

Things on a wheel. What is at the top is chosen.

```sh
cargo incular add smoothui/orbit_wheel
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::orbit_wheel::OrbitWheel;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |chosen, _| {
            let colors = [
                ("Coral", Color::rgba(251, 113, 133, 255)),
                ("Amber", Color::rgba(251, 191, 36, 255)),
                ("Lime", Color::rgba(163, 230, 53, 255)),
                ("Mint", Color::rgba(52, 211, 153, 255)),
                ("Sky", Color::rgba(56, 189, 248, 255)),
                ("Iris", Color::rgba(129, 140, 248, 255)),
                ("Plum", Color::rgba(192, 132, 252, 255)),
                ("Slate", Color::rgba(100, 116, 139, 255)),
            ];
            let colors = colors.map(|(name, color)| {
                let dot = Container::new().decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border_radius(BorderRadius::circular(26.0)),
                );
                (name, dot)
            });
            OrbitWheel::new("Colour", colors, chosen.clone())
                .size(280.0, 48.0)
                .into()
        },
    )
}
```

## ui/smoothui/orbit_wheel.rs

```rust
//! Things on a wheel. What is at the top is chosen.

use super::super::{letters::position, motion::glide, pressable::Pressable, theme::Theme};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Turn it with the pointer or the arrow keys, or press something on it.
#[derive(Clone)]
pub struct OrbitWheel {
    label: String,
    items: Rc<[(String, Widget)]>,
    chosen: Signal<usize>,
    size: f32,
    item: f32,
}

#[derive(Clone)]
struct Local {
    /// The turn of the wheel, counted in items: more than all after a round.
    turn: Signal<f32>,
    held: Signal<bool>,
    focus: FocusNode,
}

impl OrbitWheel {
    /// Each item has a name, which is written in the middle.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        items: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
        chosen: Signal<usize>,
    ) -> Self {
        let items = items.into_iter();
        Self {
            label: label.into(),
            items: items
                .map(|(name, item)| (name.into(), item.into()))
                .collect(),
            chosen,
            size: 280.0,
            item: 56.0,
        }
    }

    /// The width of the wheel and of the things on it. Defaults to 280 and 56.
    #[must_use]
    pub const fn size(mut self, size: f32, item: f32) -> Self {
        self.size = size;
        self.item = item;
        self
    }

    /// The nearest turn at which an item is at the top.
    fn turn_to(&self, turn: f32, index: usize) -> f32 {
        let count = position(self.items.len()).max(1.0);
        let by = (position(index) - turn + count / 2.0).rem_euclid(count) - count / 2.0;
        turn + by
    }

    fn at_top(&self, turn: f32) -> usize {
        let far = |index: usize| (self.turn_to(turn, index) - turn).abs();
        let all = 0..self.items.len();
        all.min_by(|one, two| far(*one).total_cmp(&far(*two)))
            .unwrap_or_default()
    }

    fn choose(&self, local: &Local, index: usize) {
        local.turn.update(|turn| *turn = self.turn_to(*turn, index));
        self.chosen.set(index);
    }

    fn wheel(&self, turn: f32, local: &Local) -> Widget {
        let count = position(self.items.len()).max(1.0);
        let radius = self.item.mul_add(-1.25, self.size) / 2.0;
        let items = self.items.iter().enumerate().map(|(index, (_, item))| {
            let angle = (position(index) - turn) / count * TAU;
            let at = Offset::new(
                angle.sin().mul_add(radius, (self.size - self.item) / 2.0),
                angle.cos().mul_add(-radius, (self.size - self.item) / 2.0),
            );
            let near = (1.0 - (self.turn_to(turn, index) - turn).abs()).max(0.0);
            let item = SizedBox::new()
                .width(self.item)
                .height(self.item)
                .child(item.clone());
            let item = Transform::scale(near.mul_add(0.25, 1.0), item);
            let (own, choose) = (self.clone(), local.clone());
            let item = GestureDetector::new(item)
                .exclude_from_semantics(true)
                .on_tap_up(move |_| own.choose(&choose, index));
            let item = Positioned::new(item).left(at.x).top(at.y);
            Widget::from(KeyedSubtree::new(ValueKey::new(index), item))
        });
        Stack::new(items).clip_behavior(Clip::None).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let count = self.items.len();
        let chosen = self.chosen.get();
        let turn = if local.held.get() {
            local.turn.get()
        } else {
            self.turn_to(local.turn.get(), chosen)
        };
        let time = Duration::from_millis(if local.held.get() { 0 } else { 400 });
        let (own, state) = (self.clone(), local.clone());
        let wheel = glide(turn, turn, time, move |turn| own.wheel(turn, &state));
        let name = self.items.get(chosen).map(|(name, _)| name.clone());
        let name = name.unwrap_or_default();
        let written = Text::new(name.clone())
            .style(Theme::title(theme.foreground))
            .align(TextAlign::Center);
        let hole = self.item.mul_add(-3.2, self.size).max(0.0);
        let written = SizedBox::new().width(hole).child(written);
        let ring = Container::new().decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(self.size / 2.0)),
        );
        let layers = [
            Widget::from(Positioned::fill(ring)),
            Positioned::fill(Center::new(written)).into(),
            Positioned::fill(wheel).into(),
        ];
        let size = self.size;
        let all = SizedBox::new()
            .width(size)
            .height(size)
            .child(Stack::new(layers).clip_behavior(Clip::None));
        let (down, moved, end, cancel) =
            (local.clone(), local.clone(), local.clone(), local.clone());
        let (drag, let_go) = (self.clone(), self.clone());
        let all = GestureDetector::new(ExcludeSemantics::new(all))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |_| down.focus.request_focus())
            .on_pan_update(move |event| {
                let angle = |at: Offset| (at.x - size / 2.0).atan2(size / 2.0 - at.y);
                let at = event.local_position;
                let by = angle(at) - angle(at - event.delta);
                let by = (by + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
                moved.held.set(true);
                moved
                    .turn
                    .update(|turn| *turn = (by / TAU).mul_add(-position(count), *turn));
                drag.chosen.set(drag.at_top(moved.turn.get_untracked()));
            })
            .on_pan_end(move |_| {
                let index = let_go.at_top(end.turn.get_untracked());
                let_go.choose(&end, index);
                end.held.set(false);
            })
            .on_pan_cancel(move || {
                cancel.held.set(false);
            });
        let all = Widget::from(all);
        let (own, keys) = (self.clone(), local.clone());
        Pressable::new(self.label.clone(), move |_, _| all.clone())
            .radius(size / 2.0)
            .focus_node(local.focus.clone())
            .semantics(move |semantics| {
                let value = format!("{name}, {} of {count}", chosen + 1);
                semantics.role(SemanticRole::Group).value(value)
            })
            .on_key(move |event| {
                let to = match event.code {
                    Code::ArrowRight | Code::ArrowDown => chosen + 1,
                    Code::ArrowLeft | Code::ArrowUp => chosen + count.saturating_sub(1),
                    _ => return false,
                };
                own.choose(&keys, to % count.max(1));
                true
            })
            .into()
    }
}

impl From<OrbitWheel> for Widget {
    fn from(value: OrbitWheel) -> Self {
        let chosen = value.chosen.clone();
        Self::with_mounted_value(
            move || Local {
                turn: Signal::new(position(chosen.get_untracked())),
                held: Signal::new(false),
                focus: FocusNode::new(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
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
