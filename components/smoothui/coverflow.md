# Coverflow

Pictures in a row that turn towards you as they come to the front.

```sh
cargo incular add smoothui/coverflow
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::coverflow::Coverflow;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn cover(from: Color, to: Color) -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(150.0, 150.0),
        GradientStops::even(&[from, to]),
    );
    Container::new()
        .decoration(
            BoxDecoration::new()
                .gradient(light)
                .border_radius(BorderRadius::circular(8.0)),
        )
        .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2),
        |front, _| {
            Coverflow::new(
                "Albums",
                [
                    (
                        "Low Tide",
                        Color::rgba(14, 165, 233, 255),
                        Color::rgba(30, 58, 138, 255),
                    ),
                    (
                        "Paper Moon",
                        Color::rgba(250, 204, 21, 255),
                        Color::rgba(234, 88, 12, 255),
                    ),
                    (
                        "Night Bus",
                        Color::rgba(167, 139, 250, 255),
                        Color::rgba(76, 29, 149, 255),
                    ),
                    (
                        "Orchard",
                        Color::rgba(163, 230, 53, 255),
                        Color::rgba(21, 128, 61, 255),
                    ),
                    (
                        "Red Dust",
                        Color::rgba(251, 113, 133, 255),
                        Color::rgba(136, 19, 55, 255),
                    ),
                ]
                .map(|(name, from, to)| (name, cover(from, to))),
                front.clone(),
            )
            .into()
        },
    )
}
```

## ui/smoothui/coverflow.rs

```rust
//! Pictures in a row that turn towards you as they come to the front.

use super::super::{
    letters::position,
    motion::{glide, turned},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// Drag it, press a picture at its side, or use the arrow keys.
#[derive(Clone)]
pub struct Coverflow {
    label: String,
    covers: Rc<[(String, Widget)]>,
    front: Signal<usize>,
    size: Size,
}

impl Coverflow {
    /// Each picture has a name, which is written below it when it is in front.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        covers: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
        front: Signal<usize>,
    ) -> Self {
        let covers = covers.into_iter();
        Self {
            label: label.into(),
            covers: covers
                .map(|(name, cover)| (name.into(), cover.into()))
                .collect(),
            front,
            size: Size::new(150.0, 150.0),
        }
    }

    /// The size of a picture. Defaults to 150 by 150.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// All pictures, with the one at `at` in front.
    fn flow(&self, at: f32) -> Widget {
        let (wide, high) = (self.size.width, self.size.height);
        let mut covers: Vec<(f32, Widget)> = self
            .covers
            .iter()
            .enumerate()
            .map(|(index, (_, cover))| {
                let far = position(index) - at;
                let near = far.clamp(-1.0, 1.0);
                let cover = SizedBox::new()
                    .width(wide)
                    .height(high)
                    .child(cover.clone());
                // Those at the side stand close together, away from the front.
                let side = near.mul_add(wide * 0.5, far * wide * 0.32);
                let choose = self.front.clone();
                // It takes presses where it is seen: inside of the moves.
                let cover = GestureDetector::new(turned(cover.into(), -near, 0.0))
                    .behavior(HitTestBehavior::Opaque)
                    .on_tap_up(move |_| {
                        choose.set(index);
                    });
                let light = (far.abs() - 2.0).mul_add(-0.5, 1.0).clamp(0.0, 1.0);
                let cover = Transform::scale(near.abs().mul_add(-0.16, 1.0), cover);
                let cover = Opacity::new(light, cover);
                let cover = Transform::translation(Offset::new(side, 0.0), cover);
                let cover = KeyedSubtree::new(ValueKey::new(index), cover);
                (-far.abs(), cover.into())
            })
            .collect();
        covers.sort_by(|(one, _), (two, _)| one.total_cmp(two));
        let covers = Stack::new(covers.into_iter().map(|(_, cover)| cover))
            .alignment(Alignment::CENTER)
            .clip_behavior(Clip::None);
        SizedBox::new()
            .width(wide * 2.9)
            .height(high)
            .child(covers)
            .into()
    }

    fn build(&self, drag: &Signal<Option<f32>>, focus: &FocusNode, theme: &Theme) -> Widget {
        let count = self.covers.len();
        let last = count.saturating_sub(1);
        let front = self.front.get().min(last);
        let place = drag.get().unwrap_or_else(|| position(front));
        let own = self.clone();
        let flow = glide(place, place, Duration::from_millis(420), move |at| {
            own.flow(at)
        });
        let (moved, end, cancel) = (drag.clone(), drag.clone(), drag.clone());
        let (chosen, step, held) = (self.front.clone(), self.size.width * 0.7, focus.clone());
        let flow = GestureDetector::new(ExcludeSemantics::new(flow))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_down(move |_| held.request_focus())
            .on_horizontal_drag_update(move |event| {
                let at = moved.get_untracked().unwrap_or_else(|| position(front));
                let at = at - event.delta.x / step;
                moved.set(Some(at.clamp(-0.4, position(last) + 0.4)));
            })
            .on_horizontal_drag_end(move |_| {
                if let Some(at) = end.get_untracked() {
                    let nearest = (0..count).min_by(|one, two| {
                        let far = |index: usize| (position(index) - at).abs();
                        far(*one).total_cmp(&far(*two))
                    });
                    chosen.set(nearest.unwrap_or_default());
                }
                end.set(None);
            })
            .on_horizontal_drag_cancel(move || {
                cancel.set(None);
            });
        let name = self.covers.get(front).map(|(name, _)| name.clone());
        let name = name.unwrap_or_default();
        let written = Text::new(name.clone()).style(Theme::label(theme.foreground));
        let all = Column::new([Widget::from(flow), ExcludeSemantics::new(written).into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        let all = Widget::from(all);
        let keys = self.front.clone();
        Pressable::new(self.label.clone(), move |_, _| all.clone())
            .radius(theme.radius)
            .focus_node(focus.clone())
            .semantics(move |semantics| {
                let value = format!("{name}, {} of {count}", front + 1);
                semantics.role(SemanticRole::Group).value(value)
            })
            .on_key(move |event| {
                let to = match event.code {
                    Code::ArrowLeft => front.saturating_sub(1),
                    Code::ArrowRight => (front + 1).min(last),
                    Code::Home => 0,
                    Code::End => last,
                    _ => return false,
                };
                keys.set(to);
                true
            })
            .into()
    }
}

impl From<Coverflow> for Widget {
    fn from(value: Coverflow) -> Self {
        Self::with_mounted_value(
            || (Signal::new(None), FocusNode::new()),
            move |(drag, focus), context| value.build(drag, focus, &Theme::of(context)),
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
