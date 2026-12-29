# Wheel picker

A drum of choices to turn until the right one is in the middle.

```sh
cargo incular add ncdai/wheel_picker
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme

## Usage

```rust
use crate::ui::ncdai::wheel_picker::{WheelPicker, WheelPickerGroup};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(9), Signal::new(6)),
        |(hour, minute), _| {
            let hours = (0..24).map(|hour| format!("{hour:02}"));
            let minutes = (0..12).map(|step| format!("{:02}", step * 5));
            let wheels = WheelPickerGroup::new([
                WheelPicker::new("Hour", hours, hour.clone()),
                WheelPicker::new("Minute", minutes, minute.clone()),
            ]);
            SizedBox::new().width(200.0).child(wheels).into()
        },
    )
}
```

## ui/ncdai/wheel_picker.rs

```rust
//! A drum of choices to turn until the right one is in the middle.

use super::super::{letters::position, pressable::Pressable, theme::Theme};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{
        BuildContext, HitTestBehavior, Listener, PointerSignalResolver, TweenAnimationBuilder,
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// The height of a choice.
const ROW: f32 = 36.0;

/// Bound to a signal with the index of the choice. Drag it, roll the
/// mouse wheel over it, click a choice, or use the up and down arrow keys, Home
/// and End.
///
/// Put several side by side in a [`WheelPickerGroup`] for a time or a date.
#[derive(Clone)]
pub struct WheelPicker {
    label: String,
    options: Rc<[String]>,
    chosen: Signal<usize>,
    around: u8,
}

impl WheelPicker {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        chosen: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            chosen,
            around: 2,
        }
    }

    /// How many choices show above and below the middle one. The default is 2.
    #[must_use]
    pub fn around(mut self, choices: u8) -> Self {
        self.around = choices.max(1);
        self
    }

    fn last(&self) -> usize {
        self.options.len().saturating_sub(1)
    }

    fn height(&self) -> f32 {
        f32::from(self.around).mul_add(2.0, 1.0) * ROW
    }

    /// The choice nearest to `turned`, which counts choices from the first.
    #[must_use]
    pub fn nearest(&self, turned: f32) -> usize {
        let near = (0..self.options.len()).min_by(|a, b| {
            let off = |index: usize| (position(index) - turned).abs();
            off(*a).total_cmp(&off(*b))
        });
        near.unwrap_or(0)
    }

    /// The choices when the drum has `turned` so far.
    fn drum(&self, theme: &Theme, turned: f32) -> Widget {
        let around = f32::from(self.around);
        let rows = self.options.iter().enumerate();
        let rows = rows.filter_map(|(index, option)| {
            let off = position(index) - turned;
            let far = off.abs() / (around + 1.0);
            if far >= 1.0 {
                return None;
            }
            // Rows farther round the drum are nearer to each other and flatter.
            let angle = off / (around + 1.0);
            let place = angle.mul_add(-0.22 * angle.abs(), angle) * (around + 1.0) * ROW;
            let color = theme
                .foreground
                .lerp_unclamped(theme.muted_foreground, off.abs().min(1.0));
            let text = Text::new(option.clone())
                .style(Theme::label(color).font_size(16.0))
                .max_lines(Some(1));
            let text = Transform::scale(far.mul_add(-0.3, 1.0), Center::new(text));
            let text = Opacity::new(far.mul_add(-far, 1.0), text);
            Some(
                Positioned::new(text)
                    .left(0.0)
                    .right(0.0)
                    .top(around.mul_add(ROW, place))
                    .height(ROW),
            )
        });
        Stack::new(rows).clip_behavior(Clip::HardEdge).into()
    }

    fn control(&self, held: &Signal<Option<f32>>, pointed: &Rc<Cell<Option<f32>>>) -> Widget {
        let index = self.chosen.get().min(self.last());
        let (held, last) = (held.get(), self.last());
        let spoken = self.options.get(index).cloned().unwrap_or_default();
        let (drawn, clicked, pointed) = (self.clone(), self.clone(), pointed.clone());
        let (key, up, down) = (
            self.chosen.clone(),
            self.chosen.clone(),
            self.chosen.clone(),
        );
        let next = (index + 1).min(last);
        let before = index.saturating_sub(1);
        Pressable::new(self.label.clone(), move |theme, _| {
            let (drum, theme) = (drawn.clone(), *theme);
            let time = Duration::from_millis(if held.is_some() { 0 } else { 250 });
            let turned = held.unwrap_or_else(|| position(index));
            let turning = TweenAnimationBuilder::new(turned, time, move |_, turned, _| {
                drum.drum(&theme, turned)
            })
            .curve(Curve::EaseOut);
            SizedBox::new().height(drawn.height()).child(turning).into()
        })
        .on_key(move |event| {
            let index = match event.code {
                Code::ArrowDown => next,
                Code::ArrowUp => before,
                Code::Home => 0,
                Code::End => last,
                _ => return false,
            };
            key.set(index);
            true
        })
        .on_press(move || {
            // Without a pointer there is nothing to choose by a press.
            if let Some(at) = pointed.take() {
                let from = f32::from(clicked.around).mul_add(-ROW, at);
                let rows = (from / ROW - 0.5).round();
                clicked.chosen.set(clicked.nearest(position(index) + rows));
            }
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(spoken.clone())
                .on_increase(move || {
                    up.set(next);
                })
                .on_decrease(move || {
                    down.set(before);
                })
        })
        .into()
    }

    fn build(&self, held: &Signal<Option<f32>>) -> Widget {
        let (picker, pulled) = (self.clone(), held.clone());
        // Where the pointer went down, for the choice there to be clicked.
        let pointed = Rc::new(Cell::new(None));
        let (at, down, dragged) = (pointed.clone(), pointed.clone(), pointed);
        let control = Builder::new(move |_| picker.control(&pulled, &at));
        let (start, slide, end) = (self.clone(), held.clone(), self.clone());
        let (begin, finish, cancel) = (held.clone(), held.clone(), held.clone());
        let last = position(self.last());
        let (wheel, rolled) = (self.clone(), Rc::new(Cell::new(0.0_f32)));
        let control = Listener::new(control)
            .on_pointer_down(move |event| down.set(Some(event.local_position.y)))
            .on_pointer_signal(move |event| {
                let (wheel, rolled) = (wheel.clone(), rolled.clone());
                // The page does not scroll too.
                PointerSignalResolver::register(&event, move |event| {
                    let mut rest = rolled.get() + event.local_scroll_delta.y;
                    let mut index = wheel.chosen.get_untracked().min(wheel.last());
                    if rest >= ROW {
                        index = (index + 1).min(wheel.last());
                        rest = 0.0;
                    } else if rest <= -ROW {
                        index = index.saturating_sub(1);
                        rest = 0.0;
                    }
                    rolled.set(rest);
                    wheel.chosen.set(index);
                });
            });
        GestureDetector::new(control)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_vertical_drag_start(move |_| {
                dragged.set(None);
                let index = start.chosen.get_untracked().min(start.last());
                begin.set(Some(position(index)));
            })
            .on_vertical_drag_update(move |details| {
                let turned = slide.get_untracked().unwrap_or(0.0) - details.delta.y / ROW;
                slide.set(Some(turned.clamp(0.0, last)));
            })
            .on_vertical_drag_end(move |_| {
                if let Some(turned) = finish.get_untracked() {
                    end.chosen.set(end.nearest(turned));
                }
                finish.set(None);
            })
            .on_vertical_drag_cancel(move || {
                cancel.set(None);
            })
            .into()
    }
}

