# Step layers

Steps as plates that lie over each other, seen from a corner.

```sh
cargo incular add smoothui/step_layers
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{
    icons::lucide::{PENCIL, SHIP, WRENCH},
    smoothui::step_layers::{Layer, StepLayers},
    vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let sign = |sign: Vector, color| Center::new(vector(sign, 56.0, color));
    let layers = [
        Layer::new("Draw", sign(PENCIL, Color::rgba(37, 99, 235, 255))),
        Layer::new("Build", sign(WRENCH, Color::rgba(217, 119, 6, 255))),
        Layer::new("Ship", sign(SHIP, Color::rgba(5, 150, 105, 255))),
    ];
    StepLayers::new("Step", layers, Signal::new(0)).into()
}
```

## ui/smoothui/step_layers.rs

```rust
//! Steps as plates that lie over each other, seen from a corner.

use super::super::{
    letters::position,
    motion::glide,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::{Theme, mix},
};
use incular::{config::Clip, core, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// The side of a plate, before it is turned.
const SIDE: f32 = 150.0;
const APART: f32 = 52.0;

/// A step and what is on its plate.
#[derive(Clone)]
pub struct Layer {
    pub name: String,
    pub content: Widget,
}

impl Layer {
    /// `content` is shown on a square of 150.
    #[must_use]
    pub fn new(name: impl Into<String>, content: impl Into<Widget>) -> Self {
        Self {
            name: name.into(),
            content: content.into(),
        }
    }
}

/// The step that is lifted is a signal you own, counted from 0.
#[derive(Clone)]
pub struct StepLayers {
    label: String,
    layers: Rc<[Layer]>,
    active: Signal<usize>,
}

impl StepLayers {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        layers: impl IntoIterator<Item = Layer>,
        active: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            layers: layers.into_iter().collect(),
            active,
        }
    }

    fn names(&self, active: usize) -> Widget {
        let choices = self.layers.iter().enumerate().map(|(index, layer)| {
            let (name, signal) = (layer.name.clone(), self.active.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |on| step(index, &name, on)),
                on_select: Rc::new(move || {
                    signal.set(index);
                }),
            }
        });
        let column = |rows: Vec<Widget>| {
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0)
                .into()
        };
        let group = RovingGroup::new(Direction::Vertical, choices, Some(active), column);
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let active = self.active.get();
        let (width, height) = (SIDE * 2.0_f32.sqrt(), SIDE * (2.0_f32 / 3.0).sqrt());
        let mut plates: Vec<Widget> = self
            .layers
            .iter()
            .enumerate()
            .map(|(index, layer)| {
                let (theme, content) = (*theme, layer.content.clone());
                let lift = if index == active { 1.0 } else { 0.0 };
                let plate = glide(lift, lift, Duration::from_millis(280), move |lift: f32| {
                    let plate = plate(&theme, &content, lift);
                    let place = lift.mul_add(-10.0, position(index).mul_add(APART, 14.0));
                    Transform::translation(Offset::new(0.0, place), plate).into()
                });
                Positioned::new(plate).left(0.0).top(0.0).into()
            })
            .collect();
        // The first one is painted last.
        plates.reverse();
        let deep = position(self.layers.len().saturating_sub(1)).mul_add(APART, height + 30.0);
        let plates = SizedBox::new()
            .width(width)
            .height(deep)
            .child(Stack::new(plates).clip_behavior(Clip::None));
        Wrap::new([
            Widget::from(ExcludeSemantics::new(plates)),
            self.names(active),
        ])
        .cross_axis_alignment(WrapCrossAlignment::Center)
        .spacing(32.0)
        .run_spacing(16.0)
        .into()
    }
}

/// One plate, `lift` from 0 to 1.
fn plate(theme: &Theme, content: &Widget, lift: f32) -> Widget {
    let brand = percent(lift);
    let slab = |color: Color, edge: Color| {
        Container::new().width(SIDE).height(SIDE).decoration(
            BoxDecoration::new()
                .color(color)
                .border(Border::new(1.0, edge))
                .border_radius(BorderRadius::circular(22.0)),
        )
    };
    let edge = mix(theme.input, theme.primary, brand);
    let under = slab(mix(theme.muted, theme.primary, brand / 4), edge);
    let content = Opacity::new(lift.mul_add(0.6, 0.4), content.clone());
    let top = slab(theme.card, edge).child(ClipRRect::new(
        22.0,
        SizedBox::new().width(SIDE).height(SIDE).child(content),
    ));
    Stack::new([
        Widget::from(Transform::translation(
            Offset::new(0.0, 7.0),
            lying(under.clone()),
        )),
        Transform::translation(Offset::new(0.0, 3.5), lying(under)).into(),
        lying(top),
    ])
    .clip_behavior(Clip::None)
    .into()
}

/// `child`, a square, as if it lay on the ground and were seen from above one
/// of its corners.
fn lying(child: impl Into<Widget>) -> Widget {
    let across = f64::from(0.5_f32.sqrt());
    let down = across / 3.0_f64.sqrt();
    let turn = core::Transform::from_coefficients([
        across,
        down,
        -across,
        down,
        f64::from(SIDE) * across,
        0.0,
    ]);
    Transform::new(turn, child)
        .alignment(Alignment::TOP_LEFT)
        .into()
}

fn percent(share: f32) -> u8 {
    (0..=100_u8)
        .rev()
        .find(|step| f32::from(*step) <= share * 100.0)
        .unwrap_or(0)
}

fn step(index: usize, name: &str, on: bool) -> Pressable {
    let text = name.to_string();
    Pressable::new(name, move |theme, state| {
        let (back, ink) = if on {
            (theme.accent, theme.accent_foreground)
        } else if state.hovered {
            (theme.muted, theme.foreground)
        } else {
            (Color::TRANSPARENT, theme.muted_foreground)
        };
        let number = Text::new((index + 1).to_string()).style(Theme::mono(Theme::small(ink)));
        let row = Row::new([number, Text::new(text.clone()).style(Theme::label(ink))])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 7.0))
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row)
            .into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
}

impl From<StepLayers> for Widget {
    fn from(value: StepLayers) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
