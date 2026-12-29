# Detent dial

A knob that clicks into one of a few modes.

```sh
cargo incular add smoothui/detent_dial
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::detent_dial::{DetentDial, Mode};
use incular::prelude::*;

pub fn preview() -> Widget {
    let modes = [
        Mode::new("Quick", "Answers at once, from memory."),
        Mode::new("Balanced", "Thinks a little before it answers."),
        Mode::new("Deep", "Takes its time and checks its work."),
    ];
    DetentDial::new("Answer mode", Signal::new(1), modes).into()
}
```

## ui/smoothui/detent_dial.rs

```rust
//! A knob that clicks into one of a few modes.

use super::super::{
    drawing::{drawing, square, stroke},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{rc::Rc, time::Duration};

/// What the knob can point at.
#[derive(Clone, Debug)]
pub struct Mode {
    name: String,
    description: String,
}

impl Mode {
    #[must_use]
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

const SIZE: Size = Size {
    width: 260.0,
    height: 140.0,
};
const KNOB: f32 = 84.0;
/// The middle of the knob.
const MIDDLE: Offset = Offset { x: 130.0, y: 92.0 };
/// How far the knob turns to either side of the top, in radians.
const REACH: f32 = 1.15;

/// Turn it by dragging, with the arrow keys, or press the name of a mode.
/// The place of the mode is a signal you own. It has room for about five.
#[derive(Clone)]
pub struct DetentDial {
    label: String,
    selected: Signal<usize>,
    modes: Rc<[Mode]>,
}

impl DetentDial {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<usize>,
        modes: impl IntoIterator<Item = Mode>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            modes: modes.into_iter().collect(),
        }
    }

    /// The place of the last mode.
    fn last(&self) -> usize {
        self.modes.len().saturating_sub(1)
    }

    fn set(&self, index: usize) {
        let index = index.min(self.last());
        if self.selected.get_untracked() != index {
            self.selected.set(index);
        }
    }

    /// Where the knob points for a mode: 0 is up.
    fn angle(&self, index: usize) -> f32 {
        let last = number(self.last());
        if last > 0.0 {
            (number(index) / last).mul_add(2.0, -1.0) * REACH
        } else {
            0.0
        }
    }

    /// The mode nearest to a point.
    fn nearest(&self, point: Offset) -> usize {
        let angle = (point.x - MIDDLE.x).atan2(MIDDLE.y - point.y);
        let off = |index: usize| (self.angle(index) - angle).abs();
        (0..self.modes.len())
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
            .unwrap_or(0)
    }

    fn knob(&self, theme: &Theme, selected: usize, focus: &FocusNode) -> Widget {
        let (keys, up, down) = (self.clone(), self.clone(), self.clone());
        let (angle, last) = (self.angle(selected), self.last());
        let name = self.modes.get(selected).map(|mode| mode.name.clone());
        let name = name.unwrap_or_default();
        let theme = *theme;
        Pressable::new(self.label.clone(), move |_, _| {
            glide(angle, angle, Duration::from_millis(250), move |angle| {
                let colors = [theme.primary, theme.primary_foreground, theme.border];
                drawing(Size::new(KNOB, KNOB), (angle, colors), draw_knob)
            })
        })
        .radius(KNOB / 2.0)
        .focus_node(focus.clone())
        .on_key(move |event| {
            keys.set(match event.code {
                Code::ArrowLeft | Code::ArrowDown => selected.saturating_sub(1),
                Code::ArrowRight | Code::ArrowUp => selected + 1,
                Code::Home => 0,
                Code::End => last,
                _ => return false,
            });
            true
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(name.clone())
                .on_increase(move || up.set(selected + 1))
                .on_decrease(move || down.set(selected.saturating_sub(1)))
        })
        .into()
    }

    fn name(&self, index: usize, selected: usize) -> Widget {
        const WIDTH: f32 = 72.0;
        const HEIGHT: f32 = 28.0;
        let name = self.modes[index].name.clone();
        let (text, dial, on) = (name.clone(), self.clone(), index == selected);
        let button = Pressable::new(name, move |theme, state| {
            let color = if on || state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let style = if on {
                Theme::label(color)
            } else {
                Theme::text(color)
            };
            Container::new()
                .width(WIDTH)
                .height(HEIGHT)
                .alignment(Alignment::CENTER)
                .child(
                    Text::new(text.clone())
                        .style(style.font_size(13.0))
                        .max_lines(Some(1)),
                )
                .into()
        })
        // The knob itself is what the keyboard turns.
        .skip_traversal(true)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || dial.set(index));
        let (sin, cos) = self.angle(index).sin_cos();
        Positioned::new(button)
            .left(sin.mul_add(94.0, MIDDLE.x) - WIDTH / 2.0)
            .top(cos.mul_add(-72.0, MIDDLE.y) - HEIGHT / 2.0)
            .into()
    }

    fn build(&self, focus: &FocusNode, theme: &Theme) -> Widget {
        let selected = self.selected.get().min(self.last());
        let (press, drag, pressed) = (self.clone(), self.clone(), focus.clone());
        let half = Offset::new(KNOB / 2.0, KNOB / 2.0);
        let corner = Offset::new(MIDDLE.x - half.x, MIDDLE.y - half.y);
        let on_dial = move |point: Offset| Offset::new(point.x + corner.x, point.y + corner.y);
        let knob = GestureDetector::new(self.knob(theme, selected, focus))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |_| pressed.request_focus())
            .on_pan_start(move |details| {
                press.set(press.nearest(on_dial(details.local_position)));
            })
            .on_pan_update(move |details| {
                drag.set(drag.nearest(on_dial(details.local_position)));
            });
        let mut layers = vec![Positioned::new(knob).left(corner.x).top(corner.y).into()];
        layers.extend((0..self.modes.len()).map(|index| self.name(index, selected)));
        let dial = SizedBox::new()
            .width(SIZE.width)
            .height(SIZE.height)
            .child(Stack::new(layers));
        let mode = self.modes.get(selected);
        let description = mode.map(|mode| mode.description.clone());
        let description = description.unwrap_or_default();
        let description = Container::new()
            .width(SIZE.width)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Semantics::new(
                    Text::new(description)
                        .style(Theme::text(theme.foreground))
                        .align(TextAlign::Center),
                )
                .live_region(true),
            );
        let title = ExcludeSemantics::new(
            Text::new(self.label.clone()).style(Theme::title(theme.foreground)),
        );
        Column::new([Widget::from(title), dial.into(), description.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
    }
}

fn number(index: usize) -> f32 {
    f32::from(u16::try_from(index).unwrap_or(u16::MAX))
}

fn draw_knob(&(angle, [face, mark, edge]): &(f32, [Color; 3]), canvas: &mut Canvas, size: Size) {
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    let radius = size.width / 2.0;
    canvas.draw_oval(square(middle, radius), &Paint::new().color(edge));
    canvas.draw_oval(square(middle, radius - 6.0), &Paint::new().color(face));
    let (sin, cos) = angle.sin_cos();
    let at = |distance: f32| {
        Offset::new(
            sin.mul_add(distance, middle.x),
            cos.mul_add(-distance, middle.y),
        )
    };
    canvas.draw_line(at(radius - 24.0), at(radius - 13.0), &stroke(mark, 4.0));
}

impl From<DetentDial> for Widget {
    fn from(value: DetentDial) -> Self {
        Self::with_mounted_value(FocusNode::new, move |focus, context| {
            value.build(focus, &Theme::of(context))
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