/// Wheels side by side, with one band across the choices in the middle.
#[derive(Clone)]
pub struct WheelPickerGroup {
    wheels: Vec<WheelPicker>,
}

impl WheelPickerGroup {
    #[must_use]
    pub fn new(wheels: impl IntoIterator<Item = WheelPicker>) -> Self {
        Self {
            wheels: wheels.into_iter().collect(),
        }
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let band = Container::new().height(ROW).decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(theme.radius)),
        );
        let heights = self.wheels.iter().map(WheelPicker::height);
        let height = heights.fold(ROW, f32::max);
        let wheels = self.wheels.iter().cloned().map(Expanded::new);
        let wheels = Row::new(wheels).cross_axis_alignment(CrossAxisAlignment::Center);
        SizedBox::new()
            .height(height)
            .child(Stack::new([
                Widget::from(
                    Positioned::new(band)
                        .left(0.0)
                        .right(0.0)
                        .top((height - ROW) / 2.0),
                ),
                Positioned::fill(wheels).into(),
            ]))
            .into()
    }
}

impl From<WheelPicker> for Widget {
    fn from(value: WheelPicker) -> Self {
        Self::with_mounted_value(|| Signal::new(None), move |held, _| value.build(held))
    }
}

impl From<WheelPickerGroup> for Widget {
    fn from(value: WheelPickerGroup) -> Self {
        Builder::new(move |context| value.build(context)).into()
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
